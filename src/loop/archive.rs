use crate::issue::{self, Issue};
use crate::{os_from_bytes, path_bytes, quote, status, text};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering};

const ARCHIVIST: &str = include_str!("../../loop/roles/archivist.md");
const ARCHIVE_AUDIT: &str = include_str!("../../loop/roles/archive-audit.md");
const SUMMARY_TEMPLATE: &str = include_str!("../../loop/templates/summary.md");

const USAGE: &[u8] = b"usage: blt-loop archive ID... or blt-loop archive --finish ID...";

#[cfg(unix)]
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn mark(_: std::ffi::c_int) {
    INTERRUPTED.store(true, Ordering::Relaxed);
}

#[cfg(unix)]
unsafe extern "C" {
    fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
}

pub(crate) struct ArchiveSignals {
    #[cfg(unix)]
    prior: [(std::ffi::c_int, usize); 3],
}

impl ArchiveSignals {
    #[cfg(unix)]
    fn install() -> ArchiveSignals {
        INTERRUPTED.store(false, Ordering::Relaxed);
        let mut prior = [(0, 0usize); 3];
        for (index, sig) in [1, 2, 15].into_iter().enumerate() {
            prior[index] = (sig, unsafe { signal(sig, mark as *const () as usize) });
        }
        ArchiveSignals { prior }
    }

    #[cfg(not(unix))]
    fn install() -> ArchiveSignals {
        ArchiveSignals {}
    }

    #[cfg(unix)]
    fn check(&self) -> Result<(), Vec<u8>> {
        if INTERRUPTED.load(Ordering::Relaxed) {
            return Err(Vec::new());
        }
        Ok(())
    }

    #[cfg(not(unix))]
    fn check(&self) -> Result<(), Vec<u8>> {
        Ok(())
    }
}

#[cfg(unix)]
impl Drop for ArchiveSignals {
    fn drop(&mut self) {
        for (sig, handler) in self.prior {
            if handler != usize::MAX {
                unsafe { signal(sig, handler) };
            }
        }
    }
}

fn put(out: &mut impl Write, bytes: &[u8]) -> Result<(), Vec<u8>> {
    out.write_all(bytes).map_err(|_| Vec::new())
}

fn archive_git_output(root: &Path, args: &[&OsStr]) -> Option<Output> {
    issue::command("git", root)
        .ok()?
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .ok()
}

fn copy_preserving_times(from: &Path, to: &Path) -> io::Result<u64> {
    let meta = fs::metadata(from)?;
    let mut times = fs::FileTimes::new();
    if let Ok(time) = meta.accessed() {
        times = times.set_accessed(time);
    }
    if let Ok(time) = meta.modified() {
        times = times.set_modified(time);
    }
    let copied = fs::copy(from, to)?;
    if let Ok(dest) = fs::File::open(to) {
        let _ = dest.set_times(times);
    }
    Ok(copied)
}

struct Registry<'a> {
    root: &'a Path,
    blt_dir: Option<&'a [u8]>,
    loop_name: &'a [u8],
}

impl Registry<'_> {
    fn load(&self, id: &OsStr) -> Result<Issue, u8> {
        issue::load_at(
            id,
            self.root.to_path_buf(),
            self.blt_dir.map(<[u8]>::to_vec),
        )
    }

    fn loop_command(&self) -> Vec<u8> {
        match self.blt_dir {
            Some(dir) => {
                let mut out = b"BLT_DIR=".to_vec();
                out.extend_from_slice(&quote(dir, false));
                out.push(b' ');
                out.extend_from_slice(self.loop_name);
                out
            }
            None => self.loop_name.to_vec(),
        }
    }

    fn blt_command(&self) -> Vec<u8> {
        let mut out = b"cd ".to_vec();
        out.extend_from_slice(&quote(&path_bytes(self.root), false));
        out.extend_from_slice(b" && ");
        if let Some(dir) = self.blt_dir {
            out.extend_from_slice(b"BLT_DIR=");
            out.extend_from_slice(&quote(dir, false));
            out.push(b' ');
        }
        out.extend_from_slice(b"blt");
        out
    }

    fn note(&self, id: &OsStr) -> bool {
        let Ok(mut cmd) = issue::command("blt", self.root) else {
            return false;
        };
        cmd.args([
            OsStr::new("note"),
            id,
            OsStr::new("--by"),
            OsStr::new("archivist"),
            OsStr::new("archive: summary written"),
        ])
        .stdout(Stdio::null());
        if let Some(dir) = self.blt_dir {
            cmd.env("BLT_DIR", os_from_bytes(dir));
        }
        cmd.status().is_ok_and(|status| status.success())
    }
}

fn heading(line: &[u8]) -> bool {
    let level = line.iter().take_while(|b| **b == b'#').count();
    level > 0 && line.get(level).is_none_or(|b| matches!(*b, b' ' | b'\t'))
}

fn unescape_shell(mut bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    while let Some(at) = bytes.windows(4).position(|pair| pair == b"'\\''") {
        if bytes[..at].contains(&b'\'') {
            return None;
        }
        out.extend_from_slice(&bytes[..at]);
        out.push(b'\'');
        bytes = &bytes[at + 4..];
    }
    if bytes.contains(&b'\'') {
        return None;
    }
    out.extend_from_slice(bytes);
    Some(out)
}

fn archive_shown(archive: &status::Archive, summary: &[u8]) -> Vec<Vec<u8>> {
    let mut shown = Vec::new();
    for line in summary.split_inclusive(|byte| *byte == b'\n') {
        let Some(line) = line.strip_suffix(b"\n") else {
            break;
        };
        let Some(object) = line.strip_prefix(b"git show ") else {
            continue;
        };
        let object: Vec<u8> =
            if object.len() >= 2 && object.first() == Some(&b'\'') && object.last() == Some(&b'\'')
            {
                let Some(decoded) = unescape_shell(&object[1..object.len() - 1]) else {
                    continue;
                };
                decoded
            } else if object
                .iter()
                .any(|b| !(b.is_ascii_alphanumeric() || b"_./~+,:@%=-".contains(b)))
            {
                continue;
            } else {
                object.to_vec()
            };
        let Some(colon) = object.iter().position(|b| *b == b':') else {
            continue;
        };
        let commit = &object[..colon];
        let file = &object[colon + 1..];
        if commit.len() < 7
            || !commit
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        {
            continue;
        }
        if file.is_empty()
            || file.starts_with(b"/")
            || file.starts_with(b"./")
            || file.starts_with(b"../")
        {
            continue;
        }
        let mut spec = commit.to_vec();
        spec.push(b':');
        spec.extend_from_slice(file);
        let Some(blob) = issue::git_stdout(
            &archive.top,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("-q"),
                OsStr::new("--verify"),
                os_from_bytes(&spec).as_os_str(),
            ],
        ) else {
            continue;
        };
        let mut line = issue::strip_git_terminator(&blob).to_vec();
        line.push(b' ');
        line.extend_from_slice(file);
        shown.push(line);
    }
    shown
}

fn summary_problem(
    archive: &status::Archive,
    summary: &Path,
    issue: &Issue,
    docs: &str,
) -> Result<(), Vec<u8>> {
    let mut rendered = Vec::new();
    let _ = text::write_rendered(
        &mut rendered,
        SUMMARY_TEMPLATE,
        &[(b"ID", issue.id.as_bytes())],
    );
    let want: Vec<&[u8]> = text::lines(&rendered)
        .filter(|line| heading(line))
        .collect();
    let bytes = fs::read(summary).unwrap_or_default();
    let mut m = 0usize;
    let mut bad = want.is_empty();
    for (index, line) in text::lines(&bytes).enumerate() {
        if index == 0 && Some(&line) != want.first() {
            bad = true;
        }
        if heading(line) {
            m += 1;
            if m > want.len() || want[m - 1] != line {
                bad = true;
            }
        }
    }
    if bad || m != want.len() {
        let mut out = format!("the summary of {} must begin with \"", issue.id).into_bytes();
        out.extend_from_slice(want.first().copied().unwrap_or(b""));
        out.extend_from_slice(b"\" and have only the template headings, in order");
        return Err(out);
    }
    let shown = archive_shown(archive, &bytes);
    for entry in status::archive_old_files(archive, docs).split(|b| *b == 0) {
        if entry.is_empty() {
            continue;
        }
        let Some(tab) = entry.iter().position(|b| *b == b'\t') else {
            continue;
        };
        let meta = &entry[..tab];
        let file = &entry[tab + 1..];
        let Some(space) = meta.iter().rposition(|b| *b == b' ') else {
            continue;
        };
        let mut wanted = meta[space + 1..].to_vec();
        wanted.push(b' ');
        wanted.extend_from_slice(file);
        if !shown.contains(&wanted) {
            let mut out = format!(
                "the summary of {} has no git show line that gives the saved bytes of ",
                issue.id
            )
            .into_bytes();
            out.extend_from_slice(file);
            return Err(out);
        }
    }
    Ok(())
}

fn documents_change_check(
    registry: &Registry,
    archive: &status::Archive,
    issue: &Issue,
    skip: bool,
) -> Result<(), Vec<u8>> {
    let changed = if skip {
        format!(
            "documents of {} have changes other than summary.md",
            issue.id
        )
    } else {
        format!(
            "documents of {} have changes that are not in a commit",
            issue.id
        )
    };
    let changed = changed.into_bytes();
    if status::archive_head_summary_only(archive, &issue.docs) {
        return Err(changed);
    }
    if status::archive_is_archived(registry.root, &issue.docs) {
        let staged = issue::git_run(
            registry.root,
            &[
                OsStr::new("diff"),
                OsStr::new("--cached"),
                OsStr::new("--quiet"),
                OsStr::new("--"),
                OsStr::new(&issue.docs),
            ],
        );
        if !staged.is_some_and(|out| out.status.success()) {
            return Err(changed);
        }
        let Some(dirty) = status::archive_status(registry.root, &issue.docs, true) else {
            return Err(format!("cannot inspect documents of {}", issue.id).into_bytes());
        };
        if text::lines(&dirty)
            .filter(|line| !line.is_empty())
            .any(|line| !line.starts_with(b" D "))
        {
            return Err(changed);
        }
    } else {
        let Some(dirty) = status::archive_status(registry.root, &issue.docs, skip) else {
            return Err(format!("cannot inspect documents of {}", issue.id).into_bytes());
        };
        if !dirty.is_empty() {
            return Err(changed);
        }
        if !status::archive_documents_match(archive, &issue.docs_path(), &issue.docs, skip) {
            return Err(changed);
        }
    }
    let tracked = issue::git_run(
        registry.root,
        &[
            OsStr::new("ls-files"),
            OsStr::new("-v"),
            OsStr::new("--"),
            OsStr::new(&issue.docs),
        ],
    );
    let Some(tracked) = tracked.filter(|out| out.status.success()) else {
        return Err(format!("cannot inspect documents of {}", issue.id).into_bytes());
    };
    if text::lines(&tracked.stdout)
        .filter(|line| !line.is_empty())
        .any(|line| !line.starts_with(b"H "))
    {
        return Err(format!(
            "Git hides documents of {}; clear their index flags first",
            issue.id
        )
        .into_bytes());
    }
    Ok(())
}

fn words<'a>(items: impl Iterator<Item = &'a [u8]>) -> Vec<u8> {
    let mut out = Vec::new();
    for item in items {
        out.push(b' ');
        out.extend_from_slice(&quote(item, false));
    }
    out
}

struct Run<'a> {
    registry: Registry<'a>,
    archive: status::Archive,
    skip: bool,
    tracking: bool,
    again_base: Vec<u8>,
    again: Vec<u8>,
    hint: Vec<u8>,
    seen: Vec<String>,
    ids: Vec<String>,
    order: Vec<String>,
    done: Vec<String>,
    current: Option<Vec<u8>>,
    rest: Vec<u8>,
    open_ids: Vec<(String, String)>,
    kept: Vec<u8>,
    dropped: bool,
}

impl Run<'_> {
    fn left(&self, err: &mut impl Write) {
        let mut list = Vec::new();
        for id in &self.order {
            list.push(b' ');
            list.extend_from_slice(id.as_bytes());
        }
        if let Some(current) = &self.current
            && !current.is_empty()
        {
            let mut needle = b" ".to_vec();
            needle.extend_from_slice(current);
            needle.push(b' ');
            let mut hay = list.clone();
            hay.push(b' ');
            if !hay
                .windows(needle.len())
                .any(|part| part == needle.as_slice())
            {
                list.push(b' ');
                list.extend_from_slice(&quote(current, false));
            }
        }
        list.extend_from_slice(&self.rest);
        let _ = err.write_all(b"No issues were archived in this run; issues left:");
        let _ = err.write_all(&list);
        let _ = err.write_all(b"\n");
        if !self.done.is_empty() {
            let _ = err.write_all(b"Already archived: ");
            let _ = err.write_all(self.done.join(" ").as_bytes());
            let _ = err.write_all(b"\n");
        }
    }

    fn refuse(&self, message: &[u8]) -> u8 {
        let mut err = io::stderr().lock();
        if !message.is_empty() {
            let _ = err.write_all(b"blt-loop: ");
            let _ = err.write_all(message);
            let _ = err.write_all(b"\n");
        }
        if self.tracking {
            self.left(&mut err);
        }
        if !self.hint.is_empty() {
            let _ = err.write_all(b"Next: ");
            let _ = err.write_all(&self.hint);
            let _ = err.write_all(b"\n");
        } else {
            let _ = err.write_all(b"Next: a person fixes the cause, then runs ");
            let _ = err.write_all(&self.again);
            let _ = err.write_all(b" again\n");
        }
        2
    }

    fn open_refusal(&mut self) -> u8 {
        {
            let mut err = io::stderr().lock();
            for (id, state) in &self.open_ids {
                let _ = writeln!(
                    err,
                    "blt-loop: {id} is {state}: only closed issues can be archived"
                );
            }
        }
        let mut text = Vec::new();
        for (index, (id, state)) in self.open_ids.iter().enumerate() {
            if index > 0 {
                text.extend_from_slice(b", ");
            }
            text.extend_from_slice(format!("{id} is {state}").as_bytes());
        }
        if !self.kept.is_empty() {
            if self.open_ids.len() == 1 {
                text.extend_from_slice(b"; archive it after it is closed");
            } else {
                text.extend_from_slice(b"; archive them after they are closed");
            }
            self.hint = self.again_base.clone();
            self.hint.extend_from_slice(&self.kept);
            self.hint.extend_from_slice(b" (");
            self.hint.extend_from_slice(&text);
            self.hint.push(b')');
        } else {
            self.hint = text;
        }
        self.refuse(b"")
    }

    fn one(&mut self, candidate: &OsStr) -> Result<(), u8> {
        let raw = candidate.as_encoded_bytes().to_vec();
        self.current = Some(raw.clone());
        let issue = match self.registry.load(candidate) {
            Ok(issue) => issue,
            Err(_) => {
                let mut message = b"cannot read issue ".to_vec();
                message.extend_from_slice(&quote(&raw, false));
                return Err(self.refuse(&message));
            }
        };
        self.current = Some(issue.id.as_bytes().to_vec());
        if self.seen.contains(&issue.id) {
            self.current = None;
            if self.open_ids.iter().any(|(id, _)| *id == issue.id) {
                self.dropped = true;
            }
            return Ok(());
        }
        self.seen.push(issue.id.clone());
        if issue.status != "closed" {
            self.open_ids.push((issue.id.clone(), issue.status.clone()));
            self.order.push(issue.id.clone());
            self.dropped = true;
            self.current = None;
            return Ok(());
        }
        if !status::archive_safe_paths(self.registry.root, &issue.docs) {
            return Err(self.refuse(format!("unsafe document path for {}", issue.id).as_bytes()));
        }
        if !self.archive.head(self.registry.root) {
            return Err(self.refuse(b"cannot read the git commit"));
        }
        if status::archive_is_archived(self.registry.root, &issue.docs)
            && status::archive_clean(&self.archive, self.registry.root, &issue.docs)
        {
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "{}: already archived", issue.id);
            self.done.push(issue.id.clone());
            self.current = None;
            return Ok(());
        }
        if self.skip
            && !self
                .registry
                .root
                .join(&issue.docs)
                .join("summary.md")
                .is_file()
        {
            return Err(self.refuse(
                format!(
                    "the summary of {} is missing: {}/summary.md",
                    issue.id, issue.docs
                )
                .as_bytes(),
            ));
        }
        if let Err(message) =
            documents_change_check(&self.registry, &self.archive, &issue, self.skip)
        {
            return Err(self.refuse(&message));
        }
        if self.skip
            && let Err(message) = summary_problem(
                &self.archive,
                &issue.docs_path().join("summary.md"),
                &issue,
                &issue.docs,
            )
        {
            return Err(self.refuse(&message));
        }
        self.ids.push(issue.id.clone());
        self.order.push(issue.id.clone());
        self.current = None;
        Ok(())
    }
}

fn temp_dir(git_dir: &Path) -> io::Result<PathBuf> {
    let seed = std::process::id().wrapping_mul(0x9e37_79b9);
    for attempt in 0..100u32 {
        let path = git_dir.join(format!("billet-archive.{:08x}", seed.wrapping_add(attempt)));
        let builder = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "billet-archive names exhausted",
    ))
}

fn absolute_git_dir(root: &Path) -> Option<PathBuf> {
    let out = archive_git_output(
        root,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .filter(|out| out.status.success())?;
    Some(PathBuf::from(os_from_bytes(issue::strip_git_terminator(
        &out.stdout,
    ))))
}

fn finish_old_matches(archive: &status::Archive, docs: &str, directory: &Path) -> bool {
    let mut other = false;
    match fs::read_dir(directory) {
        Ok(entries) => {
            for entry in entries {
                let Ok(entry) = entry else {
                    return false;
                };
                if entry.file_name() != "summary.md" {
                    other = true;
                }
            }
        }
        Err(_) => return false,
    }
    if !other {
        return !status::archive_head_summary_only(archive, docs);
    }
    status::archive_documents_match(archive, directory, docs, true)
}

fn finish_cleanup(root: &Path, tmp: &Path, swapped: &[String], committed: bool, result: u8) -> u8 {
    let mut restored = true;
    if !committed {
        for path in swapped {
            let key = Path::new(path)
                .file_name()
                .unwrap_or_else(|| OsStr::new(path));
            let work = root.join(path);
            if !tmp.join("new").join(key).exists()
                && (work.exists() || work.is_symlink())
                && fs::rename(&work, tmp.join("discard").join(key)).is_err()
            {
                restored = false;
            }
            if tmp.join("old").join(key).exists() {
                let absent = !work.exists() && !work.is_symlink();
                if !absent || fs::rename(tmp.join("old").join(key), &work).is_err() {
                    restored = false;
                }
            }
        }
    }
    if !restored {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: cannot restore the archive; saved copies: ");
        let _ = err.write_all(&path_bytes(tmp));
        let _ = err.write_all(b"\n");
        return 2;
    }
    if fs::remove_dir_all(tmp).is_err() {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: archive cleanup left ");
        let _ = err.write_all(&path_bytes(tmp));
        let _ = err.write_all(b"\n");
    }
    result
}

fn finish_apply(run: &mut Run) -> u8 {
    let root = run.registry.root;
    let signals = ArchiveSignals::install();
    let mut committed = false;
    let mut swapped: Vec<String> = Vec::new();
    let Some(tmp) = absolute_git_dir(root).and_then(|dir| temp_dir(&dir).ok()) else {
        return 2;
    };
    let mut result = 2u8;
    let out = (|| -> Result<(), Vec<u8>> {
        for dir in ["new", "old", "discard"] {
            fs::create_dir(tmp.join(dir)).map_err(|_| Vec::new())?;
        }
        let mut docs_paths = Vec::new();
        for id in &run.ids {
            let issue = match run.registry.load(OsStr::new(id)) {
                Ok(issue) => issue,
                Err(_) => return Err(Vec::new()),
            };
            if issue.status != "closed" {
                return Err(format!(
                    "{} is {}: only closed issues can be archived",
                    issue.id, issue.status
                )
                .into_bytes());
            }
            let summary = issue.docs_path().join("summary.md");
            if !status::archive_safe_paths(root, &issue.docs) || !summary.is_file() {
                return Err(
                    format!("documents changed during archive: {}", issue.docs).into_bytes()
                );
            }
            fs::create_dir(tmp.join("new").join(&issue.key)).map_err(|_| Vec::new())?;
            let bytes = fs::read(&summary).map_err(|_| Vec::new())?;
            let planned = tmp.join("new").join(&issue.key).join("summary.md");
            fs::write(&planned, &bytes).map_err(|_| Vec::new())?;
            summary_problem(&run.archive, &planned, &issue, &issue.docs)?;
            signals.check()?;
            crate::stats::sync_issue(&issue);
            docs_paths.push(issue.docs);
        }
        for path in &docs_paths {
            if !status::archive_safe_paths(root, path) {
                return Err(Vec::new());
            }
            let key = Path::new(path)
                .file_name()
                .unwrap_or_else(|| OsStr::new(path.as_str()));
            signals.check()?;
            swapped.push(path.clone());
            let work = root.join(path);
            fs::rename(&work, tmp.join("old").join(key)).map_err(|_| Vec::new())?;
            let old = tmp.join("old").join(key);
            let planned = tmp.join("new").join(key).join("summary.md");
            let same = finish_old_matches(&run.archive, path, &old)
                && matches!(
                    (fs::read(old.join("summary.md")), fs::read(&planned)),
                    (Ok(saved), Ok(new)) if saved == new
                );
            if !same {
                return Err(format!("documents changed during archive: {path}").into_bytes());
            }
            fs::rename(tmp.join("new").join(key), &work).map_err(|_| Vec::new())?;
        }
        for id in &run.ids {
            signals.check()?;
            if !run.registry.note(OsStr::new(id)) {
                return Err(format!("cannot record archivist note for {id}").into_bytes());
            }
            signals.check()?;
        }
        signals.check()?;
        committed = true;
        Ok(())
    })();
    match out {
        Ok(()) => result = 0,
        Err(message) if !message.is_empty() => {
            let mut err = io::stderr().lock();
            let _ = err.write_all(b"blt-loop: ");
            let _ = err.write_all(&message);
            let _ = err.write_all(b"\n");
        }
        Err(_) => {}
    }
    finish_cleanup(root, &tmp, &swapped, committed, result)
}

fn run_issue(run: &Run, id: &str) -> Result<Issue, Vec<u8>> {
    run.registry.load(OsStr::new(id)).map_err(|_| {
        let mut message = b"cannot read issue ".to_vec();
        message.extend_from_slice(&quote(id.as_bytes(), false));
        message
    })
}

fn role_archive(run: &Run) -> Result<(), Vec<u8>> {
    let mut list = Vec::new();
    for id in &run.ids {
        list.push(b' ');
        list.extend_from_slice(&quote(id.as_bytes(), false));
    }
    let mut out = io::stdout().lock();
    put(&mut out, b"Role:  archivist\nIssues:")?;
    put(&mut out, &list)?;
    put(&mut out, b"\nRoot:  ")?;
    put(&mut out, &path_bytes(run.registry.root))?;
    put(&mut out, b" (paths below are relative to it)\n")?;
    put(&mut out, b"Full documents commit: ")?;
    put(&mut out, run.archive.head_id())?;
    put(&mut out, b"\n")?;
    let mut label: &[u8] = b"Read: ";
    for id in &run.ids {
        let issue = run_issue(run, id)?;
        put(&mut out, label)?;
        put(&mut out, b" ")?;
        put(&mut out, &run.registry.blt_command())?;
        put(&mut out, b" show ")?;
        put(&mut out, issue.id.as_bytes())?;
        put(&mut out, b"\n")?;
        label = b"      ";
        if status::archive_others(run.registry.root, &issue.docs) {
            put(&mut out, b"       ")?;
            put(&mut out, issue.docs.as_bytes())?;
            put(&mut out, b"/ (documents of ")?;
            put(&mut out, issue.id.as_bytes())?;
            put(&mut out, b")\n")?;
        }
    }
    put(&mut out, SUMMARY_TEMPLATE.as_bytes())?;
    let mut label: &[u8] = b"Write:";
    for id in &run.ids {
        let issue = run_issue(run, id)?;
        put(&mut out, label)?;
        put(&mut out, b" ")?;
        put(&mut out, issue.docs.as_bytes())?;
        put(&mut out, b"/summary.md\n")?;
        label = b"      ";
    }
    put(&mut out, b"Finish: ")?;
    put(&mut out, &run.registry.loop_command())?;
    put(&mut out, b" archive --finish")?;
    put(&mut out, &list)?;
    put(&mut out, b"\n")?;
    text::instructions(
        &mut out,
        ARCHIVIST,
        &[(b"BLT", run.registry.blt_command().as_slice())],
    )
    .map_err(|_| Vec::new())?;
    for id in &run.ids {
        let issue = run_issue(run, id)?;
        put(
            &mut out,
            format!("--- full documents of {} ---\n\n", issue.id).as_bytes(),
        )?;
        put(&mut out, b"Full documents commit: ")?;
        put(&mut out, run.archive.head_id())?;
        put(&mut out, b"\n")?;
        let files = status::archive_old_files(&run.archive, &issue.docs);
        if files.is_empty() {
            put(&mut out, b"No old documents.\n")?;
        } else {
            for entry in files.split(|b| *b == 0) {
                if entry.is_empty() {
                    continue;
                }
                let Some(tab) = entry.iter().position(|b| *b == b'\t') else {
                    continue;
                };
                let mut object = run.archive.head_id().to_vec();
                object.push(b':');
                object.extend_from_slice(&entry[tab + 1..]);
                let mut quoted = quote(&object, false);
                if !quoted.starts_with(b"'") {
                    let mut wrapped = b"'".to_vec();
                    wrapped.append(&mut quoted);
                    wrapped.push(b'\'');
                    quoted = wrapped;
                }
                put(&mut out, b"git show ")?;
                put(&mut out, &quoted)?;
                put(&mut out, b"\n")?;
            }
        }
        put(&mut out, b"\n")?;
    }
    out.flush().map_err(|_| Vec::new())?;
    Ok(())
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let loop_name = issue::loop_name(self_path);
    let registry = Registry {
        root: &root,
        blt_dir: blt_dir.as_deref(),
        loop_name: &loop_name,
    };
    let mut args = args;
    let skip = args
        .first()
        .is_some_and(|arg| arg.as_encoded_bytes() == b"--finish");
    if skip {
        args = &args[1..];
    }
    let mut again_base = registry.loop_command();
    again_base.extend_from_slice(b" archive");
    if skip {
        again_base.extend_from_slice(b" --finish");
    }
    let mut again = again_base.clone();
    again.extend_from_slice(&words(args.iter().map(|arg| arg.as_encoded_bytes())));
    if args.is_empty() {
        return crate::refuse(USAGE, None);
    }
    for arg in args {
        if arg.as_encoded_bytes().starts_with(b"--") {
            return crate::refuse(USAGE, None);
        }
    }
    let Some(archive) = status::archive_top(&root) else {
        let mut message = b"the registry ".to_vec();
        message.extend_from_slice(&path_bytes(&root));
        message.extend_from_slice(b" is not in a git repository");
        let mut next = b"a person fixes the cause, then runs ".to_vec();
        next.extend_from_slice(&again);
        next.extend_from_slice(b" again");
        return crate::refuse(&message, Some(&next));
    };
    let mut run = Run {
        registry,
        archive,
        skip,
        tracking: true,
        again_base,
        again,
        hint: Vec::new(),
        seen: Vec::new(),
        ids: Vec::new(),
        order: Vec::new(),
        done: Vec::new(),
        current: None,
        rest: Vec::new(),
        open_ids: Vec::new(),
        kept: Vec::new(),
        dropped: false,
    };
    for (index, arg) in args.iter().enumerate() {
        run.rest = words(args[index + 1..].iter().map(|arg| arg.as_encoded_bytes()));
        let bytes = arg.as_encoded_bytes();
        if bytes.is_empty() || bytes.starts_with(b"-") || bytes.iter().copied().any(text::c_space) {
            run.current = Some(bytes.to_vec());
            return Ok(run.refuse(b"invalid issue ID"));
        }
        run.dropped = false;
        if let Err(code) = run.one(arg.as_os_str()) {
            return Ok(code);
        }
        if !run.dropped {
            run.kept.push(b' ');
            run.kept.extend_from_slice(&quote(bytes, false));
        }
    }
    run.rest.clear();
    if !run.open_ids.is_empty() {
        return Ok(run.open_refusal());
    }
    if run.ids.is_empty() {
        let mut out = io::stdout().lock();
        let _ = out.write_all(b"No documents needed archiving.\n");
        return Ok(0);
    }
    if !skip {
        match role_archive(&run) {
            Ok(()) => return Ok(0),
            Err(message) => return Ok(run.refuse(&message)),
        }
    }
    let code = finish_apply(&mut run);
    if code != 0 {
        return Ok(run.refuse(b""));
    }
    run.tracking = false;
    let mut out = io::stdout().lock();
    let mut list = Vec::new();
    for id in run.ids.clone() {
        let issue = match run.registry.load(OsStr::new(&id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        list.push(b' ');
        list.extend_from_slice(&quote(issue.id.as_bytes(), false));
        let _ = writeln!(out, "{}: archived", issue.id);
        let size = fs::metadata(issue.docs_path().join("summary.md"))
            .map(|meta| meta.len())
            .unwrap_or(0);
        if size > 3072 {
            let mut err = io::stderr().lock();
            let _ = writeln!(
                err,
                "blt-loop: warning: {}/summary.md has {size} bytes, more than 3072; a person looks at it",
                issue.docs
            );
        }
    }
    let _ = out.write_all(b"\nNext: ");
    let _ = out.write_all(&run.registry.loop_command());
    let _ = out.write_all(b" close");
    let _ = out.write_all(&list);
    let _ = out.write_all(b", optionally after ");
    let _ = out.write_all(&run.registry.loop_command());
    let _ = out.write_all(b" audit");
    let _ = out.write_all(&list);
    let _ = out.write_all(b"\n");
    Ok(0)
}

pub(crate) fn audit(
    args: &[OsString],
    root: &Path,
    blt_dir: Option<&[u8]>,
    loop_name: &[u8],
    self_path: &Path,
) -> io::Result<u8> {
    let registry = Registry {
        root,
        blt_dir,
        loop_name,
    };
    let mut seen: Vec<String> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    let mut list = Vec::new();
    for arg in args {
        let bytes = arg.as_encoded_bytes();
        if bytes.is_empty() || bytes.starts_with(b"-") || bytes.iter().copied().any(text::c_space) {
            return crate::refuse(b"invalid issue ID", None);
        }
        let issue = match registry.load(arg.as_os_str()) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if issue.status != "closed" {
            let next = status::next_step(&issue, loop_name);
            return crate::refuse(
                format!(
                    "{} is {}: archive audit takes only closed issues with an uncommitted summary.md; open issues and reviews take one ID.",
                    issue.id, issue.status
                )
                .as_bytes(),
                Some(&next),
            );
        }
        if status::archive_state(&issue) != "uncommitted" {
            let next = status::next_step(&issue, loop_name);
            return crate::refuse(
                format!(
                    "{} is closed and has no uncommitted summary.md: archive audit takes only closed issues with an uncommitted summary.md.",
                    issue.id
                )
                .as_bytes(),
                Some(&next),
            );
        }
        if seen.contains(&issue.id) {
            continue;
        }
        seen.push(issue.id.clone());
        ids.push(issue.id.clone());
        list.push(b' ');
        list.extend_from_slice(&quote(issue.id.as_bytes(), false));
    }
    let mut out = io::stdout().lock();
    out.write_all(b"Role:  archive auditor\nIssues:")?;
    out.write_all(&list)?;
    out.write_all(b"\nRoot:  ")?;
    out.write_all(&path_bytes(root))?;
    out.write_all(b" (paths below are relative to it)\n")?;
    let blt = registry.blt_command();
    let mut label: &[u8] = b"Read: ";
    for id in &ids {
        let issue = match registry.load(OsStr::new(id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        out.write_all(label)?;
        out.write_all(b" ")?;
        out.write_all(&blt)?;
        out.write_all(b" show ")?;
        out.write_all(issue.id.as_bytes())?;
        out.write_all(b"\n")?;
        label = b"      ";
        out.write_all(b"       ")?;
        out.write_all(issue.docs.as_bytes())?;
        out.write_all(b"/summary.md (archive summary of ")?;
        out.write_all(issue.id.as_bytes())?;
        out.write_all(b")\n")?;
    }
    out.write_all(b"       the full documents: git show lines in ## Full documents\n")?;
    out.write_all(b"       AGENTS.md and git log\n")?;
    out.write_all(b"Write: no file\n")?;
    let mut label: &[u8] = b"Notes:";
    for id in &ids {
        let issue = match registry.load(OsStr::new(id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        out.write_all(label)?;
        out.write_all(b" ")?;
        out.write_all(&blt)?;
        out.write_all(b" note ")?;
        out.write_all(issue.id.as_bytes())?;
        out.write_all(b" --by archive-auditor \"archive audit: VERDICT\"\n")?;
        label = b"      ";
    }
    let loop_field = text::render_loop_name(self_path, loop_name, blt_dir);
    text::instructions(
        &mut out,
        ARCHIVE_AUDIT,
        &[(b"BLT", blt.as_slice()), (b"LOOP", loop_field.as_slice())],
    )?;
    out.flush()?;
    Ok(0)
}

fn commit_cleanup(
    root: &Path,
    tmp: &Path,
    index: &Path,
    docs: &[String],
    index_touched: bool,
    committed: bool,
    result: u8,
) -> u8 {
    let mut restored = true;
    if !committed {
        for path in docs {
            let key = Path::new(path)
                .file_name()
                .unwrap_or_else(|| OsStr::new(path));
            let saved = tmp.join("saved").join(key).join("summary.md");
            if !saved.is_file() {
                continue;
            }
            let work = root.join(path);
            if work.exists() || work.is_symlink() {
                let gone = if work.is_symlink() || work.is_file() {
                    fs::remove_file(&work).is_ok()
                } else {
                    fs::remove_dir_all(&work).is_ok()
                };
                if !gone {
                    restored = false;
                }
            }
            if fs::create_dir_all(&work).is_err()
                || copy_preserving_times(&saved, &work.join("summary.md")).is_err()
            {
                restored = false;
            }
        }
        if index_touched {
            let saved = tmp.join("index");
            if saved.is_file() {
                if fs::rename(&saved, index).is_err() {
                    restored = false;
                }
            } else if index.exists() && fs::remove_file(index).is_err() {
                restored = false;
            }
        }
    }
    if !restored {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: cannot restore the archive commit; saved copies: ");
        let _ = err.write_all(&path_bytes(tmp));
        let _ = err.write_all(b"\n");
        return 2;
    }
    if fs::remove_dir_all(tmp).is_err() {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: archive cleanup left ");
        let _ = err.write_all(&path_bytes(tmp));
        let _ = err.write_all(b"\n");
    }
    result
}

fn candidate_match(archive: &status::Archive, root: &Path, docs: &str, commit: &[u8]) -> bool {
    if !status::archive_is_archived(root, docs) {
        return false;
    }
    let file_hash = status::hash_file(&archive.top, &root.join(docs).join("summary.md"));
    let mut spec = commit.to_vec();
    spec.push(b':');
    spec.extend_from_slice(archive.prefix.as_bytes());
    spec.extend_from_slice(docs.as_bytes());
    spec.extend_from_slice(b"/summary.md");
    let saved = archive_git_output(
        &archive.top,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--verify"),
            os_from_bytes(&spec).as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec());
    file_hash.is_some() && file_hash == saved
}

fn worktree_config_args(root: &Path) -> Option<Vec<OsString>> {
    let enabled = archive_git_output(
        root,
        &[
            OsStr::new("config"),
            OsStr::new("--bool"),
            OsStr::new("--get"),
            OsStr::new("extensions.worktreeConfig"),
        ],
    )?;
    if !enabled.status.success() {
        return (enabled.status.code() == Some(1) && enabled.stdout.is_empty()).then(Vec::new);
    }
    if issue::strip_git_terminator(&enabled.stdout) != b"true" {
        return Some(Vec::new());
    }
    let listed = match archive_git_output(
        root,
        &[
            OsStr::new("config"),
            OsStr::new("--worktree"),
            OsStr::new("--includes"),
            OsStr::new("-z"),
            OsStr::new("--get-regexp"),
            OsStr::new("^"),
        ],
    ) {
        Some(out) if out.status.success() => out.stdout,
        Some(out) if out.status.code() == Some(1) && out.stdout.is_empty() => {
            return Some(Vec::new());
        }
        _ => return None,
    };
    let mut args = Vec::new();
    for entry in listed.split(|byte| *byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let (key, value) = match entry.iter().position(|byte| *byte == b'\n') {
            Some(at) => (&entry[..at], Some(&entry[at + 1..])),
            None => (entry, None),
        };
        let section = key.split(|byte| *byte == b'.').next().unwrap_or(key);
        if section.eq_ignore_ascii_case(b"include") || section.eq_ignore_ascii_case(b"includeif") {
            continue;
        }
        let mut parameter = key.to_vec();
        if let Some(value) = value {
            parameter.push(b'=');
            parameter.extend_from_slice(value);
        }
        args.push(OsString::from("-c"));
        args.push(os_from_bytes(&parameter));
    }
    Some(args)
}

fn candidate(
    registry: &Registry,
    archive: &status::Archive,
    commit_dir: &Path,
    docs: &[String],
    issue_files: &[Vec<u8>],
    paths: &[Vec<u8>],
) -> Option<Vec<u8>> {
    let worktree_config = worktree_config_args(registry.root)?;
    let git = |args: &[&OsStr]| {
        let mut cmd = issue::command("git", registry.root).ok()?;
        cmd.env("GIT_DIR", crate::paths::plain(commit_dir).as_os_str())
            .env(
                "GIT_WORK_TREE",
                crate::paths::plain(&archive.top).as_os_str(),
            )
            .env(
                "GIT_INDEX_FILE",
                crate::paths::plain(&commit_dir.join("index")).as_os_str(),
            )
            .args(&worktree_config)
            .args(args)
            .stderr(Stdio::inherit());
        cmd.output().ok()
    };
    if !git(&[
        OsStr::new("read-tree"),
        os_from_bytes(archive.head_id()).as_os_str(),
    ])
    .is_some_and(|out| out.status.success())
    {
        return None;
    }
    let mut add_args: Vec<OsString> = vec![
        "--literal-pathspecs".into(),
        "add".into(),
        "-A".into(),
        "-f".into(),
        "--".into(),
    ];
    add_args.extend(paths.iter().map(|p| os_from_bytes(p)));
    if !git(&add_args.iter().map(OsString::as_os_str).collect::<Vec<_>>())
        .is_some_and(|out| out.status.success())
    {
        return None;
    }
    let tree = git(&[OsStr::new("write-tree")]).filter(|out| out.status.success())?;
    let mut cmd = issue::command("git", registry.root).ok()?;
    cmd.env("GIT_DIR", crate::paths::plain(commit_dir).as_os_str())
        .env(
            "GIT_WORK_TREE",
            crate::paths::plain(&archive.top).as_os_str(),
        )
        .env(
            "GIT_INDEX_FILE",
            crate::paths::plain(&commit_dir.join("index")).as_os_str(),
        )
        .args(&worktree_config)
        .args(["commit", "--quiet", "-m", "Archive issue documents"])
        .stdout(Stdio::from(io::stderr()))
        .stderr(Stdio::from(io::stderr()));
    if !cmd.status().is_ok_and(|status| status.success()) {
        return None;
    }
    let new = git(&[
        OsStr::new("rev-parse"),
        OsStr::new("--verify"),
        OsStr::new("HEAD"),
    ])
    .filter(|out| out.status.success())?;
    let new_commit = issue::strip_git_terminator(&new.stdout).to_vec();
    let meta = git(&[
        OsStr::new("show"),
        OsStr::new("-s"),
        OsStr::new("--format=%T %P %s"),
        os_from_bytes(&new_commit).as_os_str(),
    ])
    .filter(|out| out.status.success())?;
    let mut wanted = issue::strip_git_terminator(&tree.stdout).to_vec();
    wanted.push(b' ');
    wanted.extend_from_slice(archive.head_id());
    wanted.extend_from_slice(b" Archive issue documents");
    if issue::strip_git_terminator(&meta.stdout) != wanted.as_slice() {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: a hook changed the archive commit\n");
        return None;
    }
    for path in docs {
        if !candidate_match(archive, registry.root, path, &new_commit) {
            let mut err = io::stderr().lock();
            let _ = err.write_all(
                format!("blt-loop: a hook changed the archive files in {path}\n").as_bytes(),
            );
            return None;
        }
    }
    for file in issue_files {
        let work = registry.root.join(os_from_bytes(file));
        let broken = work.is_symlink() || !work.is_file() || {
            let file_hash = status::hash_file(&archive.top, &work);
            let mut spec = new_commit.clone();
            spec.push(b':');
            spec.extend_from_slice(archive.prefix.as_bytes());
            spec.extend_from_slice(file);
            let saved = archive_git_output(
                &archive.top,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("--verify"),
                    os_from_bytes(&spec).as_os_str(),
                ],
            )
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec());
            file_hash.is_none() || file_hash != saved
        };
        if broken {
            let mut err = io::stderr().lock();
            let _ = err.write_all(
                format!(
                    "blt-loop: a hook changed the archive files in {}\n",
                    String::from_utf8_lossy(file)
                )
                .as_bytes(),
            );
            return None;
        }
    }
    Some(new_commit)
}

fn commit_apply(
    registry: &Registry,
    archive: &status::Archive,
    docs: &[String],
    issue_files: &[Vec<u8>],
    paths: &[Vec<u8>],
) -> u8 {
    let root = registry.root;
    let signals = ArchiveSignals::install();
    let mut committed = false;
    let mut index_touched = false;
    let Some(git_dir) = absolute_git_dir(root) else {
        return 2;
    };
    let index = archive_git_output(
        root,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--git-path"),
            OsStr::new("index"),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec());
    let Some(index) = index else {
        return 2;
    };
    let index = PathBuf::from(os_from_bytes(&index));
    let index = if index.is_absolute() {
        index
    } else {
        root.join(index)
    };
    let Ok(tmp) = temp_dir(&git_dir) else {
        return 2;
    };
    let mut result = 2u8;
    let out = (|| -> Result<(), Vec<u8>> {
        fs::create_dir(tmp.join("saved")).map_err(|_| Vec::new())?;
        fs::create_dir(tmp.join("commit")).map_err(|_| Vec::new())?;
        if index.exists() {
            copy_preserving_times(&index, &tmp.join("index")).map_err(|_| Vec::new())?;
        }
        for path in docs {
            let key = Path::new(path)
                .file_name()
                .unwrap_or_else(|| OsStr::new(path));
            fs::create_dir(tmp.join("saved").join(key)).map_err(|_| Vec::new())?;
            copy_preserving_times(
                &root.join(path).join("summary.md"),
                &tmp.join("saved").join(key).join("summary.md"),
            )
            .map_err(|_| Vec::new())?;
        }
        let common = archive_git_output(
            &archive.top,
            &[OsStr::new("rev-parse"), OsStr::new("--git-common-dir")],
        )
        .filter(|out| out.status.success())
        .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
        .and_then(|rel| {
            let path = PathBuf::from(os_from_bytes(&rel));
            let path = if path.is_absolute() {
                path
            } else {
                archive.top.join(path)
            };
            crate::paths::canonical(path).ok()
        });
        let Some(common) = common else {
            return Err(b"archive commit failed".to_vec());
        };
        let mut head = archive.head_id().to_vec();
        head.push(b'\n');
        let mut common_bytes = path_bytes(&common).into_owned();
        common_bytes.push(b'\n');
        fs::write(tmp.join("commit").join("commondir"), &common_bytes).map_err(|_| Vec::new())?;
        fs::write(tmp.join("commit").join("HEAD"), &head).map_err(|_| Vec::new())?;
        let Some(new_commit) = candidate(
            registry,
            archive,
            &tmp.join("commit"),
            docs,
            issue_files,
            paths,
        ) else {
            return Err(b"archive commit failed".to_vec());
        };
        signals.check()?;
        index_touched = true;
        signals.check()?;
        let mut reset_args: Vec<OsString> = vec![
            "--literal-pathspecs".into(),
            "reset".into(),
            "-q".into(),
            "--no-refresh".into(),
            os_from_bytes(&new_commit),
            "--".into(),
        ];
        reset_args.extend(paths.iter().map(|p| os_from_bytes(p)));
        let reset = issue::command("git", root)
            .ok()
            .and_then(|mut cmd| cmd.args(&reset_args).stderr(Stdio::inherit()).status().ok());
        if !reset.is_some_and(|status| status.success()) {
            return Err(Vec::new());
        }
        signals.check()?;
        let mut cmd = match issue::command("git", root) {
            Ok(cmd) => cmd,
            Err(_) => return Err(Vec::new()),
        };
        cmd.env(
            "GIT_INDEX_FILE",
            crate::paths::plain(&tmp.join("commit").join("index")).as_os_str(),
        )
        .args([
            OsStr::new("update-ref"),
            OsStr::new("-m"),
            OsStr::new("commit: Archive issue documents"),
            OsStr::new("HEAD"),
            os_from_bytes(&new_commit).as_os_str(),
            os_from_bytes(archive.head_id()).as_os_str(),
        ])
        .stderr(Stdio::inherit());
        signals.check()?;
        if !cmd.status().is_ok_and(|status| status.success()) {
            return Err(Vec::new());
        }
        committed = true;
        signals.check()?;
        Ok(())
    })();
    match out {
        Ok(()) => result = 0,
        Err(message) if !message.is_empty() => {
            let mut err = io::stderr().lock();
            let _ = err.write_all(b"blt-loop: ");
            let _ = err.write_all(&message);
            let _ = err.write_all(b"\n");
        }
        Err(_) => {}
    }
    commit_cleanup(root, &tmp, &index, docs, index_touched, committed, result)
}

pub(crate) fn close(
    args: &[OsString],
    root: &Path,
    blt_dir: Option<&[u8]>,
    loop_name: &[u8],
) -> io::Result<u8> {
    let registry = Registry {
        root,
        blt_dir,
        loop_name,
    };
    let Some(mut archive) = status::archive_top(root) else {
        let mut message = b"the registry ".to_vec();
        message.extend_from_slice(&path_bytes(root));
        message.extend_from_slice(b" is not in a git repository");
        return crate::refuse(&message, None);
    };
    if !archive.head(root) {
        let mut message = b"the registry ".to_vec();
        message.extend_from_slice(&path_bytes(root));
        message.extend_from_slice(b" is not in a git repository");
        return crate::refuse(&message, None);
    }
    let registry_path = blt_dir.map(os_from_bytes);
    let reg = registry_path
        .as_ref()
        .and_then(|path| Path::new(path).file_name())
        .unwrap_or(OsStr::new(".blt"))
        .to_os_string();
    let close_loop = registry.loop_command();
    let mut seen: Vec<String> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    let mut list = Vec::new();
    for arg in args {
        let issue = match registry.load(arg.as_os_str()) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if seen.contains(&issue.id) {
            continue;
        }
        seen.push(issue.id.clone());
        ids.push(issue.id.clone());
        list.push(b' ');
        list.extend_from_slice(&quote(issue.id.as_bytes(), false));
    }
    let mut again = b"a person fixes the cause, then runs ".to_vec();
    again.extend_from_slice(&close_loop);
    again.extend_from_slice(b" close");
    again.extend_from_slice(&list);
    again.extend_from_slice(b" again");
    let mut docs: Vec<String> = Vec::new();
    let mut issue_files: Vec<Vec<u8>> = Vec::new();
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for id in &ids {
        let issue = match registry.load(OsStr::new(id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        let closed_dir = PathBuf::from(&reg).join("closed");
        let open_dir = PathBuf::from(&reg).join("open");
        let closed_file = closed_dir.join(format!("{}.md", issue.key));
        let open_file = open_dir.join(format!("{}.md", issue.key));
        let unsafe_path = !status::archive_safe_paths(root, &issue.docs)
            || root.join(&closed_dir).is_symlink()
            || root.join(&open_dir).is_symlink()
            || root.join(&closed_file).is_symlink()
            || root.join(&open_file).is_symlink();
        if unsafe_path {
            return crate::refuse(
                format!("unsafe document path for {}", issue.id).as_bytes(),
                None,
            );
        }
        if !status::archive_is_archived(root, &issue.docs) {
            let next = status::next_step(&issue, loop_name);
            return crate::refuse(
                format!("{} has no uncommitted summary.md.", issue.id).as_bytes(),
                Some(&next),
            );
        }
        if status::archive_head_summary_only(&archive, &issue.docs) {
            return crate::refuse(
                format!("the archive of {} is already committed in HEAD.", issue.id).as_bytes(),
                None,
            );
        }
        let staged = issue::git_run(
            root,
            &[
                OsStr::new("diff"),
                OsStr::new("--cached"),
                OsStr::new("--quiet"),
                OsStr::new("--"),
                OsStr::new(&issue.docs),
            ],
        );
        if !staged.is_some_and(|out| out.status.success()) {
            return crate::refuse(
                format!(
                    "documents of {} have staged changes that are not in a commit",
                    issue.id
                )
                .as_bytes(),
                Some(&again),
            );
        }
        let Some(dirty) = status::archive_status(root, &issue.docs, true) else {
            return crate::refuse(
                format!("cannot inspect documents of {}", issue.id).as_bytes(),
                None,
            );
        };
        if text::lines(&dirty)
            .filter(|line| !line.is_empty())
            .any(|line| !line.starts_with(b" D "))
        {
            return crate::refuse(
                format!(
                    "documents of {} have changes other than summary.md",
                    issue.id
                )
                .as_bytes(),
                Some(&again),
            );
        }
        let tracked = issue::git_run(
            root,
            &[
                OsStr::new("ls-files"),
                OsStr::new("-v"),
                OsStr::new("--"),
                OsStr::new(&issue.docs),
            ],
        );
        let Some(tracked) = tracked.filter(|out| out.status.success()) else {
            return crate::refuse(
                format!("cannot inspect documents of {}", issue.id).as_bytes(),
                None,
            );
        };
        if text::lines(&tracked.stdout)
            .filter(|line| !line.is_empty())
            .any(|line| !line.starts_with(b"H "))
        {
            return crate::refuse(
                format!(
                    "Git hides documents of {}; clear their index flags first",
                    issue.id
                )
                .as_bytes(),
                None,
            );
        }
        if let Err(problem) = summary_problem(
            &archive,
            &issue.docs_path().join("summary.md"),
            &issue,
            &issue.docs,
        ) {
            let mut next = b"fix ".to_vec();
            next.extend_from_slice(issue.docs.as_bytes());
            next.extend_from_slice(b"/summary.md, then run ");
            next.extend_from_slice(&close_loop);
            next.extend_from_slice(b" close");
            next.extend_from_slice(&list);
            next.extend_from_slice(b" again");
            return crate::refuse(&problem, Some(&next));
        }
        docs.push(issue.docs.clone());
        paths.push(issue.docs.as_bytes().to_vec());
        for file in [&closed_file, &open_file] {
            let rel = path_bytes(file).into_owned();
            if root.join(file).is_file() {
                issue_files.push(rel.clone());
                paths.push(rel);
            } else {
                let mut spec = archive.head_id().to_vec();
                spec.push(b':');
                spec.extend_from_slice(archive.prefix.as_bytes());
                spec.extend_from_slice(&rel);
                let exists = issue::git_run(
                    &archive.top,
                    &[
                        OsStr::new("cat-file"),
                        OsStr::new("-e"),
                        os_from_bytes(&spec).as_os_str(),
                    ],
                );
                if exists.is_some_and(|out| out.status.success()) {
                    paths.push(rel);
                }
            }
        }
    }
    let stats_rel = PathBuf::from(&reg).join("stats.jsonl");
    if root.join(&stats_rel).is_file() {
        let rel = path_bytes(&stats_rel).into_owned();
        if !paths.contains(&rel) {
            issue_files.push(rel.clone());
            paths.push(rel);
        }
    }
    if commit_apply(&registry, &archive, &docs, &issue_files, &paths) != 0 {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"Next: ");
        let _ = err.write_all(&again);
        let _ = err.write_all(b"\n");
        return Ok(2);
    }
    let mut out = io::stdout().lock();
    for id in &ids {
        let issue = match registry.load(OsStr::new(id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if issue::role_note("archive-auditor", &issue.notes)
            .is_some_and(|note| note.ends_with(": archive audit: changes needed"))
        {
            let mut err = io::stderr().lock();
            let _ = writeln!(
                err,
                "blt-loop: warning: the last archive audit of {} says changes needed",
                issue.id
            );
        }
        let _ = writeln!(out, "{}: archive committed", issue.id);
    }
    let short = archive_git_output(
        root,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--short"),
            OsStr::new("HEAD"),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
    .unwrap_or_default();
    let _ = out.write_all(b"Archive commit: ");
    let _ = out.write_all(&short);
    let _ = out.write_all(b"\n\nNext: none\n");
    Ok(0)
}

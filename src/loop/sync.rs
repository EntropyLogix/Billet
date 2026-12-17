mod contribute;
mod merge;

pub(crate) use contribute::run as run_contribute;

use crate::issue::{self, command};
use crate::session_state::{pid_running, root_hash, session_running, state_root};
use crate::{os_from_bytes, path_bytes, quote, status};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::sync::atomic::{AtomicU8, Ordering};

#[cfg(unix)]
static RECEIVED: AtomicU8 = AtomicU8::new(0);

#[cfg(unix)]
extern "C" fn mark(sig: std::ffi::c_int) {
    RECEIVED.store(sig as u8, Ordering::Relaxed);
}

struct Signals {
    #[cfg(unix)]
    prior: [(std::ffi::c_int, usize); 3],
}

impl Signals {
    #[cfg(unix)]
    fn install() -> Signals {
        unsafe extern "C" {
            fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
        }
        RECEIVED.store(0, Ordering::Relaxed);
        let mut prior = [(0, 0usize); 3];
        for (index, sig) in [1, 2, 15].into_iter().enumerate() {
            prior[index] = (sig, unsafe { signal(sig, mark as *const () as usize) });
        }
        Signals { prior }
    }

    #[cfg(not(unix))]
    fn install() -> Signals {
        Signals {}
    }

    fn code(&self) -> Option<u8> {
        #[cfg(unix)]
        {
            let got = RECEIVED.load(Ordering::Relaxed);
            (got != 0).then(|| got.saturating_add(128))
        }
        #[cfg(not(unix))]
        None
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            unsafe extern "C" {
                fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
            }
            for (sig, handler) in self.prior {
                unsafe { signal(sig, handler) };
            }
        }
    }
}

#[derive(Default)]
struct Upstream {
    open: BTreeMap<Vec<u8>, Option<Vec<u8>>>,
    closed: BTreeMap<Vec<u8>, Option<Vec<u8>>>,
    max: u64,
}

struct Sync {
    root: PathBuf,
    main: PathBuf,
    reg_rel: String,
    registry: Option<Vec<u8>>,
    loop_name: Vec<u8>,
    prefix: String,
    common: PathBuf,
    code: Option<PathBuf>,
    mb: Vec<u8>,
    upname: Vec<u8>,
    upref: Vec<u8>,
    work: PathBuf,
    up: Upstream,
    signals: Option<Signals>,
    hold: Option<billet::hold::Guard>,
    contribution: Option<Vec<u8>>,
    steps: Vec<crate::text::steps::Step>,
    current_step: Cell<usize>,
}

struct ForkLock {
    root: PathBuf,
    main: PathBuf,
    tmp: PathBuf,
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn say(line: &[u8]) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(line);
    let _ = out.write_all(b"\n");
}

fn refuse_lines(message: &[u8], extra: &[Vec<u8>]) -> u8 {
    refuse_lines_with_step(message, extra, None)
}

fn refuse_lines_with_step(message: &[u8], extra: &[Vec<u8>], step: Option<&[u8]>) -> u8 {
    let mut err = io::stderr().lock();
    let _ = err.write_all(b"blt-loop: ");
    let _ = err.write_all(message);
    let _ = err.write_all(b"\n");
    let mut wrote_step = false;
    for line in extra {
        if !wrote_step
            && let Some(step) = step
            && (line.starts_with(b"Next:") || line.starts_with(b"Verdict:"))
        {
            let _ = err.write_all(step);
            let _ = err.write_all(b"\n");
            wrote_step = true;
        }
        let _ = err.write_all(line);
        let _ = err.write_all(b"\n");
    }
    if !wrote_step && let Some(step) = step {
        let _ = err.write_all(step);
        let _ = err.write_all(b"\n");
    }
    2
}

fn plural(n: u64, word: &str) -> Vec<u8> {
    if n == 1 {
        cat(&[b"1 ", word.as_bytes()])
    } else {
        cat(&[n.to_string().as_bytes(), b" ", word.as_bytes(), b"s"])
    }
}

fn number_of(data: &[u8]) -> Option<&[u8]> {
    for line in data.split(|b| *b == b'\n').take(8) {
        if let Some(rest) = line.strip_prefix(b"number: ")
            && !rest.is_empty()
            && rest.iter().all(u8::is_ascii_digit)
        {
            return Some(rest);
        }
    }
    None
}

fn trimmed(data: &[u8]) -> &[u8] {
    let mut end = data.len();
    while end > 0 && data[end - 1] == b'\n' {
        end -= 1;
    }
    &data[..end]
}

fn remove_entry(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

fn tar_size(field: &[u8]) -> Option<u64> {
    let digits: Vec<u8> = field
        .iter()
        .copied()
        .filter(|b| *b != 0 && *b != b' ')
        .collect();
    if digits.is_empty() || !digits.iter().all(|b| (b'0'..=b'7').contains(b)) {
        return None;
    }
    let text = std::str::from_utf8(&digits).ok()?;
    u64::from_str_radix(text, 8).ok()
}

fn tar_cstr(field: &[u8]) -> Vec<u8> {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    field[..end].to_vec()
}

fn pax_path(data: &[u8]) -> Option<Vec<u8>> {
    let mut pos = 0usize;
    while pos < data.len() {
        let mut end = pos;
        while end < data.len() && data[end].is_ascii_digit() {
            end += 1;
        }
        if end == pos || data.get(end) != Some(&b' ') {
            break;
        }
        let len: usize = std::str::from_utf8(&data[pos..end]).ok()?.parse().ok()?;
        let next = pos.checked_add(len)?;
        if next <= end {
            return None;
        }
        let record = data.get(end + 1..next)?;
        let record = record.strip_suffix(b"\n").unwrap_or(record);
        if let Some(value) = record.strip_prefix(b"path=") {
            return Some(value.to_vec());
        }
        pos = next;
    }
    None
}

fn tar_entries(data: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut pax: Option<Vec<u8>> = None;
    while pos + 512 <= data.len() {
        let header = &data[pos..pos + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        pos += 512;
        let Some(size) = tar_size(&header[124..136]) else {
            break;
        };
        let mut name = tar_cstr(&header[..100]);
        let magic = &header[257..263];
        if magic == b"ustar\0" || magic == b"ustar " {
            let prefix = tar_cstr(&header[345..500]);
            if !prefix.is_empty() {
                name = cat(&[&prefix, b"/", &name]);
            }
        }
        let kind = header[156];
        let Some(size) = usize::try_from(size).ok() else {
            break;
        };
        let Some(end) = pos.checked_add(size) else {
            break;
        };
        let Some(blocks) = size.checked_add(511).map(|n| n / 512 * 512) else {
            break;
        };
        let Some(next) = pos.checked_add(blocks) else {
            break;
        };
        if end > data.len() || next > data.len() {
            break;
        }
        let body = &data[pos..end];
        match kind {
            b'x' => pax = pax_path(body),
            b'0' | 0 => {
                if let Some(path) = pax.take() {
                    name = path;
                }
                out.push((name, body.to_vec()));
            }
            _ => pax = None,
        }
        pos = next;
    }
    out
}

fn git_silent(root: &Path, main: &Path, args: &[&[u8]]) {
    let Some(mut cmd) = command("git", root).ok() else {
        return;
    };
    cmd.arg("-C").arg(crate::paths::plain(main).as_ref());
    for arg in args {
        cmd.arg(os_from_bytes(arg));
    }
    let _ = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn clear(root: &Path, main: &Path, tmp: &Path) {
    let work = tmp.join("work");
    if work.is_dir() {
        git_silent(
            root,
            main,
            &[b"worktree", b"remove", b"--force", &path_bytes(&work)],
        );
    }
    if let Ok(entries) = fs::read_dir(tmp) {
        for entry in entries.flatten() {
            if entry.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            remove_entry(&entry.path());
        }
    }
    git_silent(root, main, &[b"worktree", b"prune"]);
}

fn cleanup(root: &Path, main: &Path, tmp: &Path) {
    clear(root, main, tmp);
    remove_entry(tmp);
    git_silent(root, main, &[b"worktree", b"prune"]);
}

impl ForkLock {
    fn acquire(sync: &mut Sync) -> Result<ForkLock, u8> {
        let tmp = sync.common.join("blt-loop-fork");
        let mut tries = 0;
        while fs::create_dir(&tmp).is_err() {
            let content = fs::read(tmp.join(".pid")).unwrap_or_default();
            let mut lines = content.split(|b| *b == b'\n');
            let pid = lines.next().unwrap_or_default();
            if !pid.is_empty() && pid_running(pid) {
                let what = lines.next().unwrap_or_default();
                let message = cat(&[what, b" runs in this repository (process ", pid, b")."]);
                let next = cat(&[b"wait for it, then run ", &sync.again(), b" again"]);
                return Err(sync.refuse(&message, &[cat(&[b"Next: ", &next])]));
            }
            cleanup(&sync.root, &sync.main, &tmp);
            tries += 1;
            if tries >= 5 {
                let message = cat(&[b"cannot make ", &path_bytes(&tmp)]);
                return Err(sync.refuse(&message, &[]));
            }
        }
        sync.signals = Some(Signals::install());
        let lock = ForkLock {
            root: sync.root.clone(),
            main: sync.main.clone(),
            tmp,
        };
        lock.mark(sync);
        Ok(lock)
    }

    fn mark(&self, sync: &Sync) {
        let mark = cat(&[
            std::process::id().to_string().as_bytes(),
            b"\n",
            &sync.again(),
            b"\n",
        ]);
        let _ = fs::write(self.tmp.join(".pid"), mark);
    }

    fn clear(&self) {
        clear(&self.root, &self.main, &self.tmp);
    }
}

impl Drop for ForkLock {
    fn drop(&mut self) {
        cleanup(&self.root, &self.main, &self.tmp);
    }
}

type NumLine = (Vec<u8>, Vec<u8>, Option<Vec<u8>>, Vec<u8>);

#[derive(Clone, Copy)]
enum PickFilter<'a> {
    Closed(&'a [Vec<u8>]),
    Registry,
}

fn registry_path(path: &[u8]) -> bool {
    let mut parts = path.split(|b| *b == b'/');
    let mut last = parts.next().unwrap_or_default();
    for part in parts {
        if last == b".blt" {
            return true;
        }
        last = part;
    }
    false
}

struct Replay {
    head: Vec<u8>,
    kept: u64,
    map: Vec<Vec<u8>>,
    dropped: BTreeMap<Vec<u8>, u64>,
}

fn issue_key(reg_rel: &str, path: &[u8]) -> Option<Vec<u8>> {
    let prefix = cat(&[reg_rel.as_bytes(), b"/"]);
    let rest = path.strip_prefix(prefix.as_slice())?;
    let name = rest
        .strip_prefix(b"open/")
        .or_else(|| rest.strip_prefix(b"closed/"))?;
    if name.contains(&b'/') || !name.ends_with(b".md") {
        return None;
    }
    Some(name[..name.len() - 3].to_vec())
}

impl Sync {
    fn tool(&self, name: &str) -> Option<Command> {
        let mut cmd = command(name, &self.root).ok()?;
        if let Some(dir) = &self.registry {
            cmd.env("BLT_DIR", os_from_bytes(dir));
        }
        Some(cmd)
    }

    fn git(&self, dir: &Path, args: &[&[u8]]) -> Command {
        let mut cmd = self.tool("git").unwrap_or_else(|| {
            let mut cmd = Command::new("git");
            cmd.current_dir(&self.root);
            cmd
        });
        cmd.arg("-C").arg(crate::paths::plain(dir).as_ref());
        for arg in args {
            cmd.arg(os_from_bytes(arg));
        }
        cmd
    }

    fn git_wt(&self, args: &[&[u8]]) -> Command {
        self.git_opts(&[], args)
    }

    fn git_opts(&self, opts: &[&[u8]], args: &[&[u8]]) -> Command {
        let mut cmd = self.tool("git").unwrap_or_else(|| {
            let mut cmd = Command::new("git");
            cmd.current_dir(&self.root);
            cmd
        });
        cmd.arg("-C")
            .arg(crate::paths::plain(&self.work).as_ref())
            .arg("-c")
            .arg("core.hooksPath=/dev/null");
        for opt in opts {
            cmd.arg("-c").arg(os_from_bytes(opt));
        }
        for arg in args {
            cmd.arg(os_from_bytes(arg));
        }
        cmd
    }

    fn sig(&self) -> Result<(), u8> {
        match self.signals.as_ref().and_then(|s| s.code()) {
            Some(code) => Err(code),
            None => Ok(()),
        }
    }

    fn out(cmd: &mut Command) -> Option<(Vec<u8>, bool)> {
        let out = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .output()
            .ok()?;
        Some((out.stdout, out.status.success()))
    }

    fn out_null(cmd: &mut Command) -> Option<(Vec<u8>, bool)> {
        let out = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        Some((out.stdout, out.status.success()))
    }

    fn merged(mut cmd: Command) -> Option<(Vec<u8>, bool)> {
        let (mut reader, writer) = io::pipe().ok()?;
        cmd.stdout(writer.try_clone().ok()?).stderr(writer);
        let mut child = cmd.spawn().ok()?;
        drop(cmd);
        let mut data = Vec::new();
        let _ = reader.read_to_end(&mut data);
        let status = child.wait().ok()?;
        Some((data, status.success()))
    }

    fn quiet(cmd: &mut Command) -> bool {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn inherit(cmd: &mut Command) -> bool {
        cmd.status().map(|s| s.success()).unwrap_or(false)
    }

    fn start_steps(&mut self, steps: Vec<crate::text::steps::Step>) {
        crate::text::steps::print_list(&steps);
        self.steps = steps;
        self.current_step.set(0);
        if let Some(step) = self.steps.first() {
            println!("{}", crate::text::steps::line(0, self.steps.len(), step));
        }
    }

    fn begin_step(&self, index: usize) {
        if index >= self.steps.len() || self.current_step.get() == index {
            return;
        }
        self.current_step.set(index);
        let step = &self.steps[index];
        println!(
            "{}",
            crate::text::steps::line(index, self.steps.len(), step)
        );
    }

    fn stop_step_line(&self) -> Option<String> {
        let index = self.current_step.get();
        let step = self.steps.get(index)?;
        Some(crate::text::steps::stopped(index, self.steps.len(), step))
    }

    fn refuse(&self, message: &[u8], extra: &[Vec<u8>]) -> u8 {
        let step = self.stop_step_line();
        refuse_lines_with_step(message, extra, step.as_deref().map(str::as_bytes))
    }

    fn loop_cmd(&self) -> Vec<u8> {
        match &self.registry {
            Some(dir) => cat(&[b"BLT_DIR=", &quote(dir, false), b" ", &self.loop_name]),
            None => self.loop_name.clone(),
        }
    }

    fn action(&self) -> &[u8] {
        if self.contribution.is_some() {
            b"contribute"
        } else {
            b"sync"
        }
    }

    fn again(&self) -> Vec<u8> {
        match &self.contribution {
            Some(id) => cat(&[&self.loop_cmd(), b" contribute ", id]),
            None => cat(&[&self.loop_cmd(), b" sync"]),
        }
    }

    fn registry_dir(&self) -> PathBuf {
        match &self.registry {
            Some(dir) => PathBuf::from(os_from_bytes(dir)),
            None => self.main.join(&self.reg_rel),
        }
    }

    fn acquire_hold(&mut self) -> Result<(), u8> {
        if self.hold.is_some() {
            return Ok(());
        }
        let billet = self.registry_dir();
        let command = String::from_utf8_lossy(&self.again()).into_owned();
        match billet::hold::acquire(&billet, &command) {
            Ok(guard) => {
                self.hold = Some(guard);
                Ok(())
            }
            Err(e) => {
                let message = cat(&[
                    b"cannot make the number hold file in ",
                    &path_bytes(&billet),
                    b": ",
                    e.as_bytes(),
                ]);
                let next = cat(&[b"fix the cause, then run ", &self.again(), b" again"]);
                Err(self.stop(&message, &next))
            }
        }
    }

    fn status_has_changes(&self, data: &[u8]) -> bool {
        let hold_rel = cat(&[self.reg_rel.as_bytes(), b"/", billet::hold::FILE.as_bytes()]);
        data.split(|b| *b == b'\n')
            .any(|line| !line.is_empty() && line.get(3..) != Some(hold_rel.as_slice()))
    }

    fn stop(&self, message: &[u8], next: &[u8]) -> u8 {
        let line = cat(&[b"Next: ", next]);
        self.refuse(message, &[line])
    }

    fn run_again(&self, message: &[u8], next: &[u8]) -> u8 {
        self.stop(
            message,
            &cat(&[next, b", then run ", &self.again(), b" again"]),
        )
    }

    fn checks(&mut self) -> Result<(Vec<u8>, Option<Vec<u8>>), u8> {
        self.sig()?;
        let main = self.main.clone();
        if !Self::quiet(&mut self.git(&main, &[b"remote", b"get-url", b"upstream"])) {
            return Err(self.run_again(
                b"there is no remote upstream.",
                b"git remote add upstream URL (the repository you forked)",
            ));
        }
        let up_url = Self::out(&mut self.git(&main, &[b"remote", b"get-url", b"upstream"]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
        let mut origin_url = None;
        if self.contribution.is_some() {
            origin_url = Some(self.check_contribute_remotes(&up_url)?);
        }
        let (heads, ok) =
            Self::merged(self.git(&main, &[b"ls-remote", b"--symref", b"upstream", b"HEAD"]))
                .unwrap_or_default();
        self.sig()?;
        if !ok {
            let next = cat(&[
                b"Next: fix the cause (access to upstream), then run ",
                &self.again(),
                b" again",
            ]);
            return Err(self.refuse(
                b"git ls-remote upstream failed:",
                &[trimmed(&heads).to_vec(), next],
            ));
        }
        let mut mb = Vec::new();
        for line in heads.split(|b| *b == b'\n') {
            let Some(rest) = line.strip_prefix(b"ref: refs/heads/") else {
                continue;
            };
            if rest.len() > 5
                && rest.ends_with(b"HEAD")
                && rest[rest.len() - 5].is_ascii_whitespace()
            {
                mb = rest[..rest.len() - 5].to_vec();
                break;
            }
        }
        if mb.is_empty() {
            return Err(self.run_again(
                b"cannot tell the main branch of upstream.",
                b"check the remote upstream",
            ));
        }
        self.upname = cat(&[b"upstream/", &mb]);
        self.upref = cat(&[b"refs/remotes/upstream/", &mb]);
        self.mb = mb;
        let branch =
            Self::out(&mut self.git(&main, &[b"symbolic-ref", b"-q", b"--short", b"HEAD"]))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
        self.sig()?;
        if self.code.as_ref().is_some_and(|code| *code != self.main) || branch != self.mb {
            let message = cat(&[
                self.action(),
                b" runs in the main checkout ",
                &path_bytes(&self.main),
                b", on ",
                &self.mb,
                b".",
            ]);
            let next = cat(&[
                b"cd ",
                &quote(&path_bytes(&self.main), false),
                b" && git switch ",
                &self.mb,
            ]);
            return Err(self.run_again(&message, &next));
        }
        let dirty = Self::out(&mut self.git(&main, &[b"status", b"--porcelain"]))
            .map(|(data, _)| data)
            .unwrap_or_default();
        if self.status_has_changes(&dirty) {
            return Err(self.run_again(
                &cat(&[&self.mb, b" has changes that are not committed."]),
                b"commit or stash them",
            ));
        }
        self.sessions()?;
        self.stay()?;
        Ok((up_url, origin_url))
    }

    fn sessions(&self) -> Result<(), u8> {
        let hash = root_hash(&self.root).unwrap_or_default();
        let base = state_root().join("blt-loop").join(hash);
        let own = env::var_os("OWN_SESSION");
        let Ok(keys) = fs::read_dir(&base) else {
            return Ok(());
        };
        let mut key_dirs: Vec<PathBuf> = keys.flatten().map(|e| e.path()).collect();
        key_dirs.sort();
        for key_dir in key_dirs {
            let Ok(entries) = fs::read_dir(key_dir.join("sessions")) else {
                continue;
            };
            let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            dirs.sort();
            for dir in dirs {
                if !dir.join("info").is_file() {
                    continue;
                }
                if own.as_deref() == Some(dir.as_os_str()) {
                    continue;
                }
                if !session_running(&dir) {
                    continue;
                }
                let key = key_dir
                    .file_name()
                    .map(|name| name.as_encoded_bytes().to_vec())
                    .unwrap_or_default();
                let id = self.session_id(&key);
                let message = cat(&[
                    b"a blt-loop session runs for ",
                    &id,
                    b": ",
                    &self.mb,
                    b" must not change under it.",
                ]);
                let next = cat(&[
                    b"wait for it (",
                    &self.loop_cmd(),
                    b" session wait ",
                    &id,
                    b"), then run ",
                    &self.again(),
                    b" again",
                ]);
                return Err(self.stop(&message, &next));
            }
        }
        Ok(())
    }

    fn session_id(&self, key: &[u8]) -> Vec<u8> {
        let Some(mut cmd) = self.tool("blt") else {
            return key.to_vec();
        };
        cmd.arg("show").arg(os_from_bytes(key)).arg("--json");
        let Some((out, true)) = Self::out_null(&mut cmd) else {
            return key.to_vec();
        };
        let info: serde_json::Value = serde_json::from_slice(&out).unwrap_or_default();
        let id = match info.get("id") {
            Some(serde_json::Value::String(text)) => text.as_bytes().to_vec(),
            Some(serde_json::Value::Null) | None => Vec::new(),
            Some(other) => other.to_string().into_bytes(),
        };
        if id.is_empty() { key.to_vec() } else { id }
    }

    fn stay(&self) -> Result<(), u8> {
        self.sig()?;
        let (list, _) =
            Self::out(&mut self.git(&self.main.clone(), &[b"worktree", b"list", b"--porcelain"]))
                .unwrap_or_default();
        let lines: Vec<&[u8]> = trimmed(&list).split(|b| *b == b'\n').collect();
        let mut items: Vec<Vec<u8>> = Vec::new();
        let mut taken: Vec<Vec<u8>> = Vec::new();
        for record in lines
            .split(|line| line.is_empty())
            .filter(|record| !record.is_empty())
            .skip(1)
        {
            let mut path = Vec::new();
            let mut branch = Vec::new();
            for line in record {
                if let Some(rest) = line.strip_prefix(b"worktree ") {
                    path = rest.to_vec();
                } else if let Some(rest) = line.strip_prefix(b"branch refs/heads/") {
                    branch = rest.to_vec();
                }
            }
            if branch.is_empty() {
                items.push(cat(&[b"worktree ", &path, b" (detached)"]));
            } else {
                items.push(cat(&[b"worktree ", &path, b" (branch ", &branch, b")"]));
                taken.push(branch);
            }
        }
        let (branches, _) = Self::out(&mut self.git(
            &self.main.clone(),
            &[
                b"for-each-ref",
                b"--format=%(refname:short)",
                b"refs/heads/",
            ],
        ))
        .unwrap_or_default();
        for branch in trimmed(&branches).split(|b| *b == b'\n') {
            if branch.is_empty()
                || branch == self.mb.as_slice()
                || branch.starts_with(b"contribute/")
            {
                continue;
            }
            if taken.iter().any(|t| t.as_slice() == branch) {
                continue;
            }
            let refname = cat(&[b"refs/heads/", branch]);
            let local_mb = cat(&[b"refs/heads/", &self.mb]);
            if Self::inherit(&mut self.git(
                &self.main.clone(),
                &[b"merge-base", b"--is-ancestor", &refname, &local_mb],
            )) {
                continue;
            }
            items.push(cat(&[b"branch ", branch]));
        }
        if !items.is_empty() {
            let mut joined = Vec::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    joined.extend_from_slice(b", ");
                }
                joined.extend_from_slice(item);
            }
            let message = cat(&[
                &self.mb,
                b" moves in sync, and these would stay on the old ",
                &self.mb,
                b": ",
                &joined,
                b".",
            ]);
            let next = cat(&[
                b"finish them (",
                &self.loop_cmd(),
                b" close ID) or remove them, then run ",
                &self.again(),
                b" again",
            ]);
            return Err(self.stop(&message, &next));
        }
        self.sig()?;
        Ok(())
    }

    fn read_upstream(&mut self) {
        self.up = Upstream::default();
        let archive = Self::out_null(&mut self.git(
            &self.main.clone(),
            &[b"archive", &self.upref, b"--", self.reg_rel.as_bytes()],
        ));
        let Some((data, true)) = archive else {
            return;
        };
        let mut rel = self.reg_rel.clone().into_bytes();
        rel.push(b'/');
        for (path, body) in tar_entries(&data) {
            let Some(rest) = path.strip_prefix(rel.as_slice()) else {
                continue;
            };
            let Some(slash) = rest.iter().position(|b| *b == b'/') else {
                continue;
            };
            let (state, name) = (&rest[..slash], &rest[slash + 1..]);
            if name.contains(&b'/') || name.starts_with(b".") || !name.ends_with(b".md") {
                continue;
            }
            let key = name[..name.len() - 3].to_vec();
            let number = number_of(&body);
            let numeric = number.and_then(|n| std::str::from_utf8(n).ok()?.parse::<u64>().ok());
            match state {
                b"open" => {
                    if let Some(number) = numeric {
                        self.up.max = self.up.max.max(number);
                    }
                    self.up.open.insert(key, number.map(<[u8]>::to_vec));
                }
                b"closed" => {
                    if let Some(number) = numeric {
                        self.up.max = self.up.max.max(number);
                    }
                    self.up.closed.insert(key, number.map(<[u8]>::to_vec));
                }
                _ => {}
            }
        }
    }

    fn local_issues(&self) -> Vec<(Option<Vec<u8>>, Vec<u8>)> {
        let mut lines: Vec<NumLine> = Vec::new();
        for state in ["open", "closed"] {
            let dir = self.main.join(&self.reg_rel).join(state);
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            let mut names: Vec<OsString> = entries
                .flatten()
                .map(|e| e.file_name())
                .filter(|name| {
                    name.as_encoded_bytes().ends_with(b".md")
                        && !name.as_encoded_bytes().starts_with(b".")
                })
                .collect();
            names.sort();
            for name in names {
                let path = dir.join(&name);
                if !path.is_file() {
                    continue;
                }
                let bytes = name.as_encoded_bytes();
                let key = bytes[..bytes.len() - 3].to_vec();
                if self.up.open.contains_key(&key) || self.up.closed.contains_key(&key) {
                    continue;
                }
                let data = fs::read(&path).unwrap_or_default();
                let text = number_of(&data).map(<[u8]>::to_vec);
                let raw = text.as_deref().unwrap_or_default();
                let digits = &raw[raw.iter().position(|&b| b != b'0').unwrap_or(raw.len())..];
                let sort = digits.to_vec();
                let line = match &text {
                    Some(text) => cat(&[text, b" ", &key]),
                    None => cat(&[b" ", &key]),
                };
                lines.push((sort, line, text, key));
            }
        }
        lines.sort_by(|a, b| {
            a.0.len()
                .cmp(&b.0.len())
                .then(a.0.cmp(&b.0))
                .then(a.1.cmp(&b.1))
        });
        lines
            .into_iter()
            .map(|(_, _, text, key)| (text, key))
            .collect()
    }

    fn used_numbers(&self) -> Vec<u8> {
        let mut used = Vec::new();
        for state in ["open", "closed"] {
            let dir = self.main.join(&self.reg_rel).join(state);
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            let mut names: Vec<OsString> = entries
                .flatten()
                .map(|e| e.file_name())
                .filter(|name| {
                    name.as_encoded_bytes().ends_with(b".md")
                        && !name.as_encoded_bytes().starts_with(b".")
                })
                .collect();
            names.sort();
            for name in names {
                let path = dir.join(&name);
                if !path.is_file() {
                    continue;
                }
                let data = fs::read(&path).unwrap_or_default();
                used.push(b' ');
                if let Some(number) = number_of(&data) {
                    used.extend_from_slice(number);
                }
                used.push(b' ');
            }
        }
        used
    }

    fn renumber(&self) -> Result<(), u8> {
        let list = self.local_issues();
        let mut target = self.up.max;
        let mut pending: Vec<(Vec<u8>, Vec<u8>, u64)> = Vec::new();
        let mut lines: Vec<Vec<u8>> = Vec::new();
        for (number, key) in &list {
            let Some(number) = number else {
                continue;
            };
            target += 1;
            if number.as_slice() == target.to_string().as_bytes() {
                continue;
            }
            pending.push((key.clone(), number.clone(), target));
            lines.push(cat(&[
                self.prefix.as_bytes(),
                number,
                b" (",
                key,
                b") -> ",
                self.prefix.as_bytes(),
                target.to_string().as_bytes(),
            ]));
        }
        if pending.is_empty() {
            say(b"numbers: no change");
            return Ok(());
        }
        let mut used = self.used_numbers();
        while !pending.is_empty() {
            let mut rest = Vec::new();
            let mut moved = false;
            for (key, old, target) in pending {
                let marker = cat(&[b" ", target.to_string().as_bytes(), b" "]);
                if used.windows(marker.len()).any(|w| w == marker.as_slice()) {
                    rest.push((key, old, target));
                    continue;
                }
                let target_text = target.to_string().into_bytes();
                let ok = {
                    let mut cmd = match self.tool("blt") {
                        Some(cmd) => cmd,
                        None => return Err(2),
                    };
                    cmd.arg("update")
                        .arg(os_from_bytes(&key))
                        .arg("--number")
                        .arg(target.to_string())
                        .env(billet::hold::OWNER_ENV, std::process::id().to_string())
                        .stdout(Stdio::null())
                        .stderr(Stdio::inherit())
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false)
                };
                self.sig()?;
                if !ok {
                    let message = cat(&[
                        b"blt update ",
                        &key,
                        b" --number ",
                        &target_text,
                        b" failed.",
                    ]);
                    return Err(self.run_again(&message, b"fix the cause"));
                }
                let remove = cat(&[b" ", &old, b" "]);
                if let Some(pos) = used
                    .windows(remove.len())
                    .position(|w| w == remove.as_slice())
                {
                    used.splice(pos..pos + remove.len(), *b" ");
                }
                used.extend_from_slice(&cat(&[b" ", &target_text, b" "]));
                moved = true;
            }
            if !moved {
                return Err(self.stop(
                    b"the new numbers of the local issues wait for each other.",
                    &cat(&[
                        b"a person gives them numbers with blt update, then runs ",
                        &self.again(),
                        b" again",
                    ]),
                ));
            }
            pending = rest;
            self.sig()?;
        }
        for line in &lines {
            say(line);
        }
        let mut paths: Vec<Vec<u8>> = Vec::new();
        for (number, key) in &list {
            if number.is_none() {
                continue;
            }
            for state in ["open", "closed"] {
                let rel = cat(&[
                    self.reg_rel.as_bytes(),
                    b"/",
                    state.as_bytes(),
                    b"/",
                    key,
                    b".md",
                ]);
                if self.main.join(os_from_bytes(&rel)).is_file() {
                    paths.push(rel);
                }
            }
        }
        let mut add = self.git(&self.main.clone(), &[b"add", b"--"]);
        for path in &paths {
            add.arg(os_from_bytes(path));
        }
        let added = Self::quiet(&mut add);
        self.sig()?;
        let committed = added && {
            let mut commit = self.git(
                &self.main.clone(),
                &[
                    b"commit",
                    b"-q",
                    b"-m",
                    b"Renumber local issues after sync",
                    b"--",
                ],
            );
            for path in &paths {
                commit.arg(os_from_bytes(path));
            }
            Self::quiet(&mut commit)
        };
        self.sig()?;
        if !committed {
            return Err(self.stop(
                b"the commit of the new numbers failed.",
                b"fix the cause, then commit the changed issue files",
            ));
        }
        self.sig()?;
        let short =
            Self::out(&mut self.git(&self.main.clone(), &[b"rev-parse", b"--short=7", b"HEAD"]))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
        say(&cat(&[
            b"Committed: ",
            &short,
            b" Renumber local issues after sync",
        ]));
        Ok(())
    }

    fn diff_tree(&self, from: &[u8], to: &[u8]) -> Vec<Vec<u8>> {
        let (data, _) = Self::out(&mut self.git_wt(&[
            b"diff-tree",
            b"-r",
            b"--no-renames",
            b"--name-only",
            b"-z",
            from,
            to,
        ]))
        .unwrap_or_default();
        data.split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| p.to_vec())
            .collect()
    }

    fn filtered(&self, commit: &[u8], filter: PickFilter<'_>) -> Option<Vec<u8>> {
        let verify = cat(&[commit, b"^"]);
        let (parent, ok) =
            Self::out(&mut self.git_wt(&[b"rev-parse", b"-q", b"--verify", &verify]))?;
        let parent = trimmed(&parent).to_vec();
        if !ok || parent.is_empty() {
            return Some(commit.to_vec());
        }
        let paths: Vec<Vec<u8>> = self
            .diff_tree(&parent, commit)
            .into_iter()
            .filter(|path| match &filter {
                PickFilter::Closed(closed) => self.closed_path(path, closed).is_some(),
                PickFilter::Registry => registry_path(path),
            })
            .collect();
        if paths.is_empty() {
            return Some(commit.to_vec());
        }
        let index = self.tmp().join("filter-index");
        let _ = fs::remove_file(&index);
        let mut read = self.git(&self.work.clone(), &[b"read-tree", commit]);
        read.env("GIT_INDEX_FILE", crate::paths::plain(&index).as_os_str());
        if !Self::inherit(&mut read) {
            return None;
        }
        let mut info = Vec::new();
        for path in &paths {
            let entry = Self::out(&mut self.git_work_tree(&parent, path))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
            if entry.is_empty() {
                info.extend_from_slice(b"0 0000000000000000000000000000000000000000\t");
            } else {
                let mode = entry.split(|b| *b == b' ').next().unwrap_or_default();
                let rest = entry.get(mode.len() + 1..).unwrap_or_default();
                let head = rest.split(|b| *b == b'\t').next().unwrap_or_default();
                let sha = head.split(|b| *b == b' ').nth(1).unwrap_or_default();
                info.extend_from_slice(mode);
                info.push(b' ');
                info.extend_from_slice(sha);
                info.push(b'\t');
            }
            info.extend_from_slice(path);
            info.push(b'\n');
        }
        let mut update = self.git(&self.work.clone(), &[b"update-index", b"--index-info"]);
        update
            .env("GIT_INDEX_FILE", crate::paths::plain(&index).as_os_str())
            .stdin(Stdio::piped());
        let mut child = update.spawn().ok()?;
        {
            let mut stdin = child.stdin.take()?;
            stdin.write_all(&info).ok()?;
        }
        if !child.wait().ok()?.success() {
            return None;
        }
        let mut write = self.git(&self.work.clone(), &[b"write-tree"]);
        write.env("GIT_INDEX_FILE", crate::paths::plain(&index).as_os_str());
        let (tree, ok) = Self::out(&mut write)?;
        if !ok {
            return None;
        }
        let _ = fs::remove_file(&index);
        let (sha, ok) = Self::out(&mut self.git(
            &self.work.clone(),
            &[
                b"commit-tree",
                trimmed(&tree),
                b"-p",
                &parent,
                b"-m",
                b"filtered",
            ],
        ))?;
        ok.then(|| trimmed(&sha).to_vec())
    }

    fn git_work_tree(&self, rev: &[u8], path: &[u8]) -> Command {
        let mut cmd = self.tool("git").unwrap_or_else(|| {
            let mut cmd = Command::new("git");
            cmd.current_dir(&self.root);
            cmd
        });
        cmd.arg("-C")
            .arg(crate::paths::plain(&self.work).as_ref())
            .arg("-c")
            .arg("core.quotePath=false")
            .arg("ls-tree")
            .arg(os_from_bytes(rev))
            .arg("--")
            .arg(os_from_bytes(path));
        cmd
    }

    fn tmp(&self) -> PathBuf {
        self.work.parent().unwrap_or(&self.work).to_path_buf()
    }

    fn closed_path(&self, path: &[u8], closed: &[Vec<u8>]) -> Option<Vec<u8>> {
        for key in closed {
            let file1 = cat(&[self.reg_rel.as_bytes(), b"/open/", key, b".md"]);
            let file2 = cat(&[self.reg_rel.as_bytes(), b"/closed/", key, b".md"]);
            if path == file1.as_slice() || path == file2.as_slice() {
                return Some(key.clone());
            }
            let docs = cat(&[self.reg_rel.as_bytes(), b"/docs/", key, b"/"]);
            if path.starts_with(docs.as_slice()) {
                return Some(key.clone());
            }
        }
        None
    }

    fn unmerged(&self) -> Vec<Vec<u8>> {
        let (data, _) = Self::out(&mut self.git_wt(&[b"diff", b"--name-only", b"--diff-filter=U"]))
            .unwrap_or_default();
        trimmed(&data)
            .split(|b| *b == b'\n')
            .filter(|p| !p.is_empty())
            .map(|p| p.to_vec())
            .collect()
    }

    fn blob(&self, rev: &[u8], path: &[u8]) -> Option<Vec<u8>> {
        let spec = cat(&[rev, b":", path]);
        let mut cmd = self.git(&self.work.clone(), &[b"cat-file", b"-e", &spec]);
        if !Self::quiet(&mut cmd) {
            return None;
        }
        let (data, ok) = Self::out(&mut self.git(&self.work.clone(), &[b"show", &spec]))?;
        ok.then_some(data)
    }

    fn merge_issue(&self, commit: &[u8], key: &[u8]) -> Result<(), Vec<u8>> {
        let mut theirs = None;
        let mut ours = None;
        let mut base = None;
        let mut local = None;
        let parent = cat(&[commit, b"^"]);
        for state in [&b"open"[..], &b"closed"[..]] {
            let path = cat(&[self.reg_rel.as_bytes(), b"/", state, b"/", key, b".md"]);
            if let Some(data) = self.blob(commit, &path) {
                theirs = Some(data);
                local = Some(path.clone());
            }
            if let Some(data) = self.blob(&parent, &path) {
                base = Some(data);
            }
            if let Some(data) = self.blob(b"HEAD", &path) {
                ours = Some(data);
            }
        }
        let (Some(theirs), Some(ours), Some(base), Some(local)) = (theirs, ours, base, &local)
        else {
            return Err(cat(&[self.reg_rel.as_bytes(), b"/open/", key, b".md"]));
        };
        let Some(merged) = merge::issue_merge(&base, &ours, &theirs) else {
            return Err(local.clone());
        };
        for state in [&b"open"[..], &b"closed"[..]] {
            let path = cat(&[self.reg_rel.as_bytes(), b"/", state, b"/", key, b".md"]);
            if path != *local {
                let _ = Self::quiet(&mut self.git_wt(&[
                    b"rm",
                    b"-q",
                    b"-f",
                    b"--ignore-unmatch",
                    b"--",
                    &path,
                ]));
            }
        }
        let target = self.work.join(os_from_bytes(local));
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::write(&target, &merged).is_err() {
            return Err(local.clone());
        }
        let _ = Self::quiet(&mut self.git_wt(&[b"add", b"--", local]));
        Ok(())
    }

    fn resolve(&self, commit: &[u8], merge_issues: bool) -> Result<(), Vec<Vec<u8>>> {
        let mut conflicts: Vec<Vec<u8>> = Vec::new();
        let mut done: Vec<Vec<u8>> = Vec::new();
        for file in self.unmerged() {
            let key = merge_issues
                .then(|| issue_key(&self.reg_rel, &file))
                .flatten();
            match key {
                Some(key) if self.up.open.contains_key(&key) => {
                    if done.contains(&key) {
                        continue;
                    }
                    done.push(key.clone());
                    if let Err(path) = self.merge_issue(commit, &key) {
                        conflicts.push(path);
                    }
                }
                _ => conflicts.push(file),
            }
        }
        if !conflicts.is_empty() {
            return Err(conflicts);
        }
        if !self.unmerged().is_empty() {
            return Err(conflicts);
        }
        Ok(())
    }

    fn pick(&self, commit: &[u8], filter: PickFilter<'_>) -> Result<bool, Vec<Vec<u8>>> {
        let source = match filter {
            PickFilter::Closed([]) => commit.to_vec(),
            _ => match self.filtered(commit, filter) {
                Some(source) => source,
                None => return Err(vec![cat(&[b"the files of commit ", commit])]),
            },
        };
        let (out, ok) =
            Self::merged(self.git_wt(&[b"cherry-pick", b"-n", &source])).unwrap_or_default();
        if !ok {
            if !self.unmerged().is_empty() {
                self.resolve(commit, matches!(filter, PickFilter::Closed(_)))?;
            } else {
                let flat: Vec<u8> = out
                    .iter()
                    .map(|b| if *b == b'\n' { b' ' } else { *b })
                    .collect();
                return Err(vec![flat]);
            }
        }
        if Self::inherit(&mut self.git_wt(&[b"diff", b"--cached", b"--quiet"])) {
            let _ = Self::quiet(&mut self.git_wt(&[b"reset", b"-q", b"--hard", b"HEAD"]));
            return Ok(false);
        }
        if !Self::quiet(&mut self.git_wt(&[b"commit", b"-q", b"--no-verify", b"-C", commit])) {
            return Err(vec![cat(&[b"the commit of ", commit])]);
        }
        Ok(true)
    }

    fn replay(&mut self) -> Result<Replay, u8> {
        let mut add = self.git(
            &self.main.clone(),
            &[
                b"worktree",
                b"add",
                b"-q",
                b"--detach",
                &path_bytes(&self.work),
                &self.upref,
            ],
        );
        let made = Self::quiet(&mut add);
        self.sig()?;
        if !made {
            return Err(self.refuse(
                &cat(&[
                    b"cannot make a temporary worktree in ",
                    &path_bytes(&self.tmp()),
                    b".",
                ]),
                &[],
            ));
        }
        self.read_upstream();
        self.sig()?;
        let closed: Vec<Vec<u8>> = self.up.closed.keys().cloned().collect();
        let (commits, _) = Self::out(&mut self.git(
            &self.main.clone(),
            &[
                b"rev-list",
                b"--reverse",
                b"--no-merges",
                b"--cherry-pick",
                b"--right-only",
                &cat(&[&self.upref, b"...refs/heads/", &self.mb]),
            ],
        ))
        .unwrap_or_default();
        let mut map: Vec<Vec<u8>> = Vec::new();
        let mut dropped: BTreeMap<Vec<u8>, u64> = BTreeMap::new();
        let mut kept = 0u64;
        for commit in trimmed(&commits).split(|b| *b == b'\n') {
            if commit.is_empty() {
                continue;
            }
            self.sig()?;
            let picked = self.pick(commit, PickFilter::Closed(&closed));
            self.sig()?;
            match picked {
                Err(conflicts) => {
                    let mut joined = Vec::new();
                    for (index, item) in conflicts.iter().enumerate() {
                        if index > 0 {
                            joined.extend_from_slice(b", ");
                        }
                        joined.extend_from_slice(item);
                    }
                    let message = cat(&[
                        b"the rebase of ",
                        &self.mb,
                        b" on ",
                        &self.upname,
                        b" stopped at a conflict in: ",
                        &joined,
                        b". Main is unchanged.",
                    ]);
                    let next = cat(&[
                        b"rebase by hand (git rebase ",
                        &self.upname,
                        b"), fix the conflict, then run ",
                        &self.loop_cmd(),
                        b" sync again",
                    ]);
                    return Err(self.stop(&message, &next));
                }
                Ok(true) => {
                    let (new, ok) =
                        Self::out(&mut self.git_wt(&[b"rev-parse", b"HEAD"])).ok_or(2u8)?;
                    self.sig()?;
                    if !ok {
                        return Err(2);
                    }
                    let new = trimmed(&new).to_vec();
                    if new != commit {
                        map.push(cat(&[commit, b" ", &new, b"\n"]));
                    }
                    kept += 1;
                }
                Ok(false) => {
                    if !closed.is_empty() {
                        for key in self.dropped_keys(commit) {
                            *dropped.entry(key).or_default() += 1;
                        }
                    }
                }
            }
            self.sig()?;
        }
        let head = Self::out(&mut self.git_wt(&[b"rev-parse", b"HEAD"]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
        Ok(Replay {
            head,
            kept,
            map,
            dropped,
        })
    }

    fn dropped_keys(&self, commit: &[u8]) -> Vec<Vec<u8>> {
        let verify = cat(&[commit, b"^"]);
        let (parent, ok) =
            Self::out(&mut self.git_wt(&[b"rev-parse", b"-q", b"--verify", &verify]))
                .unwrap_or_default();
        let parent = trimmed(&parent).to_vec();
        if !ok || parent.is_empty() {
            return Vec::new();
        }
        let closed: Vec<Vec<u8>> = self.up.closed.keys().cloned().collect();
        let mut keys: Vec<Vec<u8>> = self
            .diff_tree(&parent, commit)
            .into_iter()
            .filter_map(|path| {
                self.closed_path(&path, &closed).and_then(|_| {
                    let docs = cat(&[self.reg_rel.as_bytes(), b"/docs/"]);
                    if let Some(rest) = path.strip_prefix(docs.as_slice()) {
                        let key = rest
                            .split(|b| *b == b'/')
                            .next()
                            .unwrap_or_default()
                            .to_vec();
                        (!key.is_empty()).then_some(key)
                    } else {
                        issue_key(&self.reg_rel, &path)
                    }
                })
            })
            .collect();
        keys.sort();
        keys.dedup();
        keys
    }

    fn dropped_lines(&self, dropped: &BTreeMap<Vec<u8>, u64>) -> Vec<Vec<u8>> {
        let mut lines = Vec::new();
        for (key, count) in dropped {
            let open = cat(&[self.reg_rel.as_bytes(), b"/open/", key, b".md"]);
            let closed = cat(&[self.reg_rel.as_bytes(), b"/closed/", key, b".md"]);
            let file = [open, closed]
                .into_iter()
                .find(|rel| self.main.join(os_from_bytes(rel)).is_file());
            let Some(file) = file else {
                continue;
            };
            let data = fs::read(self.main.join(os_from_bytes(&file))).unwrap_or_default();
            let local = number_of(&data);
            let upstream = self.up.closed.get(key).and_then(Option::as_deref);
            let (Some(local), Some(upstream)) = (local, upstream) else {
                continue;
            };
            lines.push(cat(&[
                b"Dropped: ",
                &plural(*count, "commit"),
                b" of ",
                self.prefix.as_bytes(),
                local,
                b" (",
                key,
                b"): closed upstream as ",
                self.prefix.as_bytes(),
                upstream,
            ]));
        }
        lines
    }

    fn save_map(&self, map: &[Vec<u8>]) -> Result<(), u8> {
        if map.is_empty() {
            return Ok(());
        }
        let tmp = self.work.parent().unwrap_or(&self.work).to_path_buf();
        let target = self.common.join("blt-loop-fork-replay");
        let mut content = Vec::new();
        if target.exists() {
            match fs::read(&target) {
                Ok(prior) => content.extend_from_slice(&prior),
                Err(_) => return Err(self.map_stop()),
            }
        }
        for line in map {
            content.extend_from_slice(line);
        }
        let fresh = tmp.join("replay-map.new");
        if fs::write(&fresh, &content).is_err() || fs::rename(&fresh, &target).is_err() {
            return Err(self.map_stop());
        }
        Ok(())
    }

    fn map_stop(&self) -> u8 {
        let target = self.common.join("blt-loop-fork-replay");
        let message = cat(&[b"cannot save the replayed commits of ", &self.mb, b"."]);
        let next = cat(&[
            b"fix access to ",
            &path_bytes(&target),
            b", then run ",
            &self.again(),
            b" again",
        ]);
        self.stop(&message, &next)
    }

    fn fetch(&self) -> Result<(), u8> {
        let (out, ok) = Self::merged(self.git(
            &self.main.clone(),
            &[
                b"fetch",
                b"-q",
                b"upstream",
                &cat(&[
                    b"+refs/heads/",
                    &self.mb,
                    b":refs/remotes/upstream/",
                    &self.mb,
                ]),
            ],
        ))
        .unwrap_or_default();
        self.sig()?;
        if !ok {
            let next = cat(&[
                b"Next: fix the cause (access to upstream), then run ",
                &self.again(),
                b" again",
            ]);
            return Err(self.refuse(
                b"git fetch upstream failed:",
                &[trimmed(&out).to_vec(), next],
            ));
        }
        Ok(())
    }

    fn sync_run(&mut self, lock: &ForkLock, standalone: bool) -> Result<(), u8> {
        if standalone {
            self.begin_step(1);
        }
        self.fetch()?;
        let (count, _) = Self::out(&mut self.git(
            &self.main.clone(),
            &[
                b"rev-list",
                b"--count",
                &cat(&[b"refs/heads/", &self.mb, b"..", &self.upref]),
            ],
        ))
        .unwrap_or_default();
        let new = trimmed(&count).to_vec();
        let short = Self::out(&mut self.git(
            &self.main.clone(),
            &[b"rev-parse", b"--short=7", &self.upref],
        ))
        .map(|(data, _)| trimmed(&data).to_vec())
        .unwrap_or_default();
        if new == b"0" {
            say(&cat(&[
                b"Upstream: ",
                &self.upname,
                b" at ",
                &short,
                b" (no new commits)",
            ]));
            lock.clear();
            self.sig()?;
            self.read_upstream();
            self.sig()?;
            if standalone {
                self.begin_step(2);
            }
            say(&cat(&[b"Main: up to date with ", &self.upname]));
        } else {
            let commits = if new == b"1" {
                b"1 new commit".to_vec()
            } else {
                cat(&[&new, b" new commits"])
            };
            say(&cat(&[
                b"Upstream: ",
                &self.upname,
                b" at ",
                &short,
                b" (",
                &commits,
                b")",
            ]));
            lock.clear();
            self.sig()?;
            if standalone {
                self.begin_step(2);
            }
            let replayed = self.replay()?;
            self.sig()?;
            self.save_map(&replayed.map)?;
            let dropped_lines = self.dropped_lines(&replayed.dropped);
            let mut reset = self.git(
                &self.main.clone(),
                &[b"reset", b"-q", b"--hard", &replayed.head],
            );
            let reset = Self::quiet(&mut reset);
            self.sig()?;
            if !reset {
                return Err(self.run_again(
                    &cat(&[b"git reset to the replayed ", &self.mb, b" failed."]),
                    b"fix the cause",
                ));
            }
            if replayed.kept == 0 {
                say(&cat(&[
                    b"Main: rebased on ",
                    &self.upname,
                    b" (no local commits on top)",
                ]));
            } else {
                say(&cat(&[
                    b"Main: rebased on ",
                    &self.upname,
                    b" (",
                    &plural(replayed.kept, "local commit"),
                    b" on top)",
                ]));
            }
            for line in dropped_lines {
                say(&line);
            }
        }
        if standalone {
            self.begin_step(3);
        }
        self.renumber()
    }

    fn go(&mut self) -> Result<(), u8> {
        self.start_steps(vec![
            crate::text::steps::Step::new(
                "prepare",
                "check the checkout, remote and sessions",
                None,
            ),
            crate::text::steps::Step::new("fetch upstream", "", None),
            crate::text::steps::Step::new("update main from upstream", "", None),
            crate::text::steps::Step::new("update local issue numbers", "", None),
        ]);
        let lock = ForkLock::acquire(self)?;
        self.acquire_hold()?;
        let _ = self.checks()?;
        self.sync_run(&lock, true)?;
        drop(lock);
        self.sig()
    }
}

fn show_toplevel(here: &Path) -> Option<PathBuf> {
    let out = issue::git_stdout(
        here,
        &[OsStr::new("rev-parse"), OsStr::new("--show-toplevel")],
    )?;
    let top = issue::strip_git_terminator(&out);
    if top.is_empty() {
        return None;
    }
    crate::paths::canonical(os_from_bytes(top)).ok()
}

fn common_of(main: &Path) -> PathBuf {
    let out = issue::git_stdout(
        main,
        &[OsStr::new("rev-parse"), OsStr::new("--git-common-dir")],
    )
    .unwrap_or_default();
    let rel = issue::strip_git_terminator(&out);
    let raw = PathBuf::from(os_from_bytes(rel));
    let joined = if raw.is_absolute() {
        raw
    } else {
        main.join(raw)
    };
    crate::paths::canonical(&joined).unwrap_or(joined)
}

fn prefix_of(registry: Option<&[u8]>, root: &Path) -> String {
    let dir = match registry {
        Some(dir) => PathBuf::from(os_from_bytes(dir)),
        None => root.join(".blt"),
    };
    let Ok(data) = fs::read(dir.join("config.json")) else {
        return "B".to_string();
    };
    let info: serde_json::Value = serde_json::from_slice(&data).unwrap_or_default();
    match info.get("prefix").and_then(|v| v.as_str()) {
        Some(prefix) if !prefix.is_empty() => prefix.to_string(),
        _ => "B".to_string(),
    }
}

fn open(
    here: &Path,
    self_path: &Path,
    root: PathBuf,
    registry: Option<Vec<u8>>,
) -> Result<Sync, u8> {
    let loop_name = issue::loop_name(self_path);
    let code = show_toplevel(here);
    let Some((main, pre)) = status::issue_top_and_prefix(&root) else {
        let message = cat(&[
            b"the registry ",
            &path_bytes(&root),
            b" is not in a git repository.",
        ]);
        return Err(refuse_lines(&message, &[]));
    };
    let reg_rel = format!("{pre}.blt");
    let prefix = prefix_of(registry.as_deref(), &root);
    let common = common_of(&main);
    let work = common.join("blt-loop-fork").join("work");
    Ok(Sync {
        root,
        main,
        reg_rel,
        registry,
        loop_name,
        prefix,
        common,
        code,
        mb: Vec::new(),
        upname: Vec::new(),
        upref: Vec::new(),
        work,
        up: Upstream::default(),
        signals: None,
        hold: None,
        contribution: None,
        steps: Vec::new(),
        current_step: Cell::new(usize::MAX),
    })
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Ok(cwd) = env::current_dir() else {
        return Ok(2);
    };
    let Ok(here) = crate::paths::canonical(&cwd) else {
        return Ok(2);
    };
    if let Err(code) = issue::need(&here) {
        return Ok(code);
    }
    if !args.is_empty() {
        return crate::refuse(b"usage: blt-loop sync", None);
    }
    let (root, registry) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let mut sync = match open(&here, self_path, root, registry) {
        Ok(sync) => sync,
        Err(code) => return Ok(code),
    };
    match sync.go() {
        Ok(()) => {
            say(b"");
            say(b"Next: none");
            Ok(0)
        }
        Err(code) => Ok(code),
    }
}

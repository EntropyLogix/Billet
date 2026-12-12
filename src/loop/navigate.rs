mod batch;

use crate::config::{self, LoopFile, ProjectConfig};
use crate::issue;
use crate::json::J;
use crate::{os_from_bytes, path_bytes, quote};
use batch::{AtPath, Batch, Failed, Scope};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

const MARK: &[u8] = b"<!-- blt-loop navigator v1 -->";
const USAGE: &[u8] = b"usage: blt-loop navigate, or blt-loop navigate make | place DIR | chapter NAME TEXT | use CHAPTER | topic [CHAPTER.]NAME | decide [CHAPTER.]TOPIC TEXT | open [CHAPTER.]TOPIC TEXT | done [CHAPTER.]THREAD | show [CHAPTER.]TOPIC | move FROM.TOPIC TO";
const GENERAL: &[u8] = b"general";
const ROLE: &str = include_str!("../../loop/roles/navigator.md");

type R<T> = Result<T, u8>;

fn deny(lines: &[&[u8]]) -> u8 {
    let mut err = b"blt-loop: ".to_vec();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            err.push(b'\n');
        }
        err.extend_from_slice(line);
    }
    err.push(b'\n');
    let _ = io::stderr().write_all(&err);
    2
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

fn deny_lines(lines: &[Vec<u8>]) -> u8 {
    deny(&lines.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

fn fsp(path: &[u8]) -> PathBuf {
    PathBuf::from(os_from_bytes(path))
}

fn join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    cat(&[dir, b"/", name])
}

fn exists(path: &[u8]) -> bool {
    fs::symlink_metadata(fsp(path)).is_ok()
}

fn is_link(path: &[u8]) -> bool {
    fs::symlink_metadata(fsp(path)).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn is_dir(path: &[u8]) -> bool {
    fs::metadata(fsp(path)).is_ok_and(|meta| meta.is_dir())
}

fn is_file(path: &[u8]) -> bool {
    fs::metadata(fsp(path)).is_ok_and(|meta| meta.is_file())
}

fn plain_file(path: &[u8]) -> bool {
    is_file(path) && !is_link(path)
}

fn plain_dir(path: &[u8]) -> bool {
    is_dir(path) && !is_link(path)
}

fn read(path: &[u8]) -> Option<Vec<u8>> {
    fs::read(fsp(path)).ok()
}

fn records(bytes: &[u8]) -> Vec<&[u8]> {
    crate::text::lines(bytes).collect()
}

fn has_cntrl(bytes: &[u8]) -> bool {
    bytes.iter().any(|b| *b < 0x20 || *b == 0x7f)
}

fn name_ok(name: &[u8]) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && (name[0].is_ascii_lowercase() || name[0].is_ascii_digit())
        && name
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn split_dot(text: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = text.iter().position(|b| *b == b'.')?;
    Some((&text[..at], &text[at + 1..]))
}

fn strip_newlines(mut bytes: Vec<u8>) -> Vec<u8> {
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    bytes
}

fn lines_out(lines: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in lines {
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

fn substituted(lines: &[Vec<u8>]) -> Vec<u8> {
    let mut out = strip_newlines(lines_out(lines));
    out.push(b'\n');
    out
}

fn dirname(path: &[u8]) -> Vec<u8> {
    let trimmed = {
        let mut end = path.len();
        while end > 1 && path[end - 1] == b'/' {
            end -= 1;
        }
        &path[..end]
    };
    if trimmed == b"/" {
        return b"/".to_vec();
    }
    let Some(at) = trimmed.iter().rposition(|b| *b == b'/') else {
        return b".".to_vec();
    };
    let mut end = at;
    while end > 0 && trimmed[end - 1] == b'/' {
        end -= 1;
    }
    if end == 0 {
        return b"/".to_vec();
    }
    let out = trimmed[..end].to_vec();
    if cfg!(windows) && out.len() == 2 && out[1] == b':' {
        return cat(&[&out, b"/"]);
    }
    out
}

fn basename(path: &[u8]) -> Vec<u8> {
    let mut end = path.len();
    while end > 1 && path[end - 1] == b'/' {
        end -= 1;
    }
    let trimmed = &path[..end];
    if trimmed == b"/" {
        return b"/".to_vec();
    }
    match trimmed.iter().rposition(|b| *b == b'/') {
        Some(at) => trimmed[at + 1..].to_vec(),
        None => trimmed.to_vec(),
    }
}

fn can_enter(path: &Path) -> bool {
    #[cfg(unix)]
    {
        crate::unix::can_execute(path)
    }
    #[cfg(not(unix))]
    {
        fs::read_dir(path).is_ok()
    }
}

fn real(path: &[u8]) -> Option<Vec<u8>> {
    if is_dir(path) {
        let fs_path = fsp(path);
        if !can_enter(&fs_path) {
            return None;
        }
        return crate::paths::canonical(&fs_path)
            .ok()
            .map(|p| path_bytes(&p).into_owned());
    }
    let parent = real(&dirname(path))?;
    let base = basename(path);
    Some(match base.as_slice() {
        b"." => parent,
        b".." => dirname(&parent),
        _ => {
            let head = parent.strip_suffix(b"/").unwrap_or(&parent);
            join(head, &base)
        }
    })
}

fn slashes(path: &[u8]) -> Vec<u8> {
    if cfg!(windows) {
        path.iter()
            .map(|b| if *b == b'\\' { b'/' } else { *b })
            .collect()
    } else {
        path.to_vec()
    }
}

fn absolute_entry(entry: &[u8]) -> bool {
    entry.starts_with(b"/")
        || (cfg!(windows)
            && entry.len() >= 3
            && entry[0].is_ascii_alphabetic()
            && entry[1] == b':'
            && (entry[2] == b'/' || entry[2] == b'\\'))
}

fn home() -> Option<Vec<u8>> {
    env::var_os("HOME").map(|home| {
        if cfg!(windows) {
            path_bytes(Path::new(&home)).into_owned()
        } else {
            home.as_encoded_bytes().to_vec()
        }
    })
}

fn glob_md(dir: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(fsp(dir))? {
        let name = entry?.file_name().as_encoded_bytes().to_vec();
        if !name.starts_with(b".") && name.ends_with(b".md") {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

fn glob_all(dir: &[u8]) -> Vec<Vec<u8>> {
    let mut names: Vec<Vec<u8>> = fs::read_dir(fsp(dir))
        .map(|list| {
            list.flatten()
                .map(|item| item.file_name().as_encoded_bytes().to_vec())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let mut out: Vec<Vec<u8>> = names
        .iter()
        .filter(|n| !n.starts_with(b"."))
        .cloned()
        .collect();
    out.extend(
        names
            .iter()
            .filter(|n| n.len() >= 2 && n[0] == b'.' && n[1] != b'.')
            .cloned(),
    );
    out.extend(
        names
            .iter()
            .filter(|n| n.len() >= 3 && n.starts_with(b".."))
            .cloned(),
    );
    out
}

fn about_line(bytes: &[u8]) -> Option<Vec<u8>> {
    let lines = records(bytes);
    (lines.len() == 2 && lines[0] == MARK && !lines[1].is_empty() && !has_cntrl(lines[1]))
        .then(|| lines[1].to_vec())
}

fn row_name(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"- ")?;
    let colon = rest.iter().position(|b| *b == b':')?;
    let name = &rest[..colon];
    if name.is_empty()
        || !(name[0].is_ascii_lowercase() || name[0].is_ascii_digit())
        || !name
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
    {
        return None;
    }
    let rest = rest[colon..].strip_prefix(b": decisions ")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let rest = rest[digits..].strip_prefix(b", open threads ")?;
    (!rest.is_empty() && rest.iter().all(u8::is_ascii_digit)).then_some(name)
}

fn total_line(line: &[u8]) -> bool {
    line.strip_prefix(b"Open threads: ")
        .and_then(|rest| rest.strip_suffix(b" (open.md)"))
        .is_some_and(|n| !n.is_empty() && n.iter().all(u8::is_ascii_digit))
}

fn index_topics(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let lines = records(bytes);
    let head: [&[u8]; 6] = [
        MARK,
        b"# Notes index",
        b"",
        b"Made by blt-loop navigator. Do not edit.",
        b"",
        b"Topics:",
    ];
    if lines.len() < 6 || lines[..6] != head {
        return None;
    }
    let (mut rows, mut none, mut gap, mut total) = (false, false, false, false);
    let mut names: Vec<Vec<u8>> = Vec::new();
    for line in &lines[6..] {
        if !rows && *line == b"- none" {
            rows = true;
            none = true;
        } else if !none && !gap && row_name(line).is_some() {
            let name = row_name(line)?.to_vec();
            if names.contains(&name) {
                return None;
            }
            names.push(name);
            rows = true;
        } else if rows && !gap && line.is_empty() {
            gap = true;
        } else if gap && !total && total_line(line) {
            total = true;
        } else {
            return None;
        }
    }
    total.then_some(names)
}

fn day_ok(bytes: &[u8]) -> bool {
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

fn thread_line(line: &[u8]) -> bool {
    let Some(rest) = line
        .strip_prefix(b"- [ ] T")
        .or_else(|| line.strip_prefix(b"- [x] T"))
    else {
        return false;
    };
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || rest.get(digits) != Some(&b' ') {
        return false;
    }
    let rest = &rest[digits + 1..];
    if rest.len() < 11 || !day_ok(&rest[..10]) || rest[10] != b' ' {
        return false;
    }
    let rest = &rest[11..];
    let name = rest
        .iter()
        .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'-')
        .count();
    if name == 0 || !(rest[0].is_ascii_lowercase() || rest[0].is_ascii_digit()) {
        return false;
    }
    rest[name..].len() >= 3 && rest[name..].starts_with(b": ")
}

fn open_format(bytes: &[u8]) -> bool {
    let lines = records(bytes);
    lines.len() >= 3
        && lines[0] == MARK
        && lines[1] == b"# Open threads"
        && lines[2].is_empty()
        && lines[3..]
            .iter()
            .all(|line| line.is_empty() || thread_line(line))
}

fn topic_header(bytes: &[u8], name: &[u8]) -> bool {
    let mut head = Vec::new();
    for (i, line) in bytes.split_inclusive(|b| *b == b'\n').enumerate() {
        if i == 4 {
            break;
        }
        head.extend_from_slice(line);
    }
    strip_newlines(head) == cat(&[MARK, b"\n# ", name, b"\n\n## Decisions"])
}

fn open_of(line: &[u8], topic: Option<&[u8]>) -> bool {
    let Some(rest) = line.strip_prefix(b"- [ ] T") else {
        return false;
    };
    let Some(topic) = topic else {
        return true;
    };
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let Some(rest) = rest[digits..].strip_prefix(b" ") else {
        return false;
    };
    let day = rest
        .iter()
        .take_while(|b| b.is_ascii_digit() || **b == b'-')
        .count();
    let Some(rest) = rest[day..].strip_prefix(b" ") else {
        return false;
    };
    rest.starts_with(&cat(&[topic, b": "]))
}

fn decisions(bytes: &[u8]) -> usize {
    let mut part = false;
    let mut count = 0;
    for line in records(bytes) {
        if line == b"## Decisions" && !part {
            part = true;
            continue;
        }
        if part && (line.starts_with(b"# ") || line.starts_with(b"## ")) {
            break;
        }
        if part
            && line.len() >= 14
            && line.starts_with(b"- ")
            && day_ok(&line[2..12])
            && &line[12..14] == b": "
        {
            count += 1;
        }
    }
    count
}

fn index_text(topics: &[(Vec<u8>, Vec<u8>)], open: &[u8]) -> Vec<u8> {
    let mut out = cat(&[
        MARK,
        b"\n# Notes index\n\nMade by blt-loop navigator. Do not edit.\n\nTopics:\n",
    ]);
    let lines = records(open);
    if topics.is_empty() {
        out.extend_from_slice(b"- none\n");
    }
    for (name, text) in topics {
        let threads = lines.iter().filter(|l| open_of(l, Some(name))).count();
        out.extend_from_slice(
            format!(
                "- {}: decisions {}, open threads {threads}\n",
                String::from_utf8_lossy(name),
                decisions(text)
            )
            .as_bytes(),
        );
    }
    let total = lines.iter().filter(|l| open_of(l, None)).count();
    out.extend_from_slice(format!("\nOpen threads: {total} (open.md)\n").as_bytes());
    out
}

fn today() -> Vec<u8> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}").into_bytes()
}

struct Chapter {
    dir: Vec<u8>,
    open: Vec<u8>,
    index: Vec<u8>,
    topics: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Chapter {
    fn topic(&self, name: &[u8]) -> Option<&Vec<u8>> {
        self.topics.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }
}

#[derive(PartialEq, Eq)]
enum State {
    Missing,
    Empty,
    Ready,
}

fn temp_name(target: &[u8], n: u32) -> Vec<u8> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let mut seed = u64::from(nanos) ^ (u64::from(std::process::id()) << 20) ^ u64::from(n) << 40;
    let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut suffix = Vec::new();
    for _ in 0..6 {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        suffix.push(chars[((seed >> 33) % chars.len() as u64) as usize]);
    }
    cat(&[target, b".tmp.", &suffix])
}

struct Nav {
    root: Vec<u8>,
    root_path: PathBuf,
    scope: Option<Scope>,
    settings: Option<Scope>,
    blt_dir: Option<Vec<u8>>,
    self_path: PathBuf,
    loop_name: Vec<u8>,
    config: ProjectConfig,
    loop_file: LoopFile,
    dir: Vec<u8>,
    shown: Vec<u8>,
    from: Vec<u8>,
    state: State,
    has_chapters: bool,
    chapters: Vec<Vec<u8>>,
}

fn not_made(path: &[u8], nav: &Nav) -> u8 {
    deny(&[
        &cat(&[b"the file ", &nav.show(path), b" was not made by blt-loop."]),
        &cat(&[b"Next: ", &nav.loop_name, b" navigate place DIR"]),
    ])
}

impl Nav {
    fn show(&self, path: &[u8]) -> Vec<u8> {
        let Some(home) = home() else {
            return Vec::new();
        };
        let mut homes = vec![home];
        if cfg!(windows)
            && let Some(real) = env::var_os("HOME").and_then(|h| crate::paths::canonical(h).ok())
        {
            homes.push(path_bytes(&real).into_owned());
        }
        for home in homes {
            if path == home.as_slice() {
                return b"~".to_vec();
            }
            let prefix = cat(&[&home, b"/"]);
            if let Some(rest) = path.strip_prefix(prefix.as_slice()) {
                return cat(&[b"~/", rest]);
            }
        }
        path.to_vec()
    }

    fn path_of(&self, entry: &[u8]) -> Vec<u8> {
        let entry = &slashes(entry);
        if entry == b"~" {
            return home().unwrap_or_default();
        }
        if let Some(rest) = entry.strip_prefix(b"~/") {
            return home().map_or_else(Vec::new, |home| join(&home, rest));
        }
        if absolute_entry(entry) {
            return entry.to_vec();
        }
        join(&self.root, entry)
    }

    fn next(&self, rest: &[u8]) -> Vec<u8> {
        cat(&[b"Next: ", &self.loop_name, b" navigate ", rest])
    }

    fn foreign(&self, path: &[u8]) -> u8 {
        not_made(path, self)
    }

    fn text(&self, value: &[u8], label: &[u8]) -> R<()> {
        if value.is_empty() {
            return Err(deny(&[&cat(&[label, b" is empty."]), USAGE]));
        }
        if has_cntrl(value) {
            return Err(deny(&[&cat(&[
                label,
                b" has a line break or another control character; give one line.",
            ])]));
        }
        Ok(())
    }

    fn bad_name(&self, what: &[u8], name: &[u8]) -> u8 {
        deny(&[
            &cat(&[
                b"\"",
                name,
                b"\" is not a ",
                what,
                b" name: use lowercase letters, digits and -, at most 40.",
            ]),
            USAGE,
        ])
    }

    fn chapter_name(&self, name: &[u8]) -> R<()> {
        self.text(name, b"NAME")?;
        if !name_ok(name) {
            return Err(self.bad_name(b"chapter", name));
        }
        Ok(())
    }

    fn topic_name(&self, name: &[u8]) -> R<()> {
        self.text(name, b"NAME")?;
        if !name_ok(name) {
            return Err(self.bad_name(b"topic", name));
        }
        Ok(())
    }

    fn chapter_dir(&self, name: &[u8]) -> Vec<u8> {
        if name == GENERAL {
            self.dir.clone()
        } else {
            cat(&[&self.dir, b"/chapters/", name])
        }
    }

    fn chapter_exists(&self, name: &[u8]) -> bool {
        name == GENERAL || plain_dir(&cat(&[&self.dir, b"/chapters/", name]))
    }

    fn need_chapter(&self, name: &[u8]) -> R<()> {
        if self.chapter_exists(name) {
            return Ok(());
        }
        Err(deny(&[
            &cat(&[b"there is no chapter ", name, b" in ", &self.shown, b"."]),
            &self.next(&cat(&[b"chapter ", name, b" TEXT"])),
        ]))
    }

    fn chapter_about(&self, name: &[u8]) -> Vec<u8> {
        let file = join(&self.chapter_dir(name), b"about.md");
        if is_file(&file) {
            read(&file)
                .and_then(|bytes| records(&bytes).get(1).map(|line| line.to_vec()))
                .unwrap_or_default()
        } else {
            b"project-wide notes".to_vec()
        }
    }

    fn check_about(&self, cdir: &[u8], cname: &[u8]) -> R<()> {
        let about = join(cdir, b"about.md");
        if (cname != GENERAL || exists(&about))
            && !(plain_file(&about) && read(&about).and_then(|b| about_line(&b)).is_some())
        {
            return Err(self.foreign(&about));
        }
        Ok(())
    }

    fn check_chapter(&self, cdir: &[u8], cname: &[u8]) -> R<Chapter> {
        let (i, o, t) = (
            join(cdir, b"index.md"),
            join(cdir, b"open.md"),
            join(cdir, b"topics"),
        );
        self.check_about(cdir, cname)?;
        let mut saved = Vec::new();
        let mut index = Vec::new();
        if exists(&i) {
            let parsed = plain_file(&i)
                .then(|| read(&i))
                .flatten()
                .and_then(|bytes| index_topics(&bytes).map(|list| (bytes, list)));
            match parsed {
                Some((bytes, list)) => {
                    index = bytes;
                    saved = list;
                }
                None => return Err(self.foreign(&i)),
            }
        }
        let mut open = Vec::new();
        if exists(&o) {
            match plain_file(&o).then(|| read(&o)).flatten() {
                Some(bytes) if open_format(&bytes) => open = bytes,
                _ => return Err(self.foreign(&o)),
            }
        }
        if exists(&t) && !plain_dir(&t) {
            return Err(self.foreign(&t));
        }
        if !is_file(&i) {
            return Err(self.foreign(&i));
        }
        if !is_file(&o) {
            return Err(self.foreign(&o));
        }
        if !is_dir(&t) {
            return Err(self.foreign(&t));
        }
        let names = glob_md(&t).map_err(|_| self.notes_read_failed(&t))?;
        for name in &names {
            let item = join(&t, name);
            if !exists(&item) {
                continue;
            }
            let stem = &name[..name.len() - 3];
            if !(plain_file(&item) && saved.iter().any(|s| s == stem)) {
                return Err(self.foreign(&item));
            }
        }
        for name in &saved {
            let item = cat(&[&t, b"/", name, b".md"]);
            if !is_file(&item) {
                return Err(self.foreign(&item));
            }
        }
        let mut topics = Vec::new();
        for name in &names {
            let item = join(&t, name);
            if !is_file(&item) {
                continue;
            }
            let stem = name[..name.len() - 3].to_vec();
            match read(&item) {
                Some(bytes) if topic_header(&bytes, &stem) => topics.push((stem, bytes)),
                _ => return Err(self.foreign(&item)),
            }
        }
        Ok(Chapter {
            dir: cdir.to_vec(),
            open,
            index,
            topics,
        })
    }

    fn check_summary(&self, cdir: &[u8], cname: &[u8]) -> R<()> {
        self.check_about(cdir, cname)?;
        let (i, o, t) = (
            join(cdir, b"index.md"),
            join(cdir, b"open.md"),
            join(cdir, b"topics"),
        );
        if !(plain_file(&i) && read(&i).and_then(|b| index_topics(&b)).is_some()) {
            return Err(self.foreign(&i));
        }
        if !plain_file(&o) {
            return Err(self.foreign(&o));
        }
        if !plain_dir(&t) {
            return Err(self.foreign(&t));
        }
        Ok(())
    }

    fn layout(&mut self, full: bool) -> R<()> {
        self.state = State::Missing;
        self.has_chapters = false;
        self.chapters.clear();
        if !is_dir(&self.dir) {
            if exists(&self.dir) {
                return Err(deny(&[
                    &cat(&[b"cannot make ", &self.shown, b"."]),
                    &self.next(b"place DIR"),
                ]));
            }
            return Ok(());
        }
        self.state = State::Empty;
        let fixed: [&[u8]; 6] = [
            b"index.md",
            b"open.md",
            b"topics",
            b"about.md",
            b"current.md",
            b"chapters",
        ];
        let first = fixed
            .iter()
            .map(|name| name.to_vec())
            .chain(glob_all(&self.dir))
            .map(|name| join(&self.dir, &name))
            .find(|path| exists(path));
        let Some(entry) = first else {
            return Ok(());
        };
        self.state = State::Ready;
        let d = self.dir.clone();
        let (i, o, t) = (
            join(&d, b"index.md"),
            join(&d, b"open.md"),
            join(&d, b"topics"),
        );
        let ch = join(&d, b"chapters");
        if exists(&ch) {
            if !plain_dir(&ch) {
                return Err(self.foreign(&ch));
            }
            let mut list = Vec::new();
            for name in glob_all(&ch) {
                let item = join(&ch, &name);
                if !(plain_dir(&item) && name != GENERAL && !has_cntrl(&name) && name_ok(&name)) {
                    return Err(self.foreign(&item));
                }
                list.push(name);
            }
            if !list.is_empty() {
                list.sort();
                self.has_chapters = true;
                self.chapters = list;
            }
        }
        if exists(&i)
            && !(plain_file(&i)
                && (self.has_chapters || read(&i).and_then(|b| index_topics(&b)).is_some()))
        {
            return Err(self.foreign(&i));
        }
        if exists(&o)
            && !(plain_file(&o) && (self.has_chapters || read(&o).is_some_and(|b| open_format(&b))))
        {
            return Err(self.foreign(&o));
        }
        if exists(&t) && !plain_dir(&t) {
            return Err(self.foreign(&t));
        }
        for item in [join(&d, b"about.md"), join(&d, b"current.md")] {
            if exists(&item) && !plain_file(&item) {
                return Err(self.foreign(&item));
            }
        }
        if !(is_file(&i) && is_file(&o) && is_dir(&t)) {
            return Err(self.foreign(&entry));
        }
        if !self.has_chapters || full {
            self.check_chapter(&d, GENERAL)?;
        }
        if full {
            for name in self.chapters.clone() {
                self.check_chapter(&self.chapter_dir(&name), &name)?;
            }
        }
        Ok(())
    }

    fn need_dir(&mut self) -> R<()> {
        self.layout(false)?;
        match self.state {
            State::Missing => Err(deny(&[
                &cat(&[b"the notes directory ", &self.shown, b" does not exist."]),
                &cat(&[
                    b"Next: ",
                    &self.loop_name,
                    b" navigate make, or ",
                    &self.loop_name,
                    b" navigate place DIR",
                ]),
            ])),
            State::Empty => Err(deny(&[
                &cat(&[b"the notes directory ", &self.shown, b" is not set up."]),
                &self.next(b"make"),
            ])),
            State::Ready => Ok(()),
        }
    }

    fn need_topic(&self, chap: &Chapter, ch: &[u8], topic: &[u8], qualified: bool) -> R<()> {
        if is_file(&cat(&[&chap.dir, b"/topics/", topic, b".md"])) {
            return Ok(());
        }
        if self.has_chapters || qualified {
            Err(deny(&[
                &cat(&[
                    b"there is no topic ",
                    topic,
                    b" in chapter ",
                    ch,
                    b" of ",
                    &self.shown,
                    b".",
                ]),
                &self.next(&cat(&[b"topic ", ch, b".", topic])),
            ]))
        } else {
            Err(deny(&[
                &cat(&[b"there is no topic ", topic, b" in ", &self.shown, b"."]),
                &self.next(&cat(&[b"topic ", topic])),
            ]))
        }
    }

    fn parse_topic(&self, cmd: &[u8], raw: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
        self.text(raw, b"NAME")?;
        if let Some((ch, topic)) = split_dot(raw) {
            if !name_ok(ch) {
                return Err(self.bad_name(b"chapter", ch));
            }
            if !name_ok(topic) {
                return Err(self.bad_name(b"topic", topic));
            }
            self.need_chapter(ch)?;
            return Ok((ch.to_vec(), topic.to_vec()));
        }
        if !name_ok(raw) {
            return Err(self.bad_name(b"topic", raw));
        }
        if self.has_chapters {
            let tail: &[u8] = if cmd == b"decide" || cmd == b"open" {
                b" TEXT"
            } else {
                b""
            };
            return Err(deny(&[
                &cat(&[
                    b"these notes have chapters; name the chapter for topic ",
                    raw,
                    b".",
                ]),
                &self.next(&cat(&[cmd, b" CHAPTER.", raw, tail])),
            ]));
        }
        Ok((GENERAL.to_vec(), raw.to_vec()))
    }

    fn threads(&self, chap: &Chapter, ch: &[u8], topic: Option<&[u8]>) {
        let found: Vec<&[u8]> = records(&chap.open)
            .into_iter()
            .filter(|line| open_of(line, topic))
            .collect();
        if found.is_empty() {
            self.emit(b"- none\n");
            return;
        }
        for line in found {
            if self.has_chapters {
                self.emit(&cat(&[b"- [ ] ", ch, b".", &line[6..], b"\n"]));
            } else {
                self.emit(&cat(&[line, b"\n"]));
            }
        }
    }

    fn emit(&self, bytes: &[u8]) {
        let _ = io::stdout().write_all(bytes);
    }

    fn git(&self) {
        let Ok(mut probe) = issue::command("git", &self.root_path) else {
            return;
        };
        let inside = probe
            .arg("-C")
            .arg(fsp(&self.dir))
            .args(["rev-parse", "--is-inside-work-tree"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !inside {
            return;
        }
        let Ok(mut cmd) = issue::command("git", &self.root_path) else {
            return;
        };
        let output = cmd
            .env("GIT_OPTIONAL_LOCKS", "0")
            .arg("-C")
            .arg(fsp(&self.dir))
            .args([
                "-c",
                "color.status=false",
                "-c",
                "status.relativePaths=true",
                "status",
                "--short",
                "--untracked-files=all",
                "--no-renames",
                "--",
                "about.md",
                "current.md",
                "index.md",
                "open.md",
                ":(glob)topics/*.md",
                ":(glob)chapters/*/about.md",
                ":(glob)chapters/*/index.md",
                ":(glob)chapters/*/open.md",
                ":(glob)chapters/*/topics/*.md",
                ":(exclude,glob)about.md/**",
                ":(exclude,glob)current.md/**",
                ":(exclude,glob)index.md/**",
                ":(exclude,glob)open.md/**",
                ":(exclude,glob)chapters/*/about.md/**",
                ":(exclude,glob)chapters/*/index.md/**",
                ":(exclude,glob)chapters/*/open.md/**",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let Ok(output) = output else {
            return;
        };
        let parts: Vec<&[u8]> = records(&output.stdout)
            .into_iter()
            .map(|line| line.get(3..).unwrap_or_default())
            .collect();
        if !parts.is_empty() {
            self.emit(&cat(&[b"Not committed: ", &parts.join(&b", "[..]), b"\n"]));
        }
    }

    fn notes_read_failed(&self, path: &[u8]) -> u8 {
        deny(&[&cat(&[
            b"cannot read ",
            &self.show(path),
            b"; the notes did not change.",
        ])])
    }

    fn write_failed(&self, failed: Failed) -> u8 {
        match failed {
            Failed::At(path) => deny(&[&cat(&[b"cannot write ", &self.show(&path)])]),
            Failed::Make(lines) => deny_lines(&lines),
            Failed::Journal(err) => deny(&[&cat(&[
                b"cannot write ",
                &path_bytes(&err.path),
                b": ",
                err.error.to_string().as_bytes(),
                b".",
            ])]),
            Failed::Undo(err) => recovery_failed(err),
        }
    }

    fn commit(&self, batch: &Batch) -> R<()> {
        batch
            .commit(self.scope.as_ref().expect("notes scope"), None)
            .map_err(|failed| self.write_failed(failed))
    }

    fn label(&self, ch: &[u8], topic: &[u8]) -> Vec<u8> {
        if self.has_chapters {
            cat(&[ch, b".", topic])
        } else {
            topic.to_vec()
        }
    }

    fn setup(&mut self, batch: &mut Batch) -> R<Vec<u8>> {
        self.layout(true)?;
        if self.state == State::Ready {
            return Ok(cat(&[b"Notes: ", &self.shown, b" exists"]));
        }
        let line = if self.state == State::Empty {
            cat(&[b"Notes: ", &self.shown, b" exists"])
        } else {
            cat(&[b"Notes: made ", &self.shown])
        };
        batch.mkdir_p(
            &join(&self.dir, b"topics"),
            vec![
                cat(&[b"cannot make ", &self.shown, b"."]),
                self.next(b"place DIR"),
            ],
        )?;
        let open = cat(&[MARK, b"\n# Open threads\n\n"]);
        batch.write(join(&self.dir, b"open.md"), open.clone());
        batch.write(join(&self.dir, b"index.md"), index_text(&[], &open));
        Ok(line)
    }

    fn make(&mut self) -> R<()> {
        let mut batch = Batch::new();
        let line = self.setup(&mut batch)?;
        self.commit(&batch)?;
        self.emit(&cat(&[&line, b"\n"]));
        self.git();
        Ok(())
    }

    fn place(&mut self, arg: &[u8]) -> R<()> {
        self.text(arg, b"DIR")?;
        let arg = &slashes(arg);
        if self.loop_file.present && !self.loop_file.problems.is_empty() {
            return Err(deny(&[
                &cat(&[b"the loop file ", &self.loop_file.path, b" is not valid:"]),
                &self.loop_file.problems,
                &cat(&[b"Next: the person runs ", &self.loop_name, b" config"]),
            ]));
        }
        let cannot = || {
            deny(&[
                b"cannot read the notes path.",
                &cat(&[b"Next: ", &self.loop_name, b" navigate place DIR"]),
            ])
        };
        let stored = if arg == b"~" || arg.starts_with(b"~/") || absolute_entry(arg) {
            arg.to_vec()
        } else {
            real(&join(&self.root, arg)).ok_or_else(cannot)?
        };
        let place = self.path_of(&stored);
        self.dir = real(&place).ok_or_else(cannot)?;
        self.shown = self.show(&self.dir);
        let bad_path = || deny(&[b"cannot read the loop file path."]);
        let Some(actual_path) = self.loop_file.fs_path(&self.root_path) else {
            self.layout(true)?;
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        };
        let loop_path = real(&path_bytes(&actual_path)).ok_or_else(bad_path)?;
        let dir = self.dir.strip_suffix(b"/").unwrap_or(&self.dir);
        if cat(&[dir, b"/"]).starts_with(&cat(&[&loop_path, b"/"])) {
            return Err(deny(&[
                b"the notes cannot be in the loop file.",
                &self.next(b"place DIR"),
            ]));
        }
        if self.settings.is_none() {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        }
        let notes = Scope::notes(&self.dir, self.settings.as_ref()).map_err(lock_failed)?;
        notes
            .recover_notes(self.settings.as_ref())
            .map_err(recovery_failed)?;
        let mut batch = Batch::new();
        let line = self.setup(&mut batch)?;
        batch.mkdir_p(
            &dirname(&loop_path),
            vec![cat(&[b"cannot make ", &dirname(&self.loop_file.path)])],
        )?;
        let mut value = match &self.loop_file.value {
            Some(value) if self.loop_file.present => value.clone(),
            _ => J::Obj(Vec::new()),
        };
        value
            .entry("navigator")
            .entry(&String::from_utf8_lossy(&self.root))
            .set("dir", J::Str(String::from_utf8_lossy(&stored).into_owned()));
        let mut text = value.pretty().into_bytes();
        text.push(b'\n');
        batch.write(loop_path.clone(), text);
        batch
            .commit(&notes, self.settings.as_ref())
            .map_err(|failed| match failed {
                Failed::At(path) if path == loop_path => {
                    self.write_failed(Failed::At(self.loop_file.path.clone()))
                }
                _ => self.write_failed(failed),
            })?;
        self.scope = Some(notes);
        self.emit(&cat(&[
            b"Loop file: ",
            &self.show(&self.loop_file.path),
            b": the notes of ",
            &self.show(&self.root),
            b" are in ",
            &self.show(&place),
            b"\n",
            &line,
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    fn chapter(&mut self, name: &[u8], text: &[u8]) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        self.text(text, b"TEXT")?;
        let about = cat(&[MARK, b"\n", text, b"\n"]);
        if self.chapter_exists(name) {
            let cdir = self.chapter_dir(name);
            self.check_chapter(&cdir, name)?;
            let mut batch = Batch::new();
            batch.write(join(&cdir, b"about.md"), about);
            self.commit(&batch)?;
            self.emit(&cat(&[b"Chapter ", name, b" updated: ", text, b"\n"]));
        } else {
            self.check_summary(&self.dir.clone(), GENERAL)?;
            let cdir = cat(&[&self.dir, b"/chapters/", name]);
            let mut batch = Batch::new();
            batch.mkdir_p(
                &join(&cdir, b"topics"),
                vec![cat(&[b"cannot make ", &self.show(&cdir), b"."])],
            )?;
            let open = cat(&[MARK, b"\n# Open threads\n\n"]);
            batch.write(join(&cdir, b"about.md"), about);
            batch.write(join(&cdir, b"open.md"), open.clone());
            batch.write(join(&cdir, b"index.md"), index_text(&[], &open));
            self.commit(&batch)?;
            self.emit(&cat(&[b"Chapter ", name, b" added: ", text, b"\n"]));
        }
        self.git();
        Ok(())
    }

    fn use_chapter(&mut self, name: &[u8]) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        self.need_chapter(name)?;
        let cdir = self.chapter_dir(name);
        let chap = self.check_chapter(&cdir, name)?;
        let mut batch = Batch::new();
        batch.write(
            join(&self.dir, b"current.md"),
            cat(&[MARK, b"\n", name, b"\n"]),
        );
        self.commit(&batch)?;
        if self.has_chapters {
            self.emit(&cat(&[
                b"Chapter: ",
                name,
                b" (",
                &self.chapter_about(name),
                b")\n\n--- index (",
                name,
                b") ---\n\n",
                &chap.index,
                b"\n--- open threads (",
                name,
                b") ---\n\n",
            ]));
            self.threads(&chap, name, None);
        } else {
            self.emit(&cat(&[
                b"Chapter: general\n\n--- index ---\n\n",
                &chap.index,
                b"\n--- open threads ---\n\n",
            ]));
            self.threads(&chap, GENERAL, None);
        }
        self.git();
        Ok(())
    }

    fn topic(&mut self, raw: &[u8]) -> R<()> {
        self.text(raw, b"NAME")?;
        match split_dot(raw) {
            Some((ch, topic)) => {
                if !name_ok(ch) {
                    return Err(self.bad_name(b"chapter", ch));
                }
                self.topic_name(topic)?;
            }
            None => self.topic_name(raw)?,
        }
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(b"topic", raw)?;
        let cdir = self.chapter_dir(&ch);
        let chap = self.check_chapter(&cdir, &ch)?;
        let label = self.label(&ch, &topic);
        let file = cat(&[&cdir, b"/topics/", &topic, b".md"]);
        let mut batch = Batch::new();
        if is_file(&file) {
            batch.write(
                join(&cdir, b"index.md"),
                index_text(&chap.topics, &chap.open),
            );
            self.commit(&batch)?;
            self.emit(&cat(&[b"Topic ", &label, b" exists\n"]));
        } else {
            let body = cat(&[MARK, b"\n# ", &topic, b"\n\n## Decisions\n"]);
            let mut topics = chap.topics.clone();
            topics.push((topic.clone(), body.clone()));
            topics.sort_by_key(|a| cat(&[&a.0, b".md"]));
            batch.write(file, body);
            batch.write(join(&cdir, b"index.md"), index_text(&topics, &chap.open));
            self.commit(&batch)?;
            self.emit(&cat(&[b"Topic ", &label, b" added\n"]));
        }
        self.git();
        Ok(())
    }

    fn next_thread(&self, open: &[u8], file: &[u8]) -> R<u64> {
        let mut last: u64 = 0;
        for line in records(open) {
            let Some(rest) = line
                .strip_prefix(b"- [ ] T")
                .or_else(|| line.strip_prefix(b"- [x] T"))
            else {
                continue;
            };
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            if digits == 0 || rest.get(digits) != Some(&b' ') {
                continue;
            }
            let number = std::str::from_utf8(&rest[..digits])
                .ok()
                .and_then(|text| text.parse::<u64>().ok())
                .filter(|n| *n < i64::MAX as u64);
            match number {
                Some(n) => last = last.max(n),
                None => return Err(self.notes_read_failed(file)),
            }
        }
        Ok(last + 1)
    }

    fn decide(&mut self, raw: &[u8], text: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(b"decide", raw)?;
        let cdir = self.chapter_dir(&ch);
        let chap = self.check_chapter(&cdir, &ch)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        self.text(text, b"TEXT")?;
        let label = self.label(&ch, &topic);
        let file = cat(&[&cdir, b"/topics/", &topic, b".md"]);
        let old = chap.topic(&topic).cloned().unwrap_or_default();
        let entry = cat(&[b"- ", &today(), b": ", text]);
        let lines: Vec<Vec<u8>> = records(&old).iter().map(|l| l.to_vec()).collect();
        let mut out: Vec<Vec<u8>> = Vec::new();
        match lines.iter().position(|l| l == b"## Decisions") {
            None => {
                out.extend(lines.iter().cloned());
                if lines.last().is_some_and(|l| !l.is_empty()) {
                    out.push(Vec::new());
                }
                out.push(b"## Decisions".to_vec());
                out.push(Vec::new());
                out.push(entry);
            }
            Some(start) => {
                let stop = lines[start + 1..]
                    .iter()
                    .position(|l| l.starts_with(b"# ") || l.starts_with(b"## "))
                    .map_or(lines.len() - 1, |i| start + i);
                let mut last = stop;
                while last > start && lines[last].is_empty() {
                    last -= 1;
                }
                out.extend(lines[..=last].iter().cloned());
                if last == start {
                    out.push(Vec::new());
                }
                out.push(entry);
                out.extend(lines[last + 1..].iter().cloned());
            }
        }
        let body = substituted(&out);
        let topics: Vec<(Vec<u8>, Vec<u8>)> = chap
            .topics
            .iter()
            .map(|(n, t)| {
                (
                    n.clone(),
                    if *n == topic { body.clone() } else { t.clone() },
                )
            })
            .collect();
        let mut batch = Batch::new();
        batch.write(file, body);
        batch.write(join(&cdir, b"index.md"), index_text(&topics, &chap.open));
        self.commit(&batch)?;
        self.emit(&cat(&[b"Noted in ", &label, b": ", text, b"\n"]));
        self.git();
        Ok(())
    }

    fn open_thread(&mut self, raw: &[u8], text: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(b"open", raw)?;
        let cdir = self.chapter_dir(&ch);
        let chap = self.check_chapter(&cdir, &ch)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        self.text(text, b"TEXT")?;
        let label = self.label(&ch, &topic);
        let file = join(&cdir, b"open.md");
        let thread = format!("T{}", self.next_thread(&chap.open, &file)?).into_bytes();
        let mut lines: Vec<Vec<u8>> = records(&chap.open).iter().map(|l| l.to_vec()).collect();
        lines.push(cat(&[
            b"- [ ] ",
            &thread,
            b" ",
            &today(),
            b" ",
            &topic,
            b": ",
            text,
        ]));
        let open = substituted(&lines);
        let mut batch = Batch::new();
        batch.write(file, open.clone());
        batch.write(join(&cdir, b"index.md"), index_text(&chap.topics, &open));
        self.commit(&batch)?;
        if self.has_chapters {
            self.emit(&cat(&[
                b"Opened ", &ch, b".", &thread, b" in ", &label, b": ", text, b"\n",
            ]));
        } else {
            self.emit(&cat(&[
                b"Opened ", &thread, b" in ", &label, b": ", text, b"\n",
            ]));
        }
        self.git();
        Ok(())
    }

    fn not_thread(&self, raw: &[u8]) -> u8 {
        if self.has_chapters {
            deny(&[
                &cat(&[b"\"", raw, b"\" is not a thread: give CHAPTER.T3."]),
                USAGE,
            ])
        } else {
            deny(&[
                &cat(&[
                    b"\"",
                    raw,
                    b"\" is not a thread: give T and its number, for example T3.",
                ]),
                USAGE,
            ])
        }
    }

    fn done(&mut self, raw: &[u8]) -> R<()> {
        self.need_dir()?;
        if has_cntrl(raw) {
            return Err(self.not_thread(raw));
        }
        let is_thread =
            |t: &[u8]| t.len() >= 2 && t[0] == b'T' && t[1..].iter().all(u8::is_ascii_digit);
        let upper = |t: &[u8]| -> Vec<u8> {
            t.iter()
                .map(|b| if *b == b't' { b'T' } else { *b })
                .collect()
        };
        let (ch, thread) = match split_dot(raw) {
            Some((ch, rest)) => {
                if !name_ok(ch) {
                    return Err(self.bad_name(b"chapter", ch));
                }
                let thread = upper(rest);
                if !is_thread(&thread) {
                    return Err(self.not_thread(raw));
                }
                self.need_chapter(ch)?;
                (ch.to_vec(), thread)
            }
            None => {
                let thread = upper(raw);
                if !is_thread(&thread) {
                    return Err(self.not_thread(raw));
                }
                if self.has_chapters {
                    return Err(deny(&[
                        &cat(&[
                            b"these notes have chapters; give the full thread ID, not ",
                            &thread,
                            b".",
                        ]),
                        &self.next(&cat(&[b"done CHAPTER.", &thread])),
                    ]));
                }
                (GENERAL.to_vec(), thread)
            }
        };
        let cdir = self.chapter_dir(&ch);
        let chap = self.check_chapter(&cdir, &ch)?;
        let lines = records(&chap.open);
        let done_prefix = cat(&[b"- [x] ", &thread, b" "]);
        let moved = lines.iter().find_map(|line| {
            if !line.starts_with(&done_prefix) {
                return None;
            }
            moved_to(line)
        });
        if let Some(dest) = moved {
            return Err(deny(&[
                &cat(&[&ch, b".", &thread, b" was moved to ", &dest, b"."]),
                &self.next(&cat(&[b"done ", &dest])),
            ]));
        }
        let tid = if self.has_chapters {
            cat(&[&ch, b".", &thread])
        } else {
            thread.clone()
        };
        if lines.iter().any(|l| l.starts_with(&done_prefix)) {
            return Err(deny(&[&cat(&[&tid, b" is already done."])]));
        }
        let open_prefix = cat(&[b"- [ ] ", &thread, b" "]);
        if !lines.iter().any(|l| l.starts_with(&open_prefix)) {
            if self.has_chapters {
                return Err(deny(&[&cat(&[
                    b"there is no thread ",
                    &ch,
                    b".",
                    &thread,
                    b" in chapter ",
                    &ch,
                    b".",
                ])]));
            }
            return Err(deny(&[&cat(&[
                b"there is no thread ",
                &thread,
                b" in open.md.",
            ])]));
        }
        let day = today();
        let out: Vec<Vec<u8>> = lines
            .iter()
            .map(|line| {
                if line.starts_with(&open_prefix) {
                    cat(&[b"- [x]", &line[5..], b" (done ", &day, b")"])
                } else {
                    line.to_vec()
                }
            })
            .collect();
        let open = substituted(&out);
        let mut batch = Batch::new();
        batch.write(join(&cdir, b"open.md"), open.clone());
        batch.write(join(&cdir, b"index.md"), index_text(&chap.topics, &open));
        self.commit(&batch)?;
        self.emit(&cat(&[&tid, b" is done\n"]));
        self.git();
        Ok(())
    }

    fn show_topic(&mut self, raw: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(b"show", raw)?;
        let cdir = self.chapter_dir(&ch);
        let chap = self.check_chapter(&cdir, &ch)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        let label = self.label(&ch, &topic);
        if self.has_chapters {
            self.emit(&cat(&[b"Chapter: ", &ch, b"\n\n"]));
        }
        let body = read(&cat(&[&cdir, b"/topics/", &topic, b".md"])).ok_or(2u8)?;
        self.emit(&cat(&[&body, b"\nOpen threads of ", &label, b":\n"]));
        self.threads(&chap, &ch, Some(&topic));
        Ok(())
    }

    fn move_topic(&mut self, raw: &[u8], to: &[u8]) -> R<()> {
        self.need_dir()?;
        self.text(raw, b"NAME")?;
        let Some((from, topic)) = split_dot(raw) else {
            return Err(deny(&[
                b"name the source chapter and topic as FROM.TOPIC.",
                &self.next(b"move FROM.TOPIC TO"),
            ]));
        };
        let (from, topic) = (from.to_vec(), topic.to_vec());
        if !name_ok(&from) {
            return Err(self.bad_name(b"chapter", &from));
        }
        if !name_ok(&topic) {
            return Err(self.bad_name(b"topic", &topic));
        }
        self.chapter_name(to)?;
        self.need_chapter(&from)?;
        self.need_chapter(to)?;
        if from == to {
            return Err(deny(&[&cat(&[
                b"topic ",
                &topic,
                b" is already in chapter ",
                &from,
                b".",
            ])]));
        }
        let (from_dir, to_dir) = (self.chapter_dir(&from), self.chapter_dir(to));
        let source = self.check_chapter(&from_dir, &from)?;
        let target = self.check_chapter(&to_dir, to)?;
        self.need_topic(&source, &from, &topic, true)?;
        let dest = cat(&[&to_dir, b"/topics/", &topic, b".md"]);
        if exists(&dest) {
            return Err(deny(&[&cat(&[
                b"topic ",
                &topic,
                b" already exists in chapter ",
                to,
                b".",
            ])]));
        }
        let to_open_file = join(&to_dir, b"open.md");
        let mut next = self.next_thread(&target.open, &to_open_file)?;
        let day = today();
        let prefix = cat(&[&topic, b": "]);
        let mut from_lines: Vec<Vec<u8>> = Vec::new();
        let mut appended: Vec<Vec<u8>> = Vec::new();
        let mut log: Vec<u8> = Vec::new();
        for line in records(&source.open) {
            if let Some((old, date, after)) = open_parts(line)
                && after.starts_with(&prefix)
            {
                if next > i64::MAX as u64 {
                    return Err(self.notes_read_failed(&to_open_file));
                }
                let new = format!("T{next}").into_bytes();
                next += 1;
                from_lines.push(cat(&[
                    b"- [x] ",
                    &line[6..],
                    b" (moved to ",
                    to,
                    b".",
                    &new,
                    b" ",
                    &day,
                    b")",
                ]));
                appended.push(cat(&[b"- [ ] ", &new, b" ", date, b" ", after]));
                log.extend_from_slice(&cat(&[
                    b"Moved thread ",
                    &from,
                    b".",
                    old,
                    b" to ",
                    to,
                    b".",
                    &new,
                    b"\n",
                ]));
                continue;
            }
            from_lines.push(line.to_vec());
        }
        let from_open = lines_out(&from_lines);
        let to_open = if appended.is_empty() {
            target.open.clone()
        } else {
            let mut text = lines_out(
                &records(&target.open)
                    .iter()
                    .map(|l| l.to_vec())
                    .collect::<Vec<_>>(),
            );
            text.extend_from_slice(&lines_out(&appended));
            text
        };
        let body = source.topic(&topic).cloned().unwrap_or_default();
        let from_topics: Vec<(Vec<u8>, Vec<u8>)> = source
            .topics
            .iter()
            .filter(|(n, _)| *n != topic)
            .cloned()
            .collect();
        let mut to_topics = target.topics.clone();
        to_topics.push((topic.clone(), body));
        to_topics.sort_by_key(|a| cat(&[&a.0, b".md"]));
        let mut batch = Batch::new();
        batch
            .moves
            .push((cat(&[&from_dir, b"/topics/", &topic, b".md"]), dest));
        if !appended.is_empty() {
            batch.write(to_open_file, to_open.clone());
        }
        batch.write(join(&from_dir, b"open.md"), from_open.clone());
        batch.write(
            join(&from_dir, b"index.md"),
            index_text(&from_topics, &from_open),
        );
        batch.write(join(&to_dir, b"index.md"), index_text(&to_topics, &to_open));
        if let Err(failed) = batch.commit(self.scope.as_ref().expect("notes scope"), None) {
            return Err(match failed {
                Failed::At(_) => deny(&[&cat(&[
                    b"cannot move topic ",
                    &from,
                    b".",
                    &topic,
                    b"; the notes did not change.",
                ])]),
                failed => self.write_failed(failed),
            });
        }
        self.emit(&cat(&[
            b"Moved topic ",
            &from,
            b".",
            &topic,
            b" to ",
            to,
            b".",
            &topic,
            b"\n",
            &log,
        ]));
        self.git();
        Ok(())
    }

    fn start(&mut self) -> R<()> {
        self.layout(false)?;
        let mut cur = GENERAL.to_vec();
        let mut chap = None;
        if self.state == State::Ready {
            let current = join(&self.dir, b"current.md");
            if is_file(&current) {
                cur = read(&current)
                    .and_then(|bytes| about_line(&bytes))
                    .ok_or_else(|| self.foreign(&current))?;
            }
            if !(name_ok(&cur) && self.chapter_exists(&cur)) {
                return Err(deny(&[
                    &cat(&[
                        b"current chapter ",
                        &cur,
                        b" does not exist in ",
                        &self.shown,
                        b".",
                    ]),
                    &self.next(b"use general"),
                ]));
            }
            chap = Some(self.check_chapter(&self.chapter_dir(&cur), &cur)?);
            if self.has_chapters {
                if cur != GENERAL {
                    self.check_summary(&self.dir.clone(), GENERAL)?;
                }
                for name in self.chapters.clone() {
                    if name != cur {
                        self.check_summary(&self.chapter_dir(&name), &name)?;
                    }
                }
            }
        }
        let mut out = cat(&[b"Role:  navigator\nRoot:  ", &self.root, b"\n"]);
        if self.loop_file.present && !self.loop_file.problems.is_empty() {
            out.extend_from_slice(&cat(&[
                b"Loop file: ",
                &self.show(&self.loop_file.path),
                b" is not valid, so its navigator settings are not used:\n",
            ]));
            for line in self.loop_file.problems.split(|b| *b == b'\n') {
                out.extend_from_slice(&cat(&[b"  ", line, b"\n"]));
            }
        }
        let l = self.loop_name.clone();
        match self.state {
            State::Missing => out.extend_from_slice(&cat(&[
                b"Notes: ",
                &self.shown,
                b" (",
                &self.from,
                b") does not exist\n  make it there: ",
                &l,
                b" navigate make\n  or another place: ",
                &l,
                b" navigate place DIR\n",
            ])),
            State::Empty => out.extend_from_slice(&cat(&[
                b"Notes: ",
                &self.shown,
                b" (",
                &self.from,
                b") is not set up\n  set it up: ",
                &l,
                b" navigate make\n",
            ])),
            State::Ready => {
                out.extend_from_slice(&cat(&[b"Notes: ", &self.shown, b" (", &self.from, b")\n"]))
            }
        }
        self.emit(&out);
        if let Some(chap) = chap {
            if self.has_chapters {
                let mut list = cat(&[
                    b"Chapter: ",
                    &cur,
                    b" (",
                    &self.chapter_about(&cur),
                    b")\n\n--- chapters ---\n\n",
                ]);
                let names: Vec<Vec<u8>> = std::iter::once(GENERAL.to_vec())
                    .chain(self.chapters.iter().cloned())
                    .collect();
                for name in names {
                    let index = join(&self.chapter_dir(&name), b"index.md");
                    let count = read(&index)
                        .and_then(|bytes| {
                            records(&bytes)
                                .into_iter()
                                .find(|line| total_line(line))
                                .map(|line| line[14..line.len() - 10].to_vec())
                        })
                        .ok_or_else(|| {
                            self.emit(&list);
                            self.foreign(&index)
                        })?;
                    let mark: &[u8] = if name == cur { b" (current)" } else { b"" };
                    list.extend_from_slice(&cat(&[
                        b"- ",
                        &name,
                        mark,
                        b": ",
                        &self.chapter_about(&name),
                        b" (open threads: ",
                        &count,
                        b")\n",
                    ]));
                }
                list.extend_from_slice(&cat(&[
                    b"\n--- index (",
                    &cur,
                    b") ---\n\n",
                    &chap.index,
                    b"\n--- open threads (",
                    &cur,
                    b") ---\n\n",
                ]));
                self.emit(&list);
                self.threads(&chap, &cur, None);
            } else {
                self.emit(&cat(&[
                    b"\n--- index ---\n\n",
                    &chap.index,
                    b"\n--- open threads ---\n\n",
                ]));
                self.threads(&chap, GENERAL, None);
            }
        }
        self.emit(b"\n--- instructions ---\n\n");
        self.emit(&self.render(ROLE.as_bytes()));
        self.emit(b"\n");
        if is_dir(&self.dir) {
            self.git();
        }
        Ok(())
    }

    fn render(&self, text: &[u8]) -> Vec<u8> {
        let self_bytes = path_bytes(&self.self_path).into_owned();
        let blt_var: Option<Vec<u8>> = self
            .blt_dir
            .clone()
            .or_else(|| env::var_os("BLT_DIR").map(|value| value.as_encoded_bytes().to_vec()));
        let newline =
            self_bytes.contains(&b'\n') || blt_var.as_ref().is_some_and(|v| v.contains(&b'\n'));
        let loop_value = if newline {
            let call = match &blt_var {
                Some(value) => cat(&[
                    b"BLT_DIR=",
                    &quote(value, true),
                    b" exec ",
                    &quote(&self_bytes, true),
                ]),
                None => cat(&[b"exec env -u BLT_DIR ", &quote(&self_bytes, true)]),
            };
            let call = cat(&[b"blt_loop_line=$(printf \"\\n.\"); ", &call, b" \"$@\""]);
            cat(&[b"sh -c ", &quote(&call, true), b" sh"])
        } else {
            self.loop_name.clone()
        };
        let blt = match &self.blt_dir {
            Some(dir) => cat(&[
                b"cd ",
                &quote(&self.root, false),
                b" && BLT_DIR=",
                &quote(dir, false),
                b" blt",
            ]),
            None => cat(&[b"cd ", &quote(&self.root, false), b" && blt"]),
        };
        let mut out = Vec::new();
        for line in records(text) {
            let mut rest = line;
            while let Some(start) = find(rest, b"{{") {
                let Some(stop) = find(&rest[start + 2..], b"}}") else {
                    break;
                };
                let name = &rest[start + 2..start + 2 + stop];
                let value: Option<&[u8]> = match name {
                    b"LOOP" => Some(&loop_value),
                    b"BLT" => Some(&blt),
                    _ => None,
                };
                match value {
                    Some(value) => {
                        out.extend_from_slice(&rest[..start]);
                        out.extend_from_slice(value);
                        rest = &rest[start + stop + 4..];
                    }
                    None => {
                        out.extend_from_slice(&rest[..start + 1]);
                        rest = &rest[start + 1..];
                    }
                }
            }
            out.extend_from_slice(rest);
            out.push(b'\n');
        }
        out
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn moved_to(line: &[u8]) -> Option<Vec<u8>> {
    let rest = line.strip_suffix(b")")?;
    let at = find_last(rest, b" (moved to ")?;
    let tail = &rest[at + 11..];
    let space = tail.iter().position(|b| *b == b' ')?;
    let (dest, day) = (&tail[..space], &tail[space + 1..]);
    let (ch, thread) = split_dot(dest)?;
    let chapter_ok = !ch.is_empty()
        && (ch[0].is_ascii_lowercase() || ch[0].is_ascii_digit())
        && ch
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
    let thread_ok =
        thread.len() >= 2 && thread[0] == b'T' && thread[1..].iter().all(u8::is_ascii_digit);
    (chapter_ok && thread_ok && day_ok(day)).then(|| dest.to_vec())
}

fn find_last(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|w| w == needle)
}

fn open_parts(line: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let rest = line.strip_prefix(b"- [ ] ")?;
    let tail = rest.strip_prefix(b"T")?;
    let digits = tail.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || tail.get(digits) != Some(&b' ') {
        return None;
    }
    let old = &rest[..digits + 1];
    let after_id = &tail[digits + 1..];
    if after_id.len() < 11 || !day_ok(&after_id[..10]) || after_id[10] != b' ' {
        return None;
    }
    Some((old, &after_id[..10], &after_id[11..]))
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    Ok(match navigate(args, self_path) {
        Ok(()) => 0,
        Err(code) => code,
    })
}

fn recovery_failed(err: batch::Recovery) -> u8 {
    deny(&[&cat(&[
        b"cannot recover ",
        &path_bytes(&err.failure.path),
        b" (journal ",
        &path_bytes(&err.journal),
        b"): ",
        err.failure.error.to_string().as_bytes(),
        b".",
    ])])
}

fn lock_failed(err: AtPath) -> u8 {
    deny(&[&cat(&[
        b"cannot lock navigator notes at ",
        &path_bytes(&err.path),
        b": ",
        err.error.to_string().as_bytes(),
        b".",
    ])])
}

fn navigate(args: &[OsString], self_path: &Path) -> R<()> {
    let here = issue::working_dir_and_tools()?;
    let (root_path, blt_dir) = issue::locate(&here)?;
    let root = path_bytes(&root_path).into_owned();
    let loop_name = issue::loop_name(self_path);
    let config = config::read_project(&root_path, blt_dir.as_deref());
    if !config.problems.is_empty() {
        return Err(deny(&[
            &cat(&[&config.shown, b" is not valid:"]),
            &config.problems,
            &cat(&[b"Next: the person runs ", &loop_name, b" config"]),
        ]));
    }
    let bytes: Vec<&[u8]> = args.iter().map(|a| a.as_encoded_bytes()).collect();
    let placing = matches!(bytes.as_slice(), [b"place", _]);
    let path = config::loop_file_path()
        .and_then(|path| real(&path_bytes(&root_path.join(os_from_bytes(&path)))));
    let settings = match path {
        Some(path) => match Scope::loop_file(&path) {
            Ok(scope) => Some(scope),
            Err(err) => match Scope::pending_reference(&path) {
                Ok(None)
                    if !placing && err.error.kind() == std::io::ErrorKind::PermissionDenied =>
                {
                    None
                }
                _ => return Err(lock_failed(err)),
            },
        },
        None => None,
    };
    if let Some(scope) = &settings {
        scope.recover_loop().map_err(recovery_failed)?;
    }
    let loop_file = config::read_loop_file(&root_path, "");
    let mut nav = Nav {
        root,
        root_path,
        scope: None,
        settings,
        blt_dir,
        self_path: self_path.to_path_buf(),
        loop_name,
        config,
        loop_file,
        dir: Vec::new(),
        shown: Vec::new(),
        from: Vec::new(),
        state: State::Missing,
        has_chapters: false,
        chapters: Vec::new(),
    };
    let entry = nav
        .loop_file
        .value
        .as_ref()
        .and_then(|value| value.get("navigator"))
        .and_then(|value| value.get(&String::from_utf8_lossy(&nav.root)))
        .and_then(|value| value.get("dir"))
        .and_then(J::str)
        .map(|text| text.as_bytes().to_vec())
        .unwrap_or_default();
    let project = nav.config.navigator().into_bytes();
    let dir = if !entry.is_empty() {
        nav.from = cat(&[b"loop file ", &nav.show(&nav.loop_file.path)]);
        nav.path_of(&entry)
    } else if !project.is_empty() {
        nav.from = nav.config.shown.clone();
        join(&nav.root, &project)
    } else {
        nav.from = b"default".to_vec();
        join(&nav.root, b".navigator")
    };
    nav.dir = real(&dir).ok_or_else(|| {
        deny(&[
            b"cannot read the notes path.",
            &cat(&[b"Next: ", &nav.loop_name, b" navigate place DIR"]),
        ])
    })?;
    nav.shown = nav.show(&nav.dir);
    if !placing {
        nav.settings = None;
        let scope = Scope::notes(&nav.dir, None).map_err(lock_failed)?;
        scope.recover_notes(None).map_err(recovery_failed)?;
        nav.scope = Some(scope);
    }
    let usage = || Err(deny(&[USAGE]));
    let Some((&first, rest)) = bytes.split_first() else {
        return nav.start();
    };
    let joined = |items: &[&[u8]]| items.join(&b" "[..]);
    match first {
        b"" => usage(),
        b"make" if rest.is_empty() => nav.make(),
        b"place" if rest.len() == 1 => nav.place(rest[0]),
        b"chapter" if rest.len() >= 2 => nav.chapter(rest[0], &joined(&rest[1..])),
        b"use" if rest.len() == 1 => nav.use_chapter(rest[0]),
        b"topic" if rest.len() == 1 => nav.topic(rest[0]),
        b"decide" if rest.len() >= 2 => nav.decide(rest[0], &joined(&rest[1..])),
        b"open" if rest.len() >= 2 => nav.open_thread(rest[0], &joined(&rest[1..])),
        b"done" if rest.len() == 1 => nav.done(rest[0]),
        b"show" if rest.len() == 1 => nav.show_topic(rest[0]),
        b"move" if rest.len() == 2 => nav.move_topic(rest[0], rest[1]),
        b"make" | b"place" | b"chapter" | b"use" | b"topic" | b"decide" | b"open" | b"done"
        | b"show" | b"move" => usage(),
        _ => Err(deny(&[
            &cat(&[b"unknown navigator command: ", first]),
            USAGE,
        ])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirname_and_basename_follow_posix() {
        assert_eq!(dirname(b"/a/b"), b"/a");
        assert_eq!(dirname(b"/a/b/"), b"/a");
        assert_eq!(dirname(b"/a"), b"/");
        assert_eq!(dirname(b"/"), b"/");
        assert_eq!(dirname(b"a"), b".");
        assert_eq!(dirname(b"//a//b//"), b"//a");
        assert_eq!(basename(b"/a/b/"), b"b");
        assert_eq!(basename(b"/"), b"/");
        assert_eq!(basename(b"/a/."), b".");
    }

    #[test]
    fn index_rows_need_a_gap_and_a_total() {
        let good = index_text(&[(b"a".to_vec(), b"x".to_vec())], b"");
        assert_eq!(index_topics(&good), Some(vec![b"a".to_vec()]));
        let none = index_text(&[], b"");
        assert_eq!(index_topics(&none), Some(Vec::new()));
        let mut extra = none.clone();
        extra.extend_from_slice(b"x\n");
        assert_eq!(index_topics(&extra), None);
    }

    #[test]
    fn thread_lines_need_a_text() {
        assert!(thread_line(b"- [ ] T1 2026-01-01 api: x"));
        assert!(thread_line(b"- [x] T12 2026-01-01 a-1: done (moved)"));
        assert!(!thread_line(b"- [ ] T1 2026-01-01 api:"));
        assert!(!thread_line(b"- [ ] T 2026-01-01 api: x"));
        assert!(!thread_line(b"- [ ] T1 2026-1-01 api: x"));
        assert!(!thread_line(b"- [ ] T1 2026-01-01 -a: x"));
    }

    #[test]
    fn moved_lines_name_their_place() {
        assert_eq!(
            moved_to(b"- [x] T4 2026-01-01 api: z (moved to zed.T1 2026-01-02)"),
            Some(b"zed.T1".to_vec())
        );
        assert_eq!(
            moved_to(b"- [x] T4 2026-01-01 api: z (done 2026-01-02)"),
            None
        );
    }
}

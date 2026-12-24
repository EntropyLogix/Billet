mod batch;
mod brainstorm;
pub(crate) mod channel;
mod commit;
mod edits;
mod model;
mod save;
mod talk;
mod views;

use crate::config::{self, ChannelSetting, LoopFile, ProjectConfig, SharedNotes};
use crate::issue;
use crate::json::J;
use crate::{os_from_bytes, path_bytes, quote};
use batch::{AtPath, Batch, Failed, LoopPin, Scope};
use model::{Chapter, Meta};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

const MARK: &[u8] = b"<!-- blt-loop navigator v1 -->";
const USAGE: &[u8] = crate::help::NAVIGATE_USAGE.as_bytes();
const GENERAL: &[u8] = b"general";
type ChapterState = (Vec<u8>, Option<(Vec<u8>, Vec<u8>)>);
pub(crate) const ROLE: &str = include_str!("../../loop/roles/navigator.md");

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

fn remove_old_loop_temps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(suffix) = name.as_encoded_bytes().strip_prefix(b".loop.json.tmp.") else {
            continue;
        };
        if suffix.is_empty() || !suffix.iter().all(u8::is_ascii_digit) {
            continue;
        }
        let path = entry.path();
        if fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_file()) {
            let _ = fs::remove_file(path);
        }
    }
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

fn has_unicode_line_break(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes).contains(['\u{85}', '\u{2028}', '\u{2029}'])
}

fn hint_arg(value: &[u8], placeholder: &[u8]) -> Vec<u8> {
    if value.is_empty() || has_cntrl(value) || has_unicode_line_break(value) {
        cat(&[b" ", placeholder])
    } else {
        cat(&[b" ", &quote(value, true)])
    }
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

fn shared_address(value: &[u8]) -> Vec<u8> {
    if value.starts_with(b"shared:") {
        value.to_vec()
    } else {
        cat(&[b"shared:", value])
    }
}

fn prefix_find_arg(arg: &[u8]) -> Vec<u8> {
    if arg.len() >= 2 && (arg[0] == b'\'' || arg[0] == b'"') {
        let q = arg[0];
        return cat(&[&[q], b"shared:", &arg[1..]]);
    }
    cat(&[b"shared:", arg])
}

fn shared_command(rest: &[u8]) -> Vec<u8> {
    let trimmed_nl = rest.strip_suffix(b"\n").unwrap_or(rest);
    let has_nl = trimmed_nl.len() < rest.len();
    let mut words = trimmed_nl
        .split(|b| *b == b' ')
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let mut indices: &[usize] = &[];
    match words.first().map(Vec::as_slice) {
        Some(b"chapter" | b"use" | b"topic" | b"decide" | b"open" | b"done" | b"brainstorm") => {
            indices = &[1];
        }
        Some(b"find") => {
            if let Some(word) = words.get_mut(1)
                && !word.is_empty()
            {
                *word = prefix_find_arg(word);
            }
        }
        Some(b"show" | b"close" | b"reopen" | b"remove") => {
            if words.get(1).is_some_and(|word| {
                matches!(
                    word.as_slice(),
                    b"chapter" | b"topic" | b"decision" | b"thread" | b"brainstorm"
                )
            }) {
                indices = &[2];
            } else {
                indices = &[1];
            }
        }
        Some(b"rename") => match words.get(1).map(Vec::as_slice) {
            Some(b"chapter") => indices = &[2, 3],
            Some(b"topic") => indices = &[2],
            _ => {}
        },
        Some(b"move") => match words.get(1).map(Vec::as_slice) {
            Some(b"chapter" | b"thread") => indices = &[2, 3],
            Some(b"decision") => indices = &[2, 4],
            _ => indices = &[1, 2],
        },
        _ => {}
    }
    for &index in indices {
        if index < words.len() && !words[index].is_empty() && !words[index].starts_with(b"shared:")
        {
            words[index] = shared_address(&words[index]);
        }
    }
    let mut out = words.join(&b" "[..]);
    if has_nl {
        out.push(b'\n');
    }
    out
}

enum Route {
    Project,
    Shared(Vec<Vec<u8>>),
    CrossTopic {
        from: Vec<u8>,
        to: Vec<u8>,
        from_shared: bool,
        to_shared: bool,
    },
    CrossChapter {
        from: Vec<u8>,
        to: Vec<u8>,
        from_shared: bool,
        to_shared: bool,
    },
    CrossRefused(&'static [u8]),
}

fn split_shared_arg(word: &[u8]) -> (bool, Vec<u8>) {
    match word.strip_prefix(b"shared:") {
        Some(rest) => (true, rest.to_vec()),
        None => (false, word.to_vec()),
    }
}

fn route_request(raw_bytes: &[Vec<u8>]) -> Route {
    let Some(first) = raw_bytes.first().map(Vec::as_slice) else {
        return Route::Project;
    };
    let rest = &raw_bytes[1..];
    match first {
        b"make" | b"place" | b"commit" | b"pause" | b"resume" | b"save" | b"load" | b"shared"
        | b"channel" | b"listen" | b"talk" | b"say" | b"inbox" | b"cruise" => Route::Project,
        b"find" => {
            let Some(word) = rest.first() else {
                return Route::Project;
            };
            if word == b"--" {
                return Route::Project;
            }
            if let Some(stripped) = word.strip_prefix(b"shared:") {
                let mut routed = raw_bytes.to_vec();
                routed[1] = stripped.to_vec();
                return Route::Shared(routed);
            }
            Route::Project
        }
        b"chapter" | b"use" | b"topic" | b"decide" | b"open" | b"done" => {
            if let Some(word) = rest.first()
                && let Some(stripped) = word.strip_prefix(b"shared:")
            {
                let mut routed = raw_bytes.to_vec();
                routed[1] = stripped.to_vec();
                return Route::Shared(routed);
            }
            Route::Project
        }
        b"brainstorm" => {
            if let Some(word) = rest.first()
                && word != b"--history"
                && word != b"--save"
                && let Some(stripped) = word.strip_prefix(b"shared:")
            {
                let mut routed = raw_bytes.to_vec();
                routed[1] = stripped.to_vec();
                return Route::Shared(routed);
            }
            Route::Project
        }
        b"show" | b"close" | b"reopen" | b"remove" => {
            let sub = rest.first().map(Vec::as_slice);
            let idx = if matches!(
                sub,
                Some(b"chapter" | b"topic" | b"decision" | b"thread" | b"brainstorm")
            ) {
                2
            } else {
                1
            };
            if let Some(word) = raw_bytes.get(idx)
                && let Some(stripped) = word.strip_prefix(b"shared:")
            {
                let mut routed = raw_bytes.to_vec();
                routed[idx] = stripped.to_vec();
                return Route::Shared(routed);
            }
            Route::Project
        }
        b"rename" => match rest.first().map(Vec::as_slice) {
            Some(b"chapter") if rest.len() == 3 => {
                let (old_s, old) = split_shared_arg(&rest[1]);
                let (new_s, new) = split_shared_arg(&rest[2]);
                if old_s != new_s {
                    Route::CrossRefused(
                        b"cannot rename chapter between project notes and shared notes.",
                    )
                } else if old_s {
                    let mut routed = raw_bytes.to_vec();
                    routed[2] = old;
                    routed[3] = new;
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            Some(b"topic") if rest.len() == 3 => {
                if let Some(stripped) = rest[1].strip_prefix(b"shared:") {
                    let mut routed = raw_bytes.to_vec();
                    routed[2] = stripped.to_vec();
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            _ => Route::Project,
        },
        b"move" => match rest.first().map(Vec::as_slice) {
            Some(b"chapter") if rest.len() == 3 => {
                let (from_shared, from) = split_shared_arg(&rest[1]);
                let (to_shared, to) = split_shared_arg(&rest[2]);
                if from_shared != to_shared {
                    Route::CrossChapter {
                        from,
                        to,
                        from_shared,
                        to_shared,
                    }
                } else if from_shared {
                    let mut routed = raw_bytes.to_vec();
                    routed[2] = from;
                    routed[3] = to;
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            Some(b"decision") if rest.len() == 4 => {
                let (from_shared, from) = split_shared_arg(&rest[1]);
                let (to_shared, to) = split_shared_arg(&rest[3]);
                if from_shared != to_shared {
                    Route::CrossRefused(
                        b"cannot move decision between project notes and shared notes.",
                    )
                } else if from_shared {
                    let mut routed = raw_bytes.to_vec();
                    routed[2] = from;
                    routed[4] = to;
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            Some(b"thread") if rest.len() == 3 => {
                let (from_shared, from) = split_shared_arg(&rest[1]);
                let (to_shared, to) = split_shared_arg(&rest[2]);
                if from_shared != to_shared {
                    Route::CrossRefused(
                        b"cannot move thread between project notes and shared notes.",
                    )
                } else if from_shared {
                    let mut routed = raw_bytes.to_vec();
                    routed[2] = from;
                    routed[3] = to;
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            Some(first_arg)
                if rest.len() == 2 && first_arg != b"decision" && first_arg != b"thread" =>
            {
                let (from_shared, from) = split_shared_arg(&rest[0]);
                let (to_shared, to) = split_shared_arg(&rest[1]);
                if from_shared != to_shared {
                    Route::CrossTopic {
                        from,
                        to,
                        from_shared,
                        to_shared,
                    }
                } else if from_shared {
                    let mut routed = raw_bytes.to_vec();
                    routed[1] = from;
                    routed[2] = to;
                    Route::Shared(routed)
                } else {
                    Route::Project
                }
            }
            _ => Route::Project,
        },
        _ => Route::Project,
    }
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

pub(crate) enum SharedDir {
    Unset,
    Ready(Vec<u8>),
    Unavailable(Vec<u8>, Vec<u8>),
}

pub(crate) fn channel_dir_for_root(root: &Path, loop_name: &[u8]) -> SharedDir {
    let loop_file = config::read_loop_file(root, "");
    let root_bytes = path_bytes(root).into_owned();
    let ChannelSetting::Path(path) = loop_file.channel(&root_bytes) else {
        return SharedDir::Unset;
    };
    let entry = slashes(path.as_bytes());
    let raw = if entry == b"~" {
        home().unwrap_or_default()
    } else if let Some(rest) = entry.strip_prefix(b"~/") {
        home().map_or_else(Vec::new, |home| join(&home, rest))
    } else if absolute_entry(&entry) {
        entry
    } else {
        join(&root_bytes, &entry)
    };
    let Some(real) = canonical_allow_missing(&fsp(&raw)) else {
        return SharedDir::Unavailable(
            b"channel is not readable.".to_vec(),
            cat(&[b"Next: ", loop_name, b" navigate channel DIR"]),
        );
    };
    if !real.is_dir() || fs::read_dir(&real).is_err() {
        return SharedDir::Unavailable(
            b"channel is not readable.".to_vec(),
            cat(&[b"Next: ", loop_name, b" navigate channel DIR"]),
        );
    }
    SharedDir::Ready(path_bytes(&real).into_owned())
}

pub(super) fn notes_dir(root: &[u8], entry: &[u8]) -> Option<Vec<u8>> {
    let entry = &slashes(entry);
    let raw = if entry == b"~" {
        home()?
    } else if let Some(rest) = entry.strip_prefix(b"~/") {
        join(&home()?, rest)
    } else if absolute_entry(entry) {
        entry.to_vec()
    } else {
        join(root, entry)
    };
    real(&raw)
}

fn canonical_allow_missing(path: &Path) -> Option<PathBuf> {
    canonical_resolve(path, 0)
}

fn canonical_resolve(path: &Path, depth: usize) -> Option<PathBuf> {
    if depth > 40 {
        return None;
    }
    if let Ok(real) = fs::canonicalize(path) {
        return Some(real);
    }
    let mut acc = PathBuf::new();
    let mut components = path.components().peekable();
    while let Some(comp) = components.next() {
        match comp {
            std::path::Component::RootDir => acc.push(comp.as_os_str()),
            std::path::Component::Prefix(prefix) => acc.push(prefix.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                acc.pop();
            }
            std::path::Component::Normal(part) => {
                acc.push(part);
                if let Ok(meta) = fs::symlink_metadata(&acc)
                    && meta.file_type().is_symlink()
                {
                    let target = fs::read_link(&acc).ok()?;
                    let mut next = if target.is_absolute() {
                        target
                    } else {
                        acc.parent()?.join(target)
                    };
                    for rest in components {
                        next.push(rest.as_os_str());
                    }
                    return canonical_resolve(&next, depth + 1);
                }
                if let Ok(real) = fs::canonicalize(&acc) {
                    acc = real;
                }
            }
        }
    }
    (!acc.as_os_str().is_empty()).then_some(acc)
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

fn today() -> Vec<u8> {
    billet::clock::today().into_bytes()
}

#[derive(Clone, Copy, PartialEq, Eq)]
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

enum Target<'a> {
    Chapter(&'a [u8]),
    Topic(&'a [u8]),
    Decision(&'a [u8], u64),
    Thread(&'a [u8]),
}

fn positive(raw: &[u8]) -> R<u64> {
    let ok = !raw.is_empty()
        && raw.iter().all(u8::is_ascii_digit)
        && std::str::from_utf8(raw)
            .ok()
            .and_then(|text| text.parse::<u64>().ok())
            .is_some_and(|n| n > 0 && n < i64::MAX as u64);
    if !ok {
        return Err(deny(&[USAGE]));
    }
    Ok(std::str::from_utf8(raw).unwrap().parse::<u64>().unwrap())
}

fn target<'a>(rest: &'a [&'a [u8]]) -> R<Target<'a>> {
    match rest {
        [b"chapter", name] => Ok(Target::Chapter(name)),
        [b"topic", raw] => Ok(Target::Topic(raw)),
        [b"decision", raw, n] => Ok(Target::Decision(raw, positive(n)?)),
        [b"thread", raw] => Ok(Target::Thread(raw)),
        _ => Err(deny(&[USAGE])),
    }
}

enum Setup {
    Done,
    Retry,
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
    meta: Option<Meta>,
    shared: bool,
    quiet: bool,
    talk: Option<Option<talk::TalkOption>>,
}

fn not_made(path: &[u8], nav: &Nav) -> u8 {
    nav.deny_msg(&[
        &cat(&[b"the file ", &nav.show(path), b" was not made by blt-loop."]),
        &nav.repair_next(),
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
        let rest = if self.shared {
            shared_command(rest)
        } else {
            rest.to_vec()
        };
        cat(&[b"Next: ", &self.loop_name, b" navigate ", &rest])
    }

    fn repair_next(&self) -> Vec<u8> {
        if self.shared {
            cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"])
        } else {
            self.next(b"place DIR")
        }
    }

    fn deny_msg(&self, lines: &[&[u8]]) -> u8 {
        if self.quiet { 2 } else { deny(lines) }
    }

    fn foreign(&self, path: &[u8]) -> u8 {
        not_made(path, self)
    }

    fn shared_files_dir(&self, name: &[u8]) -> bool {
        self.shared && (name == b"files" || name == b"channel") && plain_dir(&join(&self.dir, name))
    }

    fn shared_new_foreign(&self, path: &[u8]) -> u8 {
        self.deny_msg(&[
            &cat(&[
                b"the file ",
                &self.show(path),
                b" was not made by blt-loop.",
            ]),
            &cat(&[
                b"Next: move that file out or use an empty directory, then run ",
                &self.loop_name,
                b" navigate shared DIR",
            ]),
        ])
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

    fn topic_summary(&self, text: &[u8]) -> R<()> {
        self.text(text, b"TEXT")?;
        if has_unicode_line_break(text) {
            return Err(deny(&[
                b"TEXT has a line break or another control character; give one line.",
            ]));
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
        if name == GENERAL {
            return true;
        }
        if !plain_dir(&cat(&[&self.dir, b"/chapters/", name])) {
            return false;
        }
        self.meta.as_ref().is_none_or(|meta| {
            !meta
                .retired
                .contains(&String::from_utf8_lossy(name).into_owned())
        })
    }

    fn need_chapter(&self, name: &[u8]) -> R<()> {
        if self.chapter_exists(name) {
            return Ok(());
        }
        Err(deny(&[
            &cat(&[
                b"there is no chapter ",
                &self.chapter_label(name),
                b" in ",
                &self.shown,
                b".",
            ]),
            &self.next(&cat(&[b"chapter ", name, b" TEXT"])),
        ]))
    }

    fn layout(&mut self, full: bool) -> R<()> {
        self.state = State::Missing;
        self.has_chapters = false;
        self.chapters.clear();
        self.meta = None;
        if !is_dir(&self.dir) {
            if exists(&self.dir) {
                return Err(self.deny_msg(&[
                    &cat(&[b"cannot make ", &self.shown, b"."]),
                    &self.repair_next(),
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
        let fixed_found = fixed.iter().any(|name| exists(&join(&self.dir, name)));
        let first = fixed
            .iter()
            .map(|name| name.to_vec())
            .chain(
                glob_all(&self.dir)
                    .into_iter()
                    .filter(|name| !self.shared_files_dir(name)),
            )
            .map(|name| join(&self.dir, &name))
            .find(|path| exists(path));
        let Some(entry) = first else {
            return Ok(());
        };
        if self.shared && !fixed_found {
            return Err(self.shared_new_foreign(&entry));
        }
        self.state = State::Ready;
        let d = self.dir.clone();
        let (i, o, t) = (
            join(&d, b"index.md"),
            join(&d, b"open.md"),
            join(&d, b"topics"),
        );
        let ch = join(&d, b"chapters");
        match model::read_meta(&d) {
            Ok(meta) => self.meta = meta,
            Err(path) => return Err(self.foreign(&path)),
        }
        let retired: Vec<Vec<u8>> = self
            .meta
            .as_ref()
            .map(|meta| meta.retired.iter().map(|n| n.as_bytes().to_vec()).collect())
            .unwrap_or_default();
        if exists(&ch) {
            if !plain_dir(&ch) {
                return Err(self.foreign(&ch));
            }
            let mut list = Vec::new();
            for name in glob_all(&ch) {
                let item = join(&ch, &name);
                if retired.contains(&name) && plain_dir(&item) {
                    continue;
                }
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
                && (self.has_chapters || read(&i).and_then(|b| model::parse_index(&b)).is_some()))
        {
            return Err(self.foreign(&i));
        }
        if exists(&o)
            && !(plain_file(&o)
                && (self.has_chapters || read(&o).is_some_and(|b| model::parse_open(&b).is_ok())))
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
        if !(is_file(&i) && is_file(&o) && (!exists(&t) || plain_dir(&t))) {
            return Err(self.foreign(&entry));
        }
        if !self.has_chapters || full {
            self.load_chapter(GENERAL, &self.meta.clone().unwrap_or_default())?;
        }
        if full {
            for name in self.chapters.clone() {
                let cdir = self.chapter_dir(&name);
                self.load_chapter_at(&cdir, &name, &self.meta.clone().unwrap_or_default())?;
            }
        }
        Ok(())
    }

    fn need_dir(&mut self) -> R<()> {
        self.layout(false)?;
        match self.state {
            State::Missing if self.shared => Err(self.deny_msg(&[
                &cat(&[
                    b"the shared notes directory ",
                    &self.shown,
                    b" does not exist.",
                ]),
                &self.repair_next(),
            ])),
            State::Empty if self.shared => Err(self.deny_msg(&[
                &cat(&[
                    b"the shared notes directory ",
                    &self.shown,
                    b" is not set up.",
                ]),
                &self.repair_next(),
            ])),
            State::Missing => Err(self.deny_msg(&[
                &cat(&[b"the notes directory ", &self.shown, b" does not exist."]),
                &cat(&[
                    b"Next: ",
                    &self.loop_name,
                    b" navigate make, or ",
                    &self.loop_name,
                    b" navigate place DIR",
                ]),
            ])),
            State::Empty => Err(self.deny_msg(&[
                &cat(&[b"the notes directory ", &self.shown, b" is not set up."]),
                &self.next(b"make"),
            ])),
            State::Ready => Ok(()),
        }
    }

    fn numbering(&mut self) -> R<Meta> {
        if let Some(meta) = &self.meta {
            return Ok(meta.clone());
        }
        model::scan(&self.dir.clone(), &self.chapters.clone()).map_err(|path| self.foreign(&path))
    }

    fn load_chapter(&self, name: &[u8], meta: &Meta) -> R<Chapter> {
        let cdir = self.chapter_dir(name);
        self.load_chapter_at(&cdir, name, meta)
    }

    fn load_chapter_at(&self, cdir: &[u8], name: &[u8], meta: &Meta) -> R<Chapter> {
        model::load(
            cdir,
            name,
            meta,
            &|path| self.foreign(path),
            &|path| self.notes_read_failed(path),
            None,
        )
    }

    fn load_chapter_for_remove(
        &self,
        cdir: &[u8],
        name: &[u8],
        meta: &Meta,
    ) -> R<(Chapter, model::CheckedFiles)> {
        let mut checked = model::CheckedFiles::new();
        let chap = model::load(
            cdir,
            name,
            meta,
            &|path| self.foreign(path),
            &|path| self.notes_read_failed(path),
            Some(&mut checked),
        )?;
        Ok((chap, checked))
    }

    fn load_all(&self, meta: &Meta) -> R<Vec<Chapter>> {
        let mut out = vec![self.load_chapter(GENERAL, meta)?];
        for name in &self.chapters {
            out.push(self.load_chapter(name, meta)?);
        }
        Ok(out)
    }

    fn stage_meta(&self, batch: &mut Batch, meta: &Meta) {
        let same = match &self.meta {
            Some(old) => old.same(meta),
            None => meta.same(&Meta::default()),
        };
        if !same {
            let path = join(&self.dir, model::STATE);
            let bytes = model::meta_bytes(meta);
            if self.meta.is_some() {
                batch.write(path, bytes);
            } else {
                batch.write_new(path, bytes);
            }
        }
    }

    fn stage_threads(&self, batch: &mut Batch, chap: &Chapter) {
        self.stage_thread_files(batch, chap);
        batch.write(join(&chap.dir, b"index.md"), model::index_bytes(chap));
    }

    fn stage_thread_files(&self, batch: &mut Batch, chap: &Chapter) {
        let history = join(&chap.dir, b"history.md");
        if chap.has_history {
            batch.write(history, model::history_bytes(chap));
        } else if !chap.closed_threads().is_empty() {
            batch.write_new(history, model::history_bytes(chap));
        }
        batch.write(join(&chap.dir, b"open.md"), model::open_bytes(chap));
    }

    fn need_topic(&self, chap: &Chapter, ch: &[u8], topic: &[u8], qualified: bool) -> R<()> {
        if chap.topics.contains_key(topic) {
            return Ok(());
        }
        let shown_topic = if self.shared {
            self.label(ch, topic)
        } else {
            topic.to_vec()
        };
        if self.has_chapters || qualified {
            Err(deny(&[
                &cat(&[
                    b"there is no topic ",
                    &shown_topic,
                    b" in chapter ",
                    &self.chapter_label(ch),
                    b" of ",
                    &self.shown,
                    b".",
                ]),
                &self.next(&cat(&[b"topic ", ch, b".", topic])),
            ]))
        } else {
            Err(deny(&[
                &cat(&[
                    b"there is no topic ",
                    &shown_topic,
                    b" in ",
                    &self.shown,
                    b".",
                ]),
                &self.next(&cat(&[b"topic ", topic])),
            ]))
        }
    }

    fn shared_current(&self) -> Vec<u8> {
        let Some(name) = channel::read_current(&self.root_path, &self.dir) else {
            return GENERAL.to_vec();
        };
        if !name_ok(&name) || !self.chapter_exists(&name) {
            return GENERAL.to_vec();
        }
        let meta = self.meta.clone().unwrap_or_default();
        if self
            .load_chapter(&name, &meta)
            .is_ok_and(|chap| chap.closed.is_none())
        {
            return name;
        }
        GENERAL.to_vec()
    }

    fn parse_topic(&self, cmd: &[u8], raw: &[u8], tail: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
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
        if self.shared {
            return Ok((self.shared_current(), raw.to_vec()));
        }
        if self.has_chapters {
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

    fn parse_thread(&self, cmd: &[u8], raw: &[u8], tail: &[u8]) -> R<(Vec<u8>, u64)> {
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
        match split_dot(raw) {
            Some((ch, rest)) => {
                if !name_ok(ch) {
                    return Err(self.bad_name(b"chapter", ch));
                }
                let thread = upper(rest);
                if !is_thread(&thread) {
                    return Err(self.not_thread(raw));
                }
                self.need_chapter(ch)?;
                let n = std::str::from_utf8(&thread[1..])
                    .ok()
                    .and_then(|text| text.parse::<u64>().ok())
                    .filter(|n| *n < i64::MAX as u64)
                    .ok_or_else(|| self.not_thread(raw))?;
                Ok((ch.to_vec(), n))
            }
            None => {
                let thread = upper(raw);
                if !is_thread(&thread) {
                    return Err(self.not_thread(raw));
                }
                if self.shared {
                    let n = std::str::from_utf8(&thread[1..])
                        .ok()
                        .and_then(|text| text.parse::<u64>().ok())
                        .filter(|n| *n < i64::MAX as u64)
                        .ok_or_else(|| self.not_thread(raw))?;
                    return Ok((self.shared_current(), n));
                }
                if self.has_chapters {
                    return Err(deny(&[
                        &cat(&[
                            b"these notes have chapters; give the full thread ID, not ",
                            &thread,
                            b".",
                        ]),
                        &self.next(&cat(&[cmd, b" CHAPTER.", &thread, tail])),
                    ]));
                }
                let n = std::str::from_utf8(&thread[1..])
                    .ok()
                    .and_then(|text| text.parse::<u64>().ok())
                    .filter(|n| *n < i64::MAX as u64)
                    .ok_or_else(|| self.not_thread(raw))?;
                Ok((GENERAL.to_vec(), n))
            }
        }
    }

    fn thread_label(&self, ch: &[u8], n: u64) -> Vec<u8> {
        let id = cat(&[b"T", n.to_string().as_bytes()]);
        let label = if self.has_chapters {
            cat(&[ch, b".", &id])
        } else {
            id
        };
        if self.shared {
            shared_address(&label)
        } else {
            label
        }
    }

    fn label(&self, ch: &[u8], topic: &[u8]) -> Vec<u8> {
        let label = if self.has_chapters {
            cat(&[ch, b".", topic])
        } else {
            topic.to_vec()
        };
        if self.shared {
            shared_address(&label)
        } else {
            label
        }
    }

    fn chapter_label(&self, ch: &[u8]) -> Vec<u8> {
        if self.shared {
            shared_address(ch)
        } else {
            ch.to_vec()
        }
    }

    fn open_scope(&self, chap: &Chapter, ch: &[u8], topic: Option<&[u8]>) -> R<()> {
        if chap.closed.is_some() {
            let label = self.chapter_label(ch);
            return Err(deny(&[
                &cat(&[b"chapter ", &label, b" is closed."]),
                &self.next(&cat(&[b"reopen chapter ", ch])),
            ]));
        }
        if let Some(name) = topic
            && let Some(t) = chap.topics.get(name)
            && t.closed.is_some()
        {
            let label = self.label(ch, name);
            return Err(deny(&[
                &cat(&[b"topic ", &label, b" is closed."]),
                &self.next(&cat(&[b"reopen topic ", &label])),
            ]));
        }
        Ok(())
    }

    fn check_pause(&self, dir: &[u8]) -> R<()> {
        if let Some(since) = model::read_meta(dir)
            .map_err(|path| self.foreign(&path))?
            .and_then(|meta| meta.pause)
        {
            return Err(deny(&[
                &cat(&[
                    b"notes in ",
                    &self.show(dir),
                    b" are paused since ",
                    since.as_bytes(),
                    b".",
                ]),
                &self.next(b"resume"),
            ]));
        }
        Ok(())
    }

    fn emit(&self, bytes: &[u8]) {
        let _ = io::stdout().write_all(bytes);
    }

    pub(super) fn commits_on(&self) -> bool {
        self.loop_file.navigator_commit_on()
    }

    fn git(&self) {
        if self.shared {
            return;
        }
        if self.commits_on() {
            match commit::run(self) {
                commit::Outcome::Skipped(reason) | commit::Outcome::Failed(reason) => {
                    self.emit(&cat(&[b"Not committed: ", &reason, b"\n"]));
                }
                _ => {}
            }
            return;
        }
        self.status_line();
    }

    fn status_line(&self) {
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
                "history.md",
                ".state.json",
                ":(glob)topics/*.md",
                ":(glob)brainstorm/*.md",
                ":(glob)chapters/*/about.md",
                ":(glob)chapters/*/index.md",
                ":(glob)chapters/*/open.md",
                ":(glob)chapters/*/history.md",
                ":(glob)chapters/*/topics/*.md",
                ":(exclude,glob)about.md/**",
                ":(exclude,glob)current.md/**",
                ":(exclude,glob)index.md/**",
                ":(exclude,glob)open.md/**",
                ":(exclude,glob)history.md/**",
                ":(exclude,glob).state.json/**",
                ":(exclude,glob)brainstorm/*.md/**",
                ":(exclude,glob)chapters/*/about.md/**",
                ":(exclude,glob)chapters/*/index.md/**",
                ":(exclude,glob)chapters/*/open.md/**",
                ":(exclude,glob)chapters/*/history.md/**",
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
        self.deny_msg(&[&cat(&[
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
                self.repair_next(),
            ],
        )?;
        let chap = Chapter {
            dir: self.dir.clone(),
            name: GENERAL.to_vec(),
            about: b"project-wide notes".to_vec(),
            closed: None,
            topics: Default::default(),
            threads: Default::default(),
            has_history: false,
        };
        batch.write(join(&self.dir, b"open.md"), model::open_bytes(&chap));
        batch.write(join(&self.dir, b"index.md"), model::index_bytes(&chap));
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

    fn shared_error_lines(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        match self.loop_file.shared_notes(&self.root) {
            SharedNotes::Missing => Some((
                b"shared notes are not set.".to_vec(),
                cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
            )),
            SharedNotes::Refused => Some((
                b"shared notes were refused.".to_vec(),
                cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
            )),
            SharedNotes::Path(path) => {
                let raw = self.path_of(path.as_bytes());
                let Some(real) = canonical_allow_missing(&fsp(&raw)) else {
                    return Some((
                        b"shared notes are not readable.".to_vec(),
                        cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
                    ));
                };
                if !real.is_dir() || fs::read_dir(&real).is_err() {
                    return Some((
                        b"shared notes are not readable.".to_vec(),
                        cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
                    ));
                }
                None
            }
        }
    }

    fn shared_setting(&self) -> Result<Vec<u8>, u8> {
        if let Some((message, next)) = self.shared_error_lines() {
            return Err(deny(&[&message, &next]));
        }
        let SharedNotes::Path(path) = self.loop_file.shared_notes(&self.root) else {
            unreachable!();
        };
        let raw = self.path_of(path.as_bytes());
        let real = canonical_allow_missing(&fsp(&raw)).expect("checked readable");
        Ok(path_bytes(&real).into_owned())
    }

    fn validate_shared_path(&self, raw: &[u8]) -> Result<Vec<u8>, u8> {
        self.text(raw, b"DIR")?;
        let path = self.path_of(raw);
        let Some(real) = canonical_allow_missing(&fsp(&path)) else {
            return Err(deny(&[
                b"cannot read the shared notes path.",
                &cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
            ]));
        };
        let notes = canonical_allow_missing(&fsp(&self.dir)).unwrap_or_else(|| fsp(&self.dir));
        let loop_path = self
            .loop_file
            .fs_path(&self.root_path)
            .and_then(|path| canonical_allow_missing(&path));
        let overlaps =
            |other: &Path| real == other || real.starts_with(other) || other.starts_with(&real);
        if overlaps(&notes) || loop_path.as_deref().is_some_and(overlaps) {
            return Err(deny(&[
                b"shared notes overlap the loop file or project notes.",
                &cat(&[b"Next: ", &self.loop_name, b" navigate shared DIR"]),
            ]));
        }
        Ok(path_bytes(&real).into_owned())
    }

    fn check_loop_file_writable(&self) -> R<()> {
        if self.loop_file.present && !self.loop_file.problems.is_empty() {
            return Err(deny(&[
                &cat(&[b"the loop file ", &self.loop_file.path, b" is not valid:"]),
                &self.loop_file.problems,
                &cat(&[b"Next: the person runs ", &self.loop_name, b" config"]),
            ]));
        }
        if self.settings.is_none() {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        }
        Ok(())
    }

    fn pin_loop_file(&self) -> R<LoopPin> {
        let Some(settings) = self.settings.as_ref() else {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        };
        settings.pin().map_err(|err| {
            if err.error.kind() == io::ErrorKind::PermissionDenied {
                let target = self
                    .loop_file
                    .fs_path(&self.root_path)
                    .and_then(|path| canonical_allow_missing(&path))
                    .and_then(|path| path.parent().map(|parent| path_bytes(parent).into_owned()))
                    .unwrap_or_else(|| self.loop_file.path.clone());
                self.write_failed(Failed::At(target))
            } else {
                self.write_failed(Failed::Journal(err))
            }
        })
    }

    fn write_loop_setting(&mut self, key: &str, value: J) -> R<Setup> {
        self.check_loop_file_writable()?;
        let pin = self.pin_loop_file()?;
        self.write_loop_setting_pinned(key, value, pin)
    }

    fn write_loop_setting_pinned(&mut self, key: &str, value: J, pin: LoopPin) -> R<Setup> {
        self.check_loop_file_writable()?;
        let Some(actual) = self.loop_file.fs_path(&self.root_path) else {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        };
        let Some(loop_path) = canonical_allow_missing(&actual) else {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        };
        let mut root_value = match &self.loop_file.value {
            Some(value) if self.loop_file.present => value.clone(),
            _ => J::Obj(Vec::new()),
        };
        root_value
            .entry("navigator")
            .entry(&String::from_utf8_lossy(&self.root))
            .set(key, value);
        let mut bytes = root_value.pretty().into_bytes();
        bytes.push(b'\n');
        let parent = loop_path
            .parent()
            .ok_or_else(|| self.write_failed(Failed::At(self.loop_file.path.clone())))?;
        fs::create_dir_all(parent)
            .map_err(|_| self.write_failed(Failed::At(path_bytes(parent).into_owned())))?;
        let temp = parent.join(format!(".loop.json.tmp.{}", std::process::id()));
        let write_result = (|| -> io::Result<()> {
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temp)?;
            file.write_all(&bytes)?;
            file.sync_data()?;
            drop(file);
            Ok(())
        })();
        if write_result.is_err() {
            let _ = fs::remove_file(&temp);
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        }
        if self.settings_stale() {
            let _ = fs::remove_file(&temp);
            drop(pin);
            return Ok(Setup::Retry);
        }
        if fs::rename(&temp, &loop_path).is_err() {
            let _ = fs::remove_file(&temp);
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        }
        remove_old_loop_temps(parent);
        drop(pin);
        self.loop_file.value = Some(root_value);
        self.loop_file.present = true;
        Ok(Setup::Done)
    }

    fn settings_stale(&self) -> bool {
        self.settings
            .as_ref()
            .is_some_and(|settings| !settings.current_dir())
    }

    fn shared(&mut self, args: &[&[u8]]) -> R<Setup> {
        if args.len() == 1 && args[0] == b"--no" {
            if matches!(
                self.write_loop_setting("shared", J::Bool(false))?,
                Setup::Retry
            ) {
                return Ok(Setup::Retry);
            }
            self.emit(b"Shared notes refused\n");
            return Ok(Setup::Done);
        }
        let [raw] = args else {
            return Err(deny(&[USAGE]));
        };
        self.check_loop_file_writable()?;
        let path = self.validate_shared_path(raw)?;
        self.scope.take();
        self.dir = path.clone();
        self.shown = self.show(&path);
        self.from = b"shared".to_vec();
        self.shared = true;
        let scope = match Scope::notes_blocking(&self.dir, self.settings.as_ref()) {
            Ok(scope) => scope,
            Err(error) if error.stale => return Ok(Setup::Retry),
            Err(error) => return Err(lock_failed(error)),
        };
        scope
            .recover_notes(self.settings.as_ref())
            .map_err(recovery_failed)?;
        if self.settings_stale() || !scope.current_dir() {
            return Ok(Setup::Retry);
        }
        self.scope = Some(scope);
        let mut batch = Batch::new();
        let line = self.setup(&mut batch)?;
        let pin = self.pin_loop_file()?;
        self.commit(&batch)?;
        self.scope.take();
        match self.write_loop_setting_pinned(
            "shared",
            J::Str(String::from_utf8_lossy(&path).into_owned()),
            pin,
        )? {
            Setup::Done => {}
            Setup::Retry => return Ok(Setup::Retry),
        }
        self.emit(&cat(&[&line, b"\nShared notes: ", &self.shown, b"\n"]));
        Ok(Setup::Done)
    }

    fn talk(&mut self, args: &[&[u8]]) -> R<Setup> {
        let value = match args {
            [b"ask"] => "ask",
            [b"free"] => "free",
            _ => return Err(deny(&[USAGE])),
        };
        if matches!(
            self.write_loop_setting("talk", J::Str(value.to_string()))?,
            Setup::Retry
        ) {
            return Ok(Setup::Retry);
        }
        self.emit(&cat(&[b"Talk: ", value.as_bytes(), b"\n"]));
        Ok(Setup::Done)
    }

    fn channel_failed(&self, error: channel::ChannelError) -> u8 {
        let msg = error.message();
        match error.next() {
            Some(next) => deny(&[msg.as_bytes(), next.as_bytes()]),
            None => deny(&[msg.as_bytes()]),
        }
    }

    fn channel_notes(&self) -> Result<Vec<u8>, u8> {
        match self.loop_file.channel(&self.root) {
            ChannelSetting::Missing => Err(deny(&[b"channel is not set.", &self.channel_next()])),
            ChannelSetting::Refused => Err(deny(&[b"channel was refused.", &self.channel_next()])),
            ChannelSetting::Path(path) => {
                let raw = self.path_of(path.as_bytes());
                let Some(real) = canonical_allow_missing(&fsp(&raw)) else {
                    return Err(deny(&[b"channel is not readable.", &self.channel_next()]));
                };
                Ok(path_bytes(&real).into_owned())
            }
        }
    }

    fn channel_next(&self) -> Vec<u8> {
        let others = self.loop_file.other_channels(&self.root);
        let mut next = cat(&[
            b"Next: ",
            &self.loop_name,
            b" navigate channel DIR or ",
            &self.loop_name,
            b" navigate channel --no",
        ]);
        if !others.is_empty() {
            next.extend_from_slice(b"; other projects: ");
            next.extend_from_slice(others.join(", ").as_bytes());
        }
        next
    }

    fn validate_channel_path(&self, raw: &[u8]) -> Result<Vec<u8>, u8> {
        self.text(raw, b"DIR")?;
        let path = self.path_of(raw);
        let Some(real) = canonical_allow_missing(&fsp(&path)) else {
            return Err(deny(&[
                b"cannot read the channel path.",
                &self.channel_next(),
            ]));
        };
        let notes = canonical_allow_missing(&fsp(&self.dir)).unwrap_or_else(|| fsp(&self.dir));
        let loop_path = self
            .loop_file
            .fs_path(&self.root_path)
            .and_then(|path| canonical_allow_missing(&path));
        let overlaps =
            |other: &Path| real == other || real.starts_with(other) || other.starts_with(&real);
        if overlaps(&notes) || loop_path.as_deref().is_some_and(overlaps) {
            return Err(deny(&[
                b"channel overlaps the loop file or project notes.",
                &self.channel_next(),
            ]));
        }
        if fs::symlink_metadata(&real).is_ok() && !real.is_dir() {
            return Err(deny(&[
                b"channel path is not a directory.",
                &self.channel_next(),
            ]));
        }
        Ok(path_bytes(&real).into_owned())
    }

    fn channel(&mut self, args: &[&[u8]]) -> R<Setup> {
        if args.is_empty() {
            let notes = self.channel_notes()?;
            self.emit(&cat(&[b"Channel: ", &self.show(&notes), b"\n"]));
            match channel::writer_status(&notes, &self.root_path) {
                Ok((lines, warnings)) => {
                    channel::print_warnings(&warnings);
                    for line in lines {
                        self.emit(&cat(&[line.as_bytes(), b"\n"]));
                    }
                    return Ok(Setup::Done);
                }
                Err(error) => return Err(self.channel_failed(error)),
            }
        }
        if args == [b"--no"] {
            if matches!(
                self.write_loop_setting("channel", J::Bool(false))?,
                Setup::Retry
            ) {
                return Ok(Setup::Retry);
            }
            self.emit(b"Channel refused\n");
            return Ok(Setup::Done);
        }
        let [raw] = args else {
            return Err(deny(&[USAGE]));
        };
        let path = self.validate_channel_path(raw)?;
        let channel_dir = fsp(&path).join("channel");
        fs::create_dir_all(&channel_dir).map_err(|error| {
            deny(&[
                format!("cannot make {}: {error}.", channel_dir.display()).as_bytes(),
                &self.channel_next(),
            ])
        })?;
        if matches!(
            self.write_loop_setting(
                "channel",
                J::Str(String::from_utf8_lossy(&path).into_owned())
            )?,
            Setup::Retry
        ) {
            return Ok(Setup::Retry);
        }
        self.emit(&cat(&[b"Channel: ", &self.show(&path), b"\n"]));
        Ok(Setup::Done)
    }

    fn listen(&mut self, args: &[&[u8]]) -> R<Setup> {
        let value = match args {
            [b"start"] => "start",
            [b"always"] => "always",
            _ => return Err(deny(&[USAGE])),
        };
        if matches!(
            self.write_loop_setting("listen", J::Str(value.to_string()))?,
            Setup::Retry
        ) {
            return Ok(Setup::Retry);
        }
        self.emit(&cat(&[b"Listen: ", value.as_bytes(), b"\n"]));
        Ok(Setup::Done)
    }

    fn say(&mut self, args: &[&[u8]]) -> R<()> {
        let mut words: Vec<&[u8]> = Vec::new();
        let mut spec: Option<&[u8]> = None;
        let mut options = true;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if options {
                if *arg == b"--" {
                    options = false;
                    continue;
                }
                if *arg == b"--wake" {
                    match (spec, rest.next()) {
                        (None, Some(value)) if !value.starts_with(b"--") => spec = Some(value),
                        _ => return Err(deny(&[USAGE])),
                    }
                    continue;
                }
                if arg.starts_with(b"--") {
                    return Err(deny(&[USAGE]));
                }
            }
            words.push(arg);
        }
        let text = words.join(&b" "[..]);
        if text.is_empty() {
            return Err(deny(&[USAGE]));
        }
        let by = if crate::session::own_agent().is_empty() {
            "person"
        } else {
            "project"
        };
        let notes = self.channel_notes()?;
        let wake = match spec {
            None => Vec::new(),
            Some(raw) => {
                let raw = std::str::from_utf8(raw)
                    .map_err(|_| deny(&[b"the names in --wake are not valid UTF-8 text."]))?;
                channel::resolve_wake(&notes, &self.root_path, raw)
                    .map_err(|error| self.channel_failed(error))?
            }
        };
        let message = channel::say_as(&notes, &self.root_path, &text, by, &wake)
            .map_err(|error| self.channel_failed(error))?;
        let sent =
            channel::say_recipients(&notes, &self.root_path, &wake).unwrap_or(channel::Sent {
                signature: message.project.clone(),
                woken: Vec::new(),
                later: Vec::new(),
            });
        let signature = if by == "person" {
            format!("person, {}", message.project)
        } else {
            sent.signature
        };
        self.emit(&cat(&[
            b"Message ",
            message.seq.to_string().as_bytes(),
            b" sent as ",
            signature.as_bytes(),
            b"\n",
        ]));
        self.emit(&cat(&[
            b"Woken now: ",
            if sent.woken.is_empty() {
                b"none".to_vec()
            } else {
                sent.woken.join(", ").into_bytes()
            }
            .as_slice(),
            b"\n",
        ]));
        if sent.later.is_empty() {
            self.emit(b"Reads later: none\n");
        } else {
            let rows = sent
                .later
                .iter()
                .map(|(name, seen)| match seen {
                    Some(seen) => format!("{name} (seen {seen})"),
                    None => format!("{name} (listens)"),
                })
                .collect::<Vec<_>>()
                .join(", ");
            self.emit(&cat(&[b"Reads later: ", rows.as_bytes(), b"\n"]));
        }
        Ok(())
    }

    fn write_messages(messages: &[channel::Message], older: usize) -> io::Result<()> {
        let out = channel::format_messages(messages, older);
        let mut stdout = io::stdout().lock();
        stdout.write_all(&out)?;
        stdout.flush()
    }

    fn inbox(&mut self, args: &[&[u8]]) -> R<()> {
        if !args.is_empty() && args != [b"--wait"] {
            return Err(deny(&[USAGE]));
        }
        let notes = self.channel_notes()?;
        if args == [b"--wait"] {
            channel::wait_unread(&notes, &self.root_path, Self::write_messages)
                .map_err(|error| self.channel_failed(error))?;
            if self.loop_file.navigator_listen(&self.root) == "always" {
                self.emit(&cat(&[
                    b"Next: start ",
                    &self.loop_name,
                    b" navigate inbox --wait again in the background\n",
                ]));
            }
            return Ok(());
        }
        channel::with_read(&notes, &self.root_path, |snapshot| {
            if !snapshot.messages.is_empty() || snapshot.older > 0 {
                Self::write_messages(&snapshot.messages, snapshot.older)?;
            }
            Ok((true, ()))
        })
        .map_err(|error| self.channel_failed(error))?;
        Ok(())
    }

    fn place(&mut self, arg: &[u8]) -> R<Setup> {
        if self.loop_file.present && !self.loop_file.problems.is_empty() {
            return Err(deny(&[
                &cat(&[b"the loop file ", &self.loop_file.path, b" is not valid:"]),
                &self.loop_file.problems,
                &cat(&[b"Next: the person runs ", &self.loop_name, b" config"]),
            ]));
        }
        let source = match Scope::notes(&self.dir, self.settings.as_ref()) {
            Ok(scope) => scope,
            Err(error) if error.stale => return Ok(Setup::Retry),
            Err(error) => return Err(lock_failed(error)),
        };
        source
            .recover_notes(self.settings.as_ref())
            .map_err(recovery_failed)?;
        if self.settings_stale() || !source.current_dir() {
            return Ok(Setup::Retry);
        }
        self.check_pause(&self.dir)?;
        self.text(arg, b"DIR")?;
        let arg = &slashes(arg);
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
        if let SharedNotes::Path(shared) = self.loop_file.shared_notes(&self.root)
            && let Some(shared_path) =
                canonical_allow_missing(&fsp(&self.path_of(shared.as_bytes())))
        {
            let candidate = fsp(&self.dir);
            if shared_path == candidate
                || shared_path.starts_with(&candidate)
                || candidate.starts_with(&shared_path)
            {
                return Err(deny(&[
                    b"the notes cannot overlap shared notes.",
                    &self.next(b"place DIR"),
                ]));
            }
        }
        if let ChannelSetting::Path(channel) = self.loop_file.channel(&self.root)
            && let Some(channel_path) =
                canonical_allow_missing(&fsp(&self.path_of(channel.as_bytes())))
        {
            let candidate = fsp(&self.dir);
            if channel_path == candidate
                || channel_path.starts_with(&candidate)
                || candidate.starts_with(&channel_path)
            {
                return Err(deny(&[
                    b"the notes cannot overlap the channel.",
                    &self.next(b"place DIR"),
                ]));
            }
        }
        if self.settings.is_none() {
            return Err(self.write_failed(Failed::At(self.loop_file.path.clone())));
        }
        let notes =
            match Scope::place_notes(&self.dir, self.settings.as_ref().unwrap(), Some(&source)) {
                Ok(scope) => scope,
                Err(error) if error.stale => return Ok(Setup::Retry),
                Err(error) => return Err(lock_failed(error)),
            };
        notes
            .recover_notes(self.settings.as_ref())
            .map_err(recovery_failed)?;
        if self.settings_stale() || !notes.current_dir() {
            return Ok(Setup::Retry);
        }
        self.check_pause(&self.dir)?;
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
        if let Some(parent) = fsp(&loop_path).parent() {
            remove_old_loop_temps(parent);
        }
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
        Ok(Setup::Done)
    }

    fn chapter(&mut self, name: &[u8], text: &[u8]) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        self.text(text, b"TEXT")?;
        let label = self.chapter_label(name);
        if self.chapter_exists(name) {
            let cdir = self.chapter_dir(name);
            let chap = self.load_chapter(name, &self.meta.clone().unwrap_or_default())?;
            if chap.closed.is_some() {
                return Err(deny(&[
                    &cat(&[b"chapter ", &label, b" is closed."]),
                    &self.next(&cat(&[b"reopen chapter ", name])),
                ]));
            }
            let mut batch = Batch::new();
            batch.write(join(&cdir, b"about.md"), model::about_bytes(text, None));
            self.commit(&batch)?;
            self.emit(&cat(&[b"Chapter ", &label, b" updated: ", text, b"\n"]));
        } else {
            let _ = self.load_chapter(GENERAL, &self.meta.clone().unwrap_or_default())?;
            let cdir = cat(&[&self.dir, b"/chapters/", name]);
            let mut meta = self.meta.clone();
            let mut batch = Batch::new();
            for slot in [
                b"about.md".as_slice(),
                b"index.md".as_slice(),
                b"open.md".as_slice(),
                b"history.md".as_slice(),
            ] {
                let item = join(&cdir, slot);
                if exists(&item) {
                    return Err(self.foreign(&item));
                }
            }
            let tdir = join(&cdir, b"topics");
            if exists(&tdir) {
                if !plain_dir(&tdir) {
                    return Err(self.foreign(&tdir));
                }
                let left = glob_md(&tdir).map_err(|_| self.notes_read_failed(&tdir))?;
                if let Some(first) = left.first() {
                    return Err(self.foreign(&join(&tdir, first)));
                }
            }
            batch.mkdir_p(
                &join(&cdir, b"topics"),
                vec![cat(&[b"cannot make ", &self.show(&cdir), b"."])],
            )?;
            let chap = Chapter {
                dir: cdir.clone(),
                name: name.to_vec(),
                about: text.to_vec(),
                closed: None,
                topics: Default::default(),
                threads: Default::default(),
                has_history: false,
            };
            batch.write(join(&cdir, b"about.md"), model::about_bytes(text, None));
            batch.write(join(&cdir, b"open.md"), model::open_bytes(&chap));
            batch.write(join(&cdir, b"index.md"), model::index_bytes(&chap));
            if let Some(meta) = meta.as_mut()
                && meta
                    .retired
                    .remove(&String::from_utf8_lossy(name).into_owned())
            {
                let meta = meta.clone();
                self.stage_meta(&mut batch, &meta);
            }
            self.commit(&batch)?;
            self.emit(&cat(&[b"Chapter ", &label, b" added: ", text, b"\n"]));
        }
        self.git();
        Ok(())
    }

    fn read_current(&self, path: &[u8]) -> R<Vec<u8>> {
        match fs::read(fsp(path)) {
            Ok(bytes) => about_line(&bytes).ok_or_else(|| self.foreign(path)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(GENERAL.to_vec()),
            Err(_) => Err(self.notes_read_failed(path)),
        }
    }

    fn use_chapter(&mut self, name: &[u8]) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        self.need_chapter(name)?;
        let chap = self.load_chapter(name, &self.meta.clone().unwrap_or_default())?;
        if chap.closed.is_some() {
            return Err(deny(&[
                &cat(&[b"chapter ", &self.chapter_label(name), b" is closed."]),
                &self.next(&cat(&[b"reopen chapter ", name])),
            ]));
        }
        if self.shared {
            channel::write_current(&self.root_path, &self.dir, name)
                .map_err(|error| deny(&[error.to_string().as_bytes()]))?;
            self.emit(&self.chapter_view(name, &chap));
            return Ok(());
        }
        let mut batch = Batch::new();
        batch.write(join(&self.dir, b"current.md"), model::current_bytes(name));
        self.commit(&batch)?;
        self.emit(&self.chapter_view(name, &chap));
        self.git();
        Ok(())
    }

    fn start(&mut self) -> R<()> {
        let talk = self.talk_before(false)?;
        self.print_start()?;
        if let Some(talk) = talk {
            self.emit(talk.as_bytes());
        }
        if let Some(id) = save::current_session_id() {
            save::mark_start(&self.root_path, &id);
        }
        Ok(())
    }

    fn shared_not_set_line(&self) -> Vec<u8> {
        let l = &self.loop_name;
        let others = self.loop_file.other_shared_notes(&self.root);
        match others.as_slice() {
            [] => cat(&[
                b"Shared notes: not set; ask the person (",
                l,
                b" navigate shared DIR or ",
                l,
                b" navigate shared --no)\n",
            ]),
            [one] => cat(&[
                b"Shared notes: not set; ask the person (",
                l,
                b" navigate shared ",
                &crate::quote(one.as_bytes(), false),
                b" or ",
                l,
                b" navigate shared --no)\n",
            ]),
            many => {
                let mut list = Vec::new();
                for (i, dir) in many.iter().enumerate() {
                    if i > 0 {
                        list.extend_from_slice(b", ");
                    }
                    list.extend_from_slice(&crate::quote(dir.as_bytes(), false));
                }
                cat(&[
                    b"Shared notes: not set; ask the person (",
                    l,
                    b" navigate shared DIR or ",
                    l,
                    b" navigate shared --no; other projects: ",
                    &list,
                    b")\n",
                ])
            }
        }
    }

    fn print_channel_start(&mut self) -> R<()> {
        let configured = self.loop_file.channel(&self.root);
        let path = match configured {
            ChannelSetting::Path(path) => self.path_of(path.as_bytes()),
            ChannelSetting::Refused | ChannelSetting::Missing => {
                if matches!(configured, ChannelSetting::Missing)
                    && (matches!(
                        self.loop_file.shared_notes(&self.root),
                        SharedNotes::Path(_)
                    ) || !self.loop_file.other_channels(&self.root).is_empty())
                {
                    let others = self.loop_file.other_channels(&self.root);
                    let mut line = cat(&[
                        b"Channel: not set; ask the person (",
                        &self.loop_name,
                        b" navigate channel DIR or ",
                        &self.loop_name,
                        b" navigate channel --no",
                    ]);
                    if !others.is_empty() {
                        line.extend_from_slice(b"; other projects: ");
                        line.extend_from_slice(others.join(", ").as_bytes());
                    }
                    line.extend_from_slice(b")\n");
                    self.emit(&line);
                }
                return Ok(());
            }
        };
        let Some(real) = canonical_allow_missing(&fsp(&path)) else {
            return Ok(());
        };
        let path = path_bytes(&real).into_owned();
        let shown = self.show(&path);
        let listen_always = self.loop_file.navigator_listen(&self.root) == "always";
        let listening = channel::own_listening(&self.root_path);
        let talk_mode = self
            .loop_file
            .navigator_talk(&self.root)
            .unwrap_or("ask")
            .to_string();
        let cruise_paths = crate::engine::CruisePaths::new(&self.root_path);
        let cruise_active = cruise_paths.settings.is_file() && !cruise_paths.end.is_file();
        let loop_name = self.loop_name.clone();
        channel::with_read(&path, &self.root_path, |snapshot| {
            let mut out = cat(&[b"\n--- channel ---\n\nChannel: ", &shown, b"\n"]);
            out.extend_from_slice(b"Writers: ");
            if snapshot.other_writers.is_empty() {
                out.extend_from_slice(b"none");
            } else {
                out.extend_from_slice(snapshot.other_writers.join(", ").as_bytes());
            }
            out.push(b'\n');
            out.extend_from_slice(format!("Not read: {}\n", snapshot.messages.len()).as_bytes());
            out.extend_from_slice(&channel::format_messages(
                &snapshot.messages,
                snapshot.older,
            ));
            out.extend_from_slice(&cat(&[b"Talk: ", talk_mode.as_bytes(), b"\n"]));
            if listening && listen_always {
                out.extend_from_slice(b"Listen: always; a wait runs now, do not start another\n");
            } else if listening {
                out.extend_from_slice(
                    b"Listen: start; a wait runs now, do not ask the person for another\n",
                );
            } else if listen_always {
                let wait_cmd = if cruise_active {
                    b" navigate cruise --wait\n".as_slice()
                } else {
                    b" navigate inbox --wait\n".as_slice()
                };
                out.extend_from_slice(&cat(&[
                    b"Listen: always; start now in the background: ",
                    &loop_name,
                    wait_cmd,
                ]));
            }
            let mut stdout = io::stdout().lock();
            stdout.write_all(&out)?;
            stdout.flush()?;
            Ok((true, ()))
        })
        .map_err(|error| self.channel_failed(error))?;
        Ok(())
    }

    fn print_shared_start(&mut self) -> R<()> {
        if matches!(
            self.loop_file.shared_notes(&self.root),
            SharedNotes::Missing | SharedNotes::Refused
        ) {
            return Ok(());
        }
        if let Some((message, next)) = self.shared_error_lines() {
            let out = cat(&[b"\n--- shared notes ---\n\n", &message, b"\n", &next, b"\n"]);
            self.emit(&out);
            return Ok(());
        }
        let SharedNotes::Path(configured) = self.loop_file.shared_notes(&self.root) else {
            return Ok(());
        };
        let path = path_bytes(
            &canonical_allow_missing(&fsp(&self.path_of(configured.as_bytes())))
                .expect("checked readable"),
        )
        .into_owned();
        let saved = (
            self.dir.clone(),
            self.shown.clone(),
            self.from.clone(),
            self.state,
            self.has_chapters,
            self.chapters.clone(),
            self.meta.clone(),
            self.shared,
            self.quiet,
        );
        self.dir = path.clone();
        self.shown = self.show(&path);
        self.from = b"shared".to_vec();
        self.shared = true;
        self.quiet = true;
        let mut out = cat(&[b"\n--- shared notes ---\n\nNotes: ", &self.shown, b"\n"]);
        let loaded = (|| -> Result<(), String> {
            let scope = Scope::notes(&path, None).map_err(|err| {
                format!(
                    "cannot lock navigator notes at {}: {}.",
                    err.path.display(),
                    err.error
                )
            })?;
            scope.recover_notes(None).map_err(|err| {
                format!(
                    "cannot recover {} (journal {}): {}.",
                    err.failure.path.display(),
                    err.journal.display(),
                    err.failure.error
                )
            })?;
            self.layout(false)
                .map_err(|_| "shared notes could not be read.".to_string())?;
            if self.state == State::Empty {
                return Err("shared notes are not set up.".to_string());
            }
            if self.state != State::Ready {
                return Err("shared notes are not readable.".to_string());
            }
            let meta = self.meta.clone().unwrap_or_default();
            let current = self.shared_current();
            let chap = self
                .load_chapter(&current, &meta)
                .map_err(|_| "shared notes could not be read.".to_string())?;
            if self.has_chapters {
                let display = self.chapter_label(&current);
                out.extend_from_slice(&cat(&[b"Chapter: ", &display, b" (", &chap.about, b")\n"]));
                let lines: Vec<Vec<u8>> = self
                    .chapters
                    .iter()
                    .filter_map(|name| self.shared_chapter_line(name))
                    .collect();
                if !lines.is_empty() {
                    out.extend_from_slice(b"\n--- shared chapters ---\n\n");
                    for line in lines {
                        out.extend_from_slice(&line);
                    }
                }
                out.extend_from_slice(&cat(&[b"\n--- shared index (", &display, b") ---\n\n"]));
            } else {
                out.extend_from_slice(b"\n--- shared index ---\n\n");
            }
            out.extend_from_slice(&self.index_view(&current, &chap));
            if self.has_chapters {
                let display = self.chapter_label(&current);
                out.extend_from_slice(&cat(&[
                    b"\n--- shared open threads (",
                    &display,
                    b") ---\n\n",
                ]));
            } else {
                out.extend_from_slice(b"\n--- shared open threads ---\n\n");
            }
            out.extend_from_slice(&self.threads_view(&current, &chap, None));
            Ok(())
        })();
        match loaded {
            Ok(()) => {
                self.emit(&out);
            }
            Err(message) => {
                out.extend_from_slice(&cat(&[
                    message.as_bytes(),
                    b"\nNext: ",
                    &self.loop_name,
                    b" navigate shared DIR\n",
                ]));
                self.emit(&out);
            }
        }
        (
            self.dir,
            self.shown,
            self.from,
            self.state,
            self.has_chapters,
            self.chapters,
            self.meta,
            self.shared,
            self.quiet,
        ) = saved;
        Ok(())
    }

    fn print_start(&mut self) -> R<()> {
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
            let meta = self.meta.clone().unwrap_or_default();
            chap = Some(self.load_chapter(&cur, &meta)?);
            if self.has_chapters {
                if cur != GENERAL {
                    self.check_summary(&self.dir.clone(), GENERAL)?;
                }
                for name in self.chapters.clone() {
                    if name != cur {
                        let cdir = self.chapter_dir(&name);
                        self.check_summary(&cdir, &name)?;
                    }
                }
            }
        }
        let mut out = cat(&[b"Role:  navigator\nRoot:  ", &self.root, b"\n"]);
        if let Some(model) = self.loop_file.navigator_model() {
            out.extend_from_slice(&cat(&[b"Model: ", model.as_bytes(), b"\n"]));
        }
        out.extend_from_slice(&cat(&[
            b"Commit notes: ",
            self.loop_file.navigator_commit_value().as_bytes(),
            b"\n",
        ]));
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
        if self.state == State::Ready
            && self.loop_file.problems.is_empty()
            && matches!(
                self.loop_file.shared_notes(&self.root),
                SharedNotes::Missing
            )
        {
            out.extend_from_slice(&self.shared_not_set_line());
        }
        if self.state == State::Ready
            && let Some(since) = self.meta.as_ref().and_then(|meta| meta.pause.as_ref())
        {
            out.extend_from_slice(&cat(&[
                b"Paused: since ",
                since.as_bytes(),
                b" (end with ",
                &self.loop_name,
                b" navigate resume)\n",
            ]));
        }
        if self
            .chapters
            .iter()
            .any(|name| name.as_slice() == b"cruise")
        {
            out.extend_from_slice(b"Work contract: chapter cruise\n");
        } else {
            out.extend_from_slice(
                b"Work contract: none; run the interview before the first cruise\n",
            );
        }
        let open_brainstorms = self.brainstorm_open_count();
        if open_brainstorms > 0 {
            out.extend_from_slice(&cat(&[
                b"Brainstorms: ",
                open_brainstorms.to_string().as_bytes(),
                b" open (list: ",
                &self.loop_name,
                b" navigate brainstorm)\n",
            ]));
        }
        self.emit(&out);
        if let Some(chap) = chap {
            if self.has_chapters {
                let mut list = cat(&[
                    b"Chapter: ",
                    &cur,
                    b" (",
                    &chap.about,
                    b")\n\n--- chapters ---\n\n",
                ]);
                let names: Vec<Vec<u8>> = std::iter::once(GENERAL.to_vec())
                    .chain(self.chapters.iter().cloned())
                    .collect();
                for name in names {
                    let (about, closed) = if name == cur {
                        (
                            chap.about.clone(),
                            chap.closed
                                .as_ref()
                                .map(|c| (c.date.clone(), c.summary.clone())),
                        )
                    } else {
                        self.chapter_state(&name)?
                    };
                    let mark: &[u8] = if name == cur { b" (current)" } else { b"" };
                    match closed {
                        Some((date, summary)) => list.extend_from_slice(&cat(&[
                            b"- ",
                            &name,
                            mark,
                            b": closed ",
                            &date,
                            b": ",
                            &summary,
                            b"\n",
                        ])),
                        None => {
                            let count = if name == cur {
                                format!(
                                    "{}",
                                    chap.threads
                                        .values()
                                        .filter(|t| chap.thread_in_force(t))
                                        .count()
                                )
                                .into_bytes()
                            } else {
                                self.thread_total(&name)?
                            };
                            list.extend_from_slice(&cat(&[
                                b"- ",
                                &name,
                                mark,
                                b": ",
                                &about,
                                b" (open threads: ",
                                &count,
                                b")\n",
                            ]));
                        }
                    }
                }
                list.extend_from_slice(&cat(&[
                    b"\n--- index (",
                    &cur,
                    b") ---\n\n",
                    &model::index_bytes(&chap),
                    b"\n--- open threads (",
                    &cur,
                    b") ---\n\n",
                ]));
                self.emit(&list);
                self.emit(&self.threads_view(&cur, &chap, None));
            } else {
                self.emit(&cat(&[
                    b"\n--- index ---\n\n",
                    &model::index_bytes(&chap),
                    b"\n--- open threads ---\n\n",
                ]));
                self.emit(&self.threads_view(GENERAL, &chap, None));
            }
        }
        self.emit(b"\n--- instructions ---\n\n");
        self.emit(&self.render(ROLE.as_bytes()));
        self.emit(b"\n");
        self.print_shared_start()?;
        self.print_channel_start()?;
        if is_dir(&self.dir) {
            self.status_line();
        }
        Ok(())
    }

    fn talk_option(&self, load: bool) -> Option<talk::TalkOption> {
        let setting = || {
            self.loop_file
                .navigator_load_talk(&self.root)
                .and_then(|value| talk::parse_option(value.as_bytes()))
        };
        match self.talk {
            Some(Some(option)) => Some(option),
            Some(None) => Some(setting().unwrap_or(talk::TalkOption::Days(1))),
            None if load => setting(),
            None => None,
        }
    }

    fn commit_command(&mut self) -> R<()> {
        self.need_dir()?;
        self.layout(true)?;
        match commit::run(self) {
            commit::Outcome::Committed(subject) => {
                self.emit(&cat(&[b"Committed: ", &subject, b"\n"]));
            }
            commit::Outcome::Skipped(reason) | commit::Outcome::Failed(reason) => {
                self.emit(&cat(&[b"Not committed: ", &reason, b"\n"]));
            }
            commit::Outcome::Nothing | commit::Outcome::NotRepo => {
                self.emit(b"No changes to commit\n");
            }
        }
        Ok(())
    }

    fn check_summary(&self, cdir: &[u8], cname: &[u8]) -> R<()> {
        let about = join(cdir, b"about.md");
        if (cname != GENERAL || exists(&about))
            && !(plain_file(&about) && read(&about).and_then(|b| model::parse_about(&b)).is_some())
        {
            return Err(self.foreign(&about));
        }
        let (i, o, t) = (
            join(cdir, b"index.md"),
            join(cdir, b"open.md"),
            join(cdir, b"topics"),
        );
        if !(plain_file(&i) && read(&i).and_then(|b| model::parse_index(&b)).is_some()) {
            return Err(self.foreign(&i));
        }
        if !plain_file(&o) {
            return Err(self.foreign(&o));
        }
        if exists(&t) && !plain_dir(&t) {
            return Err(self.foreign(&t));
        }
        Ok(())
    }

    fn chapter_state(&self, name: &[u8]) -> R<ChapterState> {
        let file = join(&self.chapter_dir(name), b"about.md");
        let (about, closed) = if name == GENERAL && !exists(&file) {
            (b"project-wide notes".to_vec(), None)
        } else {
            read(&file)
                .and_then(|bytes| model::parse_about(&bytes))
                .ok_or_else(|| self.foreign(&file))?
        };
        Ok((about, closed.map(|c| (c.date.clone(), c.summary.clone()))))
    }

    fn shared_chapter_line(&self, name: &[u8]) -> Option<Vec<u8>> {
        let dir = self.chapter_dir(name);
        let file = join(&dir, b"about.md");
        match fs::read(fsp(&file)) {
            Ok(bytes) => match model::parse_about(&bytes) {
                Some((about, None)) => Some(cat(&[
                    b"- ",
                    name,
                    b": ",
                    &about,
                    b" (read with ",
                    &self.loop_name,
                    b" navigate show chapter shared:",
                    name,
                    b")\n",
                ])),
                Some((_, Some(_))) => None,
                None => Some(cat(&[
                    b"- ",
                    name,
                    b": the file ",
                    &self.show(&file),
                    b" was not made by blt-loop\n",
                ])),
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound && !is_dir(&dir) => None,
            Err(_) => Some(cat(&[
                b"- ",
                name,
                b": cannot read ",
                &self.show(&file),
                b"\n",
            ])),
        }
    }

    fn thread_total(&self, name: &[u8]) -> R<Vec<u8>> {
        let cdir = self.chapter_dir(name);
        let index = join(&cdir, b"index.md");
        let bytes = read(&index).ok_or_else(|| self.foreign(&index))?;
        let (_, indexed) = model::parse_index(&bytes).ok_or_else(|| self.foreign(&index))?;
        if records(&bytes).first() != Some(&MARK) {
            return Ok(indexed.to_string().into_bytes());
        }
        let chap = self.load_chapter_at(&cdir, name, &self.meta.clone().unwrap_or_default())?;
        Ok(chap
            .threads
            .values()
            .filter(|t| chap.thread_in_force(t))
            .count()
            .to_string()
            .into_bytes())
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

fn find_last(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|w| w == needle)
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    if args
        .first()
        .is_some_and(|arg| arg.as_encoded_bytes() == b"cruise")
    {
        return crate::cruise::run(args, self_path);
    }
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

fn load_nav(
    raw_bytes: &[Vec<u8>],
    self_path: &Path,
    root_path: &Path,
    blt_dir: Option<&[u8]>,
    placing: bool,
) -> R<Nav> {
    let root = path_bytes(root_path).into_owned();
    let loop_name = issue::loop_name(self_path);
    let config = config::read_project(root_path, blt_dir);
    if !config.problems.is_empty() {
        return Err(deny(&[
            &cat(&[&config.shown, b" is not valid:"]),
            &config.problems,
            &cat(&[b"Next: the person runs ", &loop_name, b" config"]),
        ]));
    }
    let path = config::loop_file_path()
        .and_then(|path| real(&path_bytes(&root_path.join(os_from_bytes(&path)))));
    let (settings, loop_file) = match path {
        Some(path) => loop {
            match Scope::loop_file(&path) {
                Ok(scope) => {
                    if matches!(scope.recover_loop().map_err(recovery_failed)?, Setup::Retry) {
                        continue;
                    }
                    let loop_file = config::read_loop_file(root_path, "");
                    if scope.current_dir() {
                        break (Some(scope), loop_file);
                    }
                }
                Err(err) => match Scope::pending_reference(&path) {
                    Ok(None)
                        if !placing && err.error.kind() == std::io::ErrorKind::PermissionDenied =>
                    {
                        break (None, config::read_loop_file(root_path, ""));
                    }
                    _ => return Err(lock_failed(err)),
                },
            }
        },
        None => (None, config::read_loop_file(root_path, "")),
    };
    let mut nav = Nav {
        root,
        root_path: root_path.to_path_buf(),
        scope: None,
        settings,
        blt_dir: blt_dir.map(<[u8]>::to_vec),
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
        meta: None,
        shared: false,
        quiet: false,
        talk: None,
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
    let settings_command = raw_bytes.first().is_some_and(|word| {
        matches!(
            word.as_slice(),
            b"shared" | b"channel" | b"listen" | b"talk"
        )
    });
    let channel_command = raw_bytes
        .first()
        .is_some_and(|word| matches!(word.as_slice(), b"say" | b"inbox" | b"channel"));
    nav.dir = match real(&dir) {
        Some(path) => path,
        None if settings_command || channel_command => canonical_allow_missing(&fsp(&dir))
            .map(|path| path_bytes(&path).into_owned())
            .unwrap_or(dir),
        None => match route_request(raw_bytes) {
            Route::Shared(_) | Route::CrossRefused(_) => canonical_allow_missing(&fsp(&dir))
                .map(|path| path_bytes(&path).into_owned())
                .unwrap_or(dir),
            _ => {
                return Err(deny(&[
                    b"cannot read the notes path.",
                    &cat(&[b"Next: ", &nav.loop_name, b" navigate place DIR"]),
                ]));
            }
        },
    };
    Ok(nav)
}

fn navigate(args: &[OsString], self_path: &Path) -> R<()> {
    let input: Vec<Vec<u8>> = args.iter().map(|a| a.as_encoded_bytes().to_vec()).collect();
    let mut raw_bytes: Vec<Vec<u8>> = Vec::new();
    let mut talk_value = None;
    let mut words = input.iter().peekable();
    while let Some(word) = words.next() {
        let here = raw_bytes.first().is_none_or(|first| first == b"load");
        if word != b"--talk" || !here {
            raw_bytes.push(word.clone());
            continue;
        }
        if talk_value.is_some() {
            return Err(deny(&[b"--talk is given two times.", USAGE]));
        }
        let value = words.next_if(|next| !next.starts_with(b"--"));
        talk_value = Some(match value {
            Some(value) => Some(talk::parse_option(value).ok_or_else(|| {
                deny(&[
                    &cat(&[
                        b"unknown --talk value ",
                        value,
                        b"; use Nd (N 1 or more) or all.",
                    ]),
                    USAGE,
                ])
            })?),
            None => None,
        });
    }
    if talk_value.is_some() && raw_bytes.first().is_some_and(|first| first != b"load") {
        return Err(deny(&[
            b"--talk works only with navigate and navigate load.",
            USAGE,
        ]));
    }
    if talk_value.is_some() && raw_bytes.iter().any(|word| word == b"--list") {
        return Err(deny(&[
            b"--talk does not work with navigate load --list.",
            USAGE,
        ]));
    }
    let here = issue::working_dir_and_tools()?;
    let (root_path, blt_dir) = issue::locate(&here)?;
    if let Some((first, rest)) = raw_bytes.split_first()
        && matches!(
            first.as_slice(),
            b"shared" | b"channel" | b"listen" | b"talk"
        )
    {
        let rest: Vec<&[u8]> = rest.iter().map(Vec::as_slice).collect();
        loop {
            let mut nav = load_nav(&raw_bytes, self_path, &root_path, blt_dir.as_deref(), false)?;
            let setup = if first == b"shared" {
                nav.shared(&rest)?
            } else if first == b"channel" {
                nav.channel(&rest)?
            } else if first == b"listen" {
                nav.listen(&rest)?
            } else {
                nav.talk(&rest)?
            };
            match setup {
                Setup::Done => return Ok(()),
                Setup::Retry => continue,
            }
        }
    }
    if let [first, arg] = raw_bytes.as_slice()
        && first == b"place"
    {
        loop {
            let mut nav = load_nav(&raw_bytes, self_path, &root_path, blt_dir.as_deref(), true)?;
            nav.shown = nav.show(&nav.dir);
            match nav.place(arg)? {
                Setup::Done => return Ok(()),
                Setup::Retry => continue,
            }
        }
    }
    let mut nav = load_nav(&raw_bytes, self_path, &root_path, blt_dir.as_deref(), false)?;
    nav.talk = talk_value;
    let channel_command = raw_bytes
        .first()
        .is_some_and(|word| matches!(word.as_slice(), b"say" | b"inbox"));
    let route = route_request(&raw_bytes);
    let mut routed = raw_bytes.clone();
    let cross_topic = match &route {
        Route::CrossTopic {
            from,
            to,
            from_shared,
            to_shared,
        } => {
            nav.shared_setting()?;
            Some((from.clone(), to.clone(), *from_shared, *to_shared))
        }
        _ => None,
    };
    let cross_chapter = match &route {
        Route::CrossChapter {
            from,
            to,
            from_shared,
            to_shared,
        } => {
            nav.shared_setting()?;
            Some((from.clone(), to.clone(), *from_shared, *to_shared))
        }
        _ => None,
    };
    match route {
        Route::CrossRefused(message) => {
            nav.shared_setting()?;
            return Err(deny(&[message]));
        }
        Route::Shared(next_args) => {
            let path = nav.shared_setting()?;
            nav.scope = None;
            nav.dir = path;
            nav.from = b"shared".to_vec();
            nav.shared = true;
            routed = next_args;
        }
        _ => {}
    }
    let bytes: Vec<&[u8]> = routed.iter().map(Vec::as_slice).collect();
    nav.shown = nav.show(&nav.dir);
    const BLOCKED: &[&[u8]] = &[
        b"make", b"chapter", b"use", b"topic", b"decide", b"open", b"done", b"move", b"rename",
        b"close", b"reopen",
    ];
    let is_cross = cross_topic.is_some() || cross_chapter.is_some();
    nav.settings = None;
    if !channel_command && !is_cross {
        let scope = Scope::notes(&nav.dir, None).map_err(lock_failed)?;
        scope.recover_notes(None).map_err(recovery_failed)?;
        nav.scope = Some(scope);
        if !nav.shared
            && let Some((&first, _)) = bytes.split_first()
            && BLOCKED.contains(&first)
        {
            nav.check_pause(&nav.dir)?;
        }
    }
    if let Some((from, to, from_shared, to_shared)) = cross_topic {
        return nav.move_cross_topic(&from, &to, from_shared, to_shared);
    }
    if let Some((from, to, from_shared, to_shared)) = cross_chapter {
        return nav.move_cross_chapter(&from, &to, from_shared, to_shared);
    }
    let usage = || Err(deny(&[USAGE]));
    let Some((&first, rest)) = bytes.split_first() else {
        return nav.start();
    };
    if !first.is_empty() && !crate::help::navigate_command(first) {
        return Err(deny(&[
            &cat(&[b"unknown navigator command: ", first]),
            USAGE,
        ]));
    }
    let joined = |items: &[&[u8]]| items.join(&b" "[..]);
    match first {
        b"" => usage(),
        b"make" if rest.is_empty() => nav.make(),
        b"say" => nav.say(rest),
        b"inbox" => nav.inbox(rest),
        b"commit" if rest.is_empty() => nav.commit_command(),
        b"chapter" if rest.len() >= 2 => nav.chapter(rest[0], &joined(&rest[1..])),
        b"use" if rest.len() == 1 => nav.use_chapter(rest[0]),
        b"topic" if !rest.is_empty() => {
            nav.topic(rest[0], (rest.len() > 1).then(|| joined(&rest[1..])))
        }
        b"decide" if rest.len() >= 2 => {
            let mut words: Vec<&[u8]> = Vec::new();
            let mut replaces = None;
            let mut literal = false;
            let mut i = 0;
            let args = &rest[1..];
            while i < args.len() {
                let tok = args[i];
                if !literal && tok == b"--" {
                    literal = true;
                    i += 1;
                    continue;
                }
                if !literal && tok == b"--replaces" {
                    if i + 2 != args.len() {
                        return usage();
                    }
                    replaces = Some(positive(args[i + 1])?);
                    i += 2;
                    continue;
                }
                words.push(tok);
                i += 1;
            }
            nav.decide(rest[0], &joined(&words), replaces)
        }
        b"open" if rest.len() >= 2 => nav.open_thread(rest[0], &joined(&rest[1..])),
        b"done" if rest.len() == 1 => nav.done(rest[0]),
        b"brainstorm" => match rest {
            [] => nav.brainstorm_list(false),
            [b"--history"] => nav.brainstorm_list(true),
            [topic, b"--save"] => nav.brainstorm_save(topic),
            [_, b"--history"] => usage(),
            [topic] if *topic != b"--save" && *topic != b"--history" => nav.brainstorm_start(topic),
            _ => usage(),
        },
        b"show" if matches!(rest, [b"chapter", name] if *name != b"--history") => {
            nav.show_chapter(rest[1], false)
        }
        b"show" if matches!(rest, [b"chapter", _, b"--history"]) => nav.show_chapter(rest[1], true),
        b"show" if matches!(rest, [b"brainstorm", topic] if *topic != b"--history") => {
            nav.brainstorm_show(rest[1], None)
        }
        b"show" if matches!(rest, [b"brainstorm", topic, date] if *topic != b"--history" && *date != b"--history") => {
            nav.brainstorm_show(rest[1], Some(rest[2]))
        }
        b"show" if matches!(rest, [_, b"--history"]) => nav.show_topic(rest[0], true),
        b"show" if rest.len() == 1 => nav.show_topic(rest[0], false),
        b"find" => {
            let rest = if !nav.shared
                && rest.first().is_some_and(|word| *word == b"--")
                && joined(&rest[1..]).starts_with(b"shared:")
            {
                &rest[1..]
            } else {
                rest
            };
            let (text, full) = match rest.split_last() {
                Some((last, text)) if *last == b"--full" => (joined(text), true),
                _ => (joined(rest), false),
            };
            nav.find(&text, full)
        }
        b"close" => match rest {
            [b"brainstorm", raw, ..] => nav.brainstorm_close(raw, &joined(&rest[2..])),
            [b"chapter", name, ..] => nav.close(Target::Chapter(name), Some(joined(&rest[2..]))),
            [b"topic", raw, ..] => nav.close(Target::Topic(raw), Some(joined(&rest[2..]))),
            [b"decision", raw, n] if rest.len() == 3 => {
                nav.close(Target::Decision(raw, positive(n)?), None)
            }
            [b"thread", raw, ..] => nav.close(
                Target::Thread(raw),
                (rest.len() > 2).then(|| joined(&rest[2..])),
            ),
            _ => usage(),
        },
        b"reopen" => match rest {
            [b"brainstorm", raw] => nav.brainstorm_reopen(raw, None),
            [b"brainstorm", raw, date] => nav.brainstorm_reopen(raw, Some(date)),
            _ => nav.reopen(target(rest)?),
        },
        b"remove" => match rest {
            [b"brainstorm", raw] => nav.brainstorm_remove(raw, None),
            [b"brainstorm", raw, date] => nav.brainstorm_remove(raw, Some(date)),
            _ => nav.remove(target(rest)?),
        },
        b"rename" => match rest {
            [b"chapter", old, new] if rest.len() == 3 => nav.rename_chapter(old, new),
            [b"topic", raw, new] if rest.len() == 3 => nav.rename_topic(raw, new),
            _ => usage(),
        },
        b"move" if matches!(rest, [b"chapter", _, _]) => nav.move_chapter(rest[1], rest[2]),
        b"move" if matches!(rest, [b"decision", _, _, _]) => {
            nav.move_decision(rest[1], positive(rest[2])?, rest[3])
        }
        b"move" if matches!(rest, [b"thread", _, _]) => nav.move_thread(rest[1], rest[2]),
        b"move" if matches!(rest, [from, _] if *from != b"thread" && *from != b"decision") => {
            nav.move_topic(rest[0], rest[1])
        }
        b"pause" if rest.is_empty() => nav.pause(),
        b"resume" if rest.is_empty() => nav.resume(),
        b"save" if rest.is_empty() => nav.save_state(None),
        b"save" => {
            let instruction = joined(rest);
            nav.save_state(Some(&instruction))
        }
        b"load" => match rest {
            [] => nav.load_state(None),
            [b"--list"] => nav.load_list(),
            [arg] => nav.load_state(Some(arg)),
            _ => usage(),
        },
        b"make" | b"place" | b"commit" | b"chapter" | b"use" | b"topic" | b"decide" | b"open"
        | b"done" | b"show" | b"move" | b"pause" | b"resume" => usage(),
        _ => Err(deny(&[
            &cat(&[b"unknown navigator command: ", first]),
            USAGE,
        ])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn must_scope(result: Result<Scope, AtPath>) -> Scope {
        match result {
            Ok(scope) => scope,
            Err(_) => panic!("scope could not be opened"),
        }
    }

    fn test_nav(root: &Path, loop_path: &Path, settings: Scope, dir: &Path) -> Nav {
        Nav {
            root: path_bytes(root).into_owned(),
            root_path: root.to_owned(),
            scope: None,
            settings: Some(settings),
            blt_dir: None,
            self_path: root.join("blt-loop"),
            loop_name: b"blt-loop".to_vec(),
            config: ProjectConfig {
                shown: Vec::new(),
                mode: None,
                problems: Vec::new(),
                values: Vec::new(),
            },
            loop_file: LoopFile {
                path: path_bytes(loop_path).into_owned(),
                present: false,
                problems: Vec::new(),
                value: None,
                raw: None,
            },
            dir: path_bytes(dir).into_owned(),
            shown: path_bytes(dir).into_owned(),
            from: Vec::new(),
            state: State::Missing,
            has_chapters: false,
            chapters: Vec::new(),
            meta: None,
            shared: false,
            quiet: false,
            talk: None,
        }
    }

    #[test]
    fn shared_retries_when_settings_are_stale_before_notes_lock() {
        let test_dir = issue::TestDir::new("navigator-shared-stale-settings");
        let root = test_dir.0.join("project");
        let settings_dir = test_dir.0.join("settings");
        let shared_dir = test_dir.0.join("shared");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&settings_dir).unwrap();
        fs::create_dir(&shared_dir).unwrap();
        let loop_path = settings_dir.join("loop.json");
        let settings = must_scope(Scope::loop_file(&path_bytes(&loop_path)));
        fs::remove_dir(&settings_dir).unwrap();
        fs::create_dir(&settings_dir).unwrap();

        let mut nav = test_nav(&root, &loop_path, settings, &root);
        let shared = path_bytes(&shared_dir).into_owned();
        assert!(matches!(nav.shared(&[&shared]), Ok(Setup::Retry)));
    }

    #[test]
    fn place_retries_when_settings_are_stale_before_source_lock() {
        let test_dir = issue::TestDir::new("navigator-place-stale-source-lock");
        let root = test_dir.0.join("project");
        let settings_dir = test_dir.0.join("settings");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&settings_dir).unwrap();
        let loop_path = settings_dir.join("loop.json");
        let settings = must_scope(Scope::loop_file(&path_bytes(&loop_path)));
        fs::remove_dir(&settings_dir).unwrap();
        fs::create_dir(&settings_dir).unwrap();

        let mut nav = test_nav(&root, &loop_path, settings, &root);
        assert!(matches!(nav.place(b"destination"), Ok(Setup::Retry)));
    }

    #[test]
    fn place_retries_when_settings_are_stale_before_destination_lock() {
        let test_dir = issue::TestDir::new("navigator-place-stale-settings");
        let root = test_dir.0.join("project");
        let settings_dir = test_dir.0.join("settings");
        let destination = test_dir.0.join("destination");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&settings_dir).unwrap();
        fs::create_dir(&destination).unwrap();
        let loop_path = settings_dir.join("loop.json");
        let settings = must_scope(Scope::loop_file(&path_bytes(&loop_path)));
        batch::set_scope_test_hook(move |event, dir| {
            if event == batch::ScopeEvent::BeforePlace && dir == settings_dir {
                fs::remove_dir(dir).unwrap();
                fs::create_dir(dir).unwrap();
            }
        });

        let mut nav = test_nav(&root, &loop_path, settings, &root);
        let destination = path_bytes(&destination).into_owned();
        assert!(matches!(nav.place(&destination), Ok(Setup::Retry)));
    }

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
        let chap = Chapter {
            dir: b"/n".to_vec(),
            name: GENERAL.to_vec(),
            about: b"x".to_vec(),
            closed: None,
            topics: Default::default(),
            threads: Default::default(),
            has_history: false,
        };
        let none = model::index_bytes(&chap);
        assert_eq!(model::parse_index(&none), Some((Vec::new(), 0)));
        let mut extra = none.clone();
        extra.extend_from_slice(b"x\n");
        assert_eq!(model::parse_index(&extra), None);
    }

    #[test]
    fn thread_rows_parse_their_parts() {
        let mut chap = Chapter {
            dir: b"/n".to_vec(),
            name: GENERAL.to_vec(),
            about: b"x".to_vec(),
            closed: None,
            topics: Default::default(),
            threads: Default::default(),
            has_history: false,
        };
        chap.threads.insert(
            1,
            model::Thread {
                number: 1,
                date: b"2026-01-01".to_vec(),
                topic: b"api".to_vec(),
                text: b"x".to_vec(),
                closed: None,
                result: None,
                moved_to: None,
                orphan: false,
            },
        );
        let bytes = model::open_bytes(&chap);
        assert_eq!(
            bytes,
            cat(&[
                model::MARK2,
                b"\n# Open threads\n\n- [ ] T1 2026-01-01 api: x\n"
            ])
        );
        let parsed = model::parse_open(&bytes).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].number, 1);
    }
}

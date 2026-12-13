use crate::commits::CommitNames;
use crate::recipe::{Kind, Rule, Target};
use crate::sandbox::{Entry, Sandbox};
use std::collections::BTreeMap;
use std::path::Path;

pub struct Roots(Vec<(Vec<u8>, &'static str)>);

fn spellings(path: &Path) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut add = |spelling: &str| {
        for form in [
            spelling.to_string(),
            spelling.replace('/', "\\"),
            spelling.replace('\\', "/"),
        ] {
            let bytes = form.into_bytes();
            if !out.contains(&bytes) {
                out.push(bytes);
            }
        }
    };
    add(&path.to_string_lossy());
    #[cfg(windows)]
    if let Ok(canonical) = std::fs::canonicalize(path) {
        let text = canonical.to_string_lossy().replace('\\', "/");
        let plain = match text.strip_prefix("//?/UNC/") {
            Some(rest) => format!("//{rest}"),
            None => text.strip_prefix("//?/").unwrap_or(&text).to_string(),
        };
        add(&text);
        add(&plain);
    }
    out
}

pub fn roots(sand: &Sandbox) -> Roots {
    let mut list = Vec::new();
    for (path, token) in [
        (sand.tmp.as_path(), "<tmp>"),
        (sand.home.as_path(), "<home>"),
        (sand.root.as_path(), "<case>"),
        (sand.parent.path(), "<base>"),
    ] {
        for spelling in spellings(path) {
            list.push((spelling, token));
        }
    }
    list.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
    Roots(list)
}

fn path_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'~')
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from > hay.len() {
        return None;
    }
    hay[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| from + i)
}

fn find_bounded(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    while let Some(i) = find(hay, needle, at) {
        let left_ok = i == 0 || !path_byte(hay[i - 1]);
        let end = i + needle.len();
        let right_ok = end == hay.len() || !path_byte(hay[end]);
        if left_ok && right_ok {
            return Some(i);
        }
        at = i + 1;
    }
    None
}

pub fn replace_roots(buf: &[u8], roots: &Roots) -> Vec<u8> {
    let mut out = buf.to_vec();
    for (pattern, token) in &roots.0 {
        let mut next = Vec::with_capacity(out.len());
        let mut pos = 0;
        while let Some(i) = find_bounded(&out, pattern, pos) {
            next.extend_from_slice(&out[pos..i]);
            next.extend_from_slice(token.as_bytes());
            pos = i + pattern.len();
        }
        next.extend_from_slice(&out[pos..]);
        out = next;
    }
    out
}

fn hex(bytes: &[u8], lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&bytes.len())
        && bytes
            .iter()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn digits(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(|b| b.is_ascii_digit())
}

fn fixed(bytes: &[u8], parts: &[(usize, u8)]) -> bool {
    let mut at = 0;
    for &(n, sep) in parts {
        if bytes.len() < at + n || !digits(&bytes[at..at + n]) {
            return false;
        }
        at += n;
        if sep != 0 {
            if bytes.len() <= at || bytes[at] != sep {
                return false;
            }
            at += 1;
        }
    }
    at == bytes.len()
}

fn version(bytes: &[u8]) -> bool {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => return false,
    };
    let (head, build) = match text.split_once('+') {
        Some((head, build)) => (head, Some(build)),
        None => (text, None),
    };
    let (core, pre) = match head.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (head, None),
    };
    let nums: Vec<&str> = core.split('.').collect();
    if nums.len() != 3 || !nums.iter().all(|n| digits(n.as_bytes())) {
        return false;
    }
    let ok_ident = |part: &str| {
        !part.is_empty()
            && part
                .split('.')
                .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    };
    pre.is_none_or(ok_ident) && build.is_none_or(ok_ident)
}

fn duration(bytes: &[u8]) -> bool {
    let mut at = 0;
    let mut last = 4u8;
    let mut any = false;
    while at < bytes.len() {
        let start = at;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
        }
        if at == start || at == bytes.len() {
            return false;
        }
        let rank = match bytes[at] {
            b'h' => 3,
            b'm' => 2,
            b's' => 1,
            _ => return false,
        };
        if rank >= last {
            return false;
        }
        last = rank;
        any = true;
        at += 1;
    }
    any
}

pub fn valid(kind: Kind, bytes: &[u8]) -> bool {
    match kind {
        Kind::Commit => hex(bytes, 4, 64),
        Kind::Iso => fixed(
            bytes,
            &[
                (4, b'-'),
                (2, b'-'),
                (2, b'T'),
                (2, b':'),
                (2, b':'),
                (2, b'Z'),
            ],
        ),
        Kind::Utc => {
            bytes.len() == 23
                && fixed(
                    &bytes[..19],
                    &[
                        (4, b'-'),
                        (2, b'-'),
                        (2, b' '),
                        (2, b':'),
                        (2, b':'),
                        (2, 0),
                    ],
                )
                && &bytes[19..] == b" UTC"
        }
        Kind::Duration => duration(bytes),
        Kind::Tokens | Kind::Pid => digits(bytes),
        Kind::Claim => hex(bytes, 32, 32),
        Kind::Uuid => {
            bytes.len() == 36
                && bytes.iter().enumerate().all(|(i, b)| {
                    if [8, 13, 18, 23].contains(&i) {
                        *b == b'-'
                    } else {
                        b.is_ascii_hexdigit() && !b.is_ascii_uppercase()
                    }
                })
        }
        Kind::Temp => {
            !bytes.is_empty()
                && bytes[0].is_ascii_alphanumeric()
                && bytes
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(*b, b'.' | b'_' | b'-'))
        }
        Kind::Version => version(bytes),
        Kind::Day => fixed(bytes, &[(4, b'-'), (2, b'-'), (2, 0)]),
    }
}

fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn days_now() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs.div_euclid(86_400)
}

fn today_days(buf: &[u8], days: &[i64]) -> (Vec<u8>, usize) {
    let wanted: Vec<String> = days.iter().map(|d| civil(*d)).collect();
    let mut out = Vec::with_capacity(buf.len());
    let mut count = 0;
    let mut at = 0;
    while at < buf.len() {
        let hit = (at + 10 <= buf.len())
            && (at == 0 || !buf[at - 1].is_ascii_digit())
            && (at + 10 == buf.len() || !buf[at + 10].is_ascii_digit())
            && wanted.iter().any(|w| w.as_bytes() == &buf[at..at + 10]);
        if hit {
            out.extend_from_slice(b"<day>");
            count += 1;
            at += 10;
        } else {
            out.push(buf[at]);
            at += 1;
        }
    }
    (out, count)
}

fn token(
    kind: Kind,
    name: Option<&str>,
    value: &[u8],
    names: &CommitNames,
) -> Result<Vec<u8>, String> {
    match kind {
        Kind::Commit => {
            let id =
                std::str::from_utf8(value).map_err(|_| "commit id is not UTF-8".to_string())?;
            let name = names.token(id)?;
            Ok(format!("<commit:{name}>").into_bytes())
        }
        Kind::Temp => Ok(match name {
            Some(name) => format!("<temp:{name}>").into_bytes(),
            None => b"<temp>".to_vec(),
        }),
        other => Ok(format!("<{}>", other.name()).into_bytes()),
    }
}

fn apply(
    buf: &[u8],
    rule: &Rule,
    names: &CommitNames,
    days: &[i64],
    ctx: &str,
) -> Result<Vec<u8>, String> {
    if rule.kind == Kind::Day && rule.before.is_empty() && rule.after.is_empty() {
        let (out, count) = today_days(buf, days);
        if count == 0 {
            return Err(format!("{ctx}: rule day found no date of the call"));
        }
        return Ok(out);
    }
    let mut out = Vec::with_capacity(buf.len());
    let mut pos = 0usize;
    let mut count = 0usize;
    loop {
        let start = if rule.before.is_empty() {
            if pos == 0 {
                0
            } else {
                break;
            }
        } else {
            match find(buf, &rule.before, pos) {
                Some(i) => i + rule.before.len(),
                None => break,
            }
        };
        let end = if rule.after.is_empty() {
            buf.len()
        } else {
            match find(buf, &rule.after, start) {
                Some(i) => i,
                None => {
                    return Err(format!(
                        "{ctx}: rule {} has before but no after",
                        rule.kind.name()
                    ));
                }
            }
        };
        let value = &buf[start..end];
        if !valid(rule.kind, value) {
            return Err(format!(
                "{ctx}: rule {} value is not a {}: {:?}",
                rule.kind.name(),
                rule.kind.name(),
                String::from_utf8_lossy(value)
            ));
        }
        out.extend_from_slice(&buf[pos..start]);
        out.extend_from_slice(
            &token(rule.kind, rule.name.as_deref(), value, names)
                .map_err(|e| format!("{ctx}: rule {}: {e}", rule.kind.name()))?,
        );
        count += 1;
        pos = end;
    }
    out.extend_from_slice(&buf[pos..]);
    if count == 0 {
        return Err(format!("{ctx}: rule {} anchor not found", rule.kind.name()));
    }
    Ok(out)
}

fn entry_bytes<'a>(entry: &'a Option<Entry>, ctx: &str) -> Result<&'a [u8], String> {
    match entry {
        Some(Entry::File(bytes)) | Some(Entry::Link(bytes)) => Ok(bytes),
        Some(Entry::Dir) => Err(format!("{ctx}: rule target is a directory")),
        None => Err(format!("{ctx}: rule target is a deleted file")),
    }
}

fn entry_bytes_mut<'a>(entry: &'a mut Option<Entry>, ctx: &str) -> Result<&'a mut Vec<u8>, String> {
    match entry {
        Some(Entry::File(bytes)) | Some(Entry::Link(bytes)) => Ok(bytes),
        Some(Entry::Dir) => Err(format!("{ctx}: rule target is a directory")),
        None => Err(format!("{ctx}: rule target is a deleted file")),
    }
}

pub struct CallOut {
    pub status: i64,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub files: BTreeMap<String, Option<Entry>>,
    pub days: Vec<i64>,
}

pub fn git_rebase_stderr(stderr: &[u8]) -> Vec<u8> {
    let stderr = stderr
        .strip_prefix(b"Rebasing (1/1)\r")
        .or_else(|| stderr.strip_prefix(b"Rebasing (1/1)\n"))
        .unwrap_or(stderr);
    let stderr = if let Some(rest) = stderr.strip_prefix(b"\r\x1b[K") {
        rest
    } else if let Some(rest) = stderr.strip_prefix(b"\r") {
        let n = rest.iter().take_while(|byte| **byte == b' ').count();
        rest[n..].strip_prefix(b"\r").unwrap_or(stderr)
    } else {
        stderr
    };
    let mut out = Vec::with_capacity(stderr.len());
    for line in stderr.split_inclusive(|byte| *byte == b'\n') {
        if line.starts_with(b"hint: Disable this message with \"git config ") {
            continue;
        }
        let commit = [b"Could not apply ".as_slice(), b"error: could not apply "]
            .into_iter()
            .find_map(|prefix| {
                let rest = line.strip_prefix(prefix)?;
                let n = find(rest, b"... # ", 0)?;
                hex(&rest[..n], 4, 40).then_some(prefix.len() + n)
            });
        if let Some(n) = commit {
            out.extend_from_slice(&line[..n]);
            out.extend_from_slice(b"... ");
            out.extend_from_slice(&line[n + b"... # ".len()..]);
        } else {
            out.extend_from_slice(line);
        }
    }
    out
}

pub fn normalize(
    out: &mut CallOut,
    rules: &[Rule],
    names: &CommitNames,
    roots: &Roots,
    ctx: &str,
) -> Result<(), String> {
    out.stdout = replace_roots(&out.stdout, roots);
    out.stderr = replace_roots(&out.stderr, roots);
    let mut files = BTreeMap::new();
    for (key, mut entry) in std::mem::take(&mut out.files) {
        if let Ok(bytes) = entry_bytes_mut(&mut entry, ctx) {
            *bytes = replace_roots(bytes, roots);
        }
        let key = String::from_utf8(replace_roots(key.as_bytes(), roots))
            .map_err(|_| format!("{ctx}: root rewrite made non-UTF-8 key"))?;
        if files.insert(key.clone(), entry).is_some() {
            return Err(format!("{ctx}: root rewrite collision on {key:?}"));
        }
    }
    out.files = files;
    for (i, rule) in rules.iter().enumerate() {
        let at = format!("{ctx} normalize[{i}]");
        match &rule.target {
            Target::Stdout => out.stdout = apply(&out.stdout, rule, names, &out.days, &at)?,
            Target::Stderr => out.stderr = apply(&out.stderr, rule, names, &out.days, &at)?,
            Target::File(path) => {
                let Some(entry) = out.files.get_mut(path) else {
                    return Err(format!("{at}: file {path:?} is not in the delta"));
                };
                let bytes = apply(entry_bytes(entry, &at)?, rule, names, &out.days, &at)?;
                *entry_bytes_mut(entry, &at)? = bytes;
            }
            Target::Paths => {
                let mut next: BTreeMap<String, Option<Entry>> = BTreeMap::new();
                let mut count = 0usize;
                for (key, entry) in std::mem::take(&mut out.files) {
                    let skipped = rule
                        .unless
                        .as_deref()
                        .is_some_and(|pat| find(key.as_bytes(), pat, 0).is_some());
                    let touched = !skipped
                        && (rule.before.is_empty()
                            || find(key.as_bytes(), &rule.before, 0).is_some());
                    let new_key = if touched {
                        count += 1;
                        let adjusted;
                        let rule = if rule.after == b"/"
                            && let Some(pos) = find(key.as_bytes(), &rule.before, 0)
                            && !key.as_bytes()[pos + rule.before.len()..].contains(&b'/')
                        {
                            adjusted = Rule {
                                target: Target::Paths,
                                before: rule.before.clone(),
                                after: Vec::new(),
                                unless: None,
                                kind: rule.kind,
                                name: rule.name.clone(),
                            };
                            &adjusted
                        } else {
                            rule
                        };
                        String::from_utf8(apply(key.as_bytes(), rule, names, &out.days, &at)?)
                            .map_err(|_| format!("{at}: path rule made non-UTF-8 key"))?
                    } else {
                        key
                    };
                    if next.insert(new_key.clone(), entry).is_some() {
                        return Err(format!("{at}: path rule collision on {new_key:?}"));
                    }
                }
                if count == 0 {
                    return Err(format!(
                        "{at}: path rule {} matched no key",
                        rule.kind.name()
                    ));
                }
                out.files = next;
            }
        }
    }
    Ok(())
}

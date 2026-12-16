use crate::{on_path, os_from_bytes, path_bytes, quote};
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct Issue {
    pub id: String,
    pub key: String,
    pub status: String,
    #[allow(dead_code)]
    pub title: String,
    pub assignee: String,
    pub deferred: String,
    pub docs: String,
    pub notes: String,
    pub depends_on: Vec<String>,
    #[allow(dead_code)]
    pub history: String,
    pub rounds: i64,
    #[allow(dead_code)]
    pub reopen_rounds: i64,
    pub created_at: Option<String>,
    pub root: PathBuf,
    pub blt_dir: Option<Vec<u8>>,
}

impl Issue {
    pub fn docs_path(&self) -> PathBuf {
        self.root.join(&self.docs)
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.docs_path().join(rel)
    }

    pub fn sessions(&self) -> Vec<Value> {
        let Ok(text) = fs::read(self.path("sessions.jsonl")) else {
            return Vec::new();
        };
        crate::text::lines(&text)
            .filter_map(|line| serde_json::from_str::<Value>(&String::from_utf8_lossy(line)).ok())
            .filter(|v| v.is_object())
            .collect()
    }
}

fn deny(message: &[u8], next: Option<&[u8]>) -> u8 {
    let mut err = io::stderr().lock();
    let _ = err.write_all(b"blt-loop: ");
    let _ = err.write_all(message);
    let _ = err.write_all(b"\n");
    if let Some(next) = next {
        let _ = err.write_all(b"Next: ");
        let _ = err.write_all(next);
        let _ = err.write_all(b"\n");
    }
    2
}

fn deny_str(message: &str, next: Option<Vec<u8>>) -> u8 {
    deny(message.as_bytes(), next.as_deref())
}

pub fn command(tool: &str, cwd: &Path) -> io::Result<Command> {
    let exe = on_path(tool, Some(cwd))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{tool} not on PATH")))?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(crate::paths::plain(cwd).as_ref());
    Ok(cmd)
}

fn git_output<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    stderr: Stdio,
) -> Option<std::process::Output> {
    command("git", cwd)
        .ok()?
        .args(args)
        .stderr(stderr)
        .output()
        .ok()
}

pub(crate) fn git_run<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> Option<std::process::Output> {
    git_output(cwd, args, Stdio::null())
}

pub(crate) fn git_stdout<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> Option<Vec<u8>> {
    let out = git_run(cwd, args)?;
    out.status.success().then_some(out.stdout)
}

fn git_stdout_inherit<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> Option<Vec<u8>> {
    let out = git_output(cwd, args, Stdio::inherit())?;
    out.status.success().then_some(out.stdout)
}

pub(crate) fn strip_git_terminator(data: &[u8]) -> &[u8] {
    data.strip_suffix(b"\n").unwrap_or(data)
}

pub(crate) fn worktree_main(cwd: &Path) -> Option<(PathBuf, bool)> {
    let args = ["worktree", "list", "--porcelain", "-z"];
    let out = git_output(cwd, &args, Stdio::piped())?;
    let (list, separator) = if out.status.code() == Some(129) {
        (git_stdout_inherit(cwd, &args[..3])?, b'\n')
    } else {
        let _ = io::stderr().write_all(&out.stderr);
        if !out.status.success() {
            return None;
        }
        (out.stdout, 0)
    };
    let mut fields = list.split(|b| *b == separator);
    let first = fields.next()?.strip_prefix(b"worktree ")?;
    let bare = fields.next() == Some(b"bare");
    Some((PathBuf::from(os_from_bytes(first)), bare))
}

fn absolute(path: &Path) -> Option<PathBuf> {
    crate::paths::canonical(path).ok()
}

fn find_registry(dir: &Path, stop: Option<&Path>) -> Option<PathBuf> {
    let mut dir = dir.to_path_buf();
    loop {
        if dir.join(".blt").is_dir() {
            return Some(dir);
        }
        if dir == Path::new("/") {
            return None;
        }
        if Some(dir.as_path()) == stop {
            return None;
        }
        dir = dir.parent()?.to_path_buf();
    }
}

pub fn locate(here: &Path) -> Result<(PathBuf, Option<Vec<u8>>), u8> {
    locate_with_worktree_list(here, worktree_main)
}

pub(crate) fn locate_with_worktree_list(
    here: &Path,
    worktree_list: fn(&Path) -> Option<(PathBuf, bool)>,
) -> Result<(PathBuf, Option<Vec<u8>>), u8> {
    let mut code = PathBuf::new();
    let mut main = PathBuf::new();
    let mut linked = false;
    let top = git_stdout(
        here,
        &[OsStr::new("rev-parse"), OsStr::new("--show-toplevel")],
    );
    let top = top.as_deref().map(strip_git_terminator);
    if let Some(top) = top.filter(|top| !top.is_empty()) {
        if let Some(canonical) = absolute(&PathBuf::from(os_from_bytes(top))) {
            code = canonical;
        }
        let _ = git_stdout_inherit(
            here,
            &[
                OsStr::new("symbolic-ref"),
                OsStr::new("-q"),
                OsStr::new("--short"),
                OsStr::new("HEAD"),
            ],
        );
        let git_dir = git_stdout_inherit(here, &[OsStr::new("rev-parse"), OsStr::new("--git-dir")]);
        let git_dir = git_dir
            .as_deref()
            .map(strip_git_terminator)
            .and_then(|rel| absolute(&here.join(os_from_bytes(rel))));
        let common = git_stdout_inherit(
            here,
            &[OsStr::new("rev-parse"), OsStr::new("--git-common-dir")],
        );
        let common = common
            .as_deref()
            .map(strip_git_terminator)
            .and_then(|rel| absolute(&here.join(os_from_bytes(rel))));
        if env::var_os("BLT_DIR").is_none_or(|v| v.is_empty()) && git_dir != common {
            let (first, bare) = worktree_list(here).unwrap_or_default();
            if bare {
                let mut msg = path_bytes(&code).into_owned();
                msg.extend_from_slice(
                    b" is a linked worktree of a bare repository: there is no main checkout with the registry.",
                );
                return Err(deny(&msg, None));
            }
            let Some(canonical) = absolute(&first) else {
                let mut msg = b"the main checkout of ".to_vec();
                msg.extend_from_slice(&path_bytes(&code));
                msg.extend_from_slice(b" is missing.");
                return Err(deny(&msg, None));
            };
            main = canonical;
            linked = true;
        }
    }
    let override_dir = env::var_os("BLT_DIR").filter(|v| !v.is_empty());
    if override_dir.is_some() {
        let out = command("blt", here)
            .map_err(|_| 2u8)?
            .args(["start", "--json"])
            .stdout(Stdio::piped())
            .output()
            .map_err(|_| 2u8)?;
        let _ = io::stderr().write_all(&out.stderr);
        if !out.status.success() {
            return Err(2);
        }
        let named: Value = serde_json::from_slice(&out.stdout)
            .map_err(|_| deny_str("blt did not report the registry that BLT_DIR names.", None))?;
        let registry = match named.get("registry") {
            Some(Value::String(path)) => path.clone(),
            _ => String::new(),
        };
        let mut registry = format!("{registry}.");
        registry.pop();
        if registry.is_empty() {
            return Err(deny_str(
                "blt did not report the registry that BLT_DIR names.",
                None,
            ));
        }
        let root = match Path::new(&registry).parent() {
            Some(parent) if !parent.as_os_str().is_empty() => here.join(parent),
            _ => PathBuf::from(here),
        };
        #[cfg(windows)]
        let root = crate::paths::canonical(&root)
            .unwrap_or_else(|_| crate::paths::plain(&root).into_owned());
        #[cfg(windows)]
        let registry = path_bytes(Path::new(&registry)).into_owned();
        #[cfg(not(windows))]
        let registry = registry.into_bytes();
        return Ok((root, Some(registry)));
    }
    if linked {
        let rel = here.strip_prefix(&code).unwrap_or(here);
        let from = if rel.as_os_str().is_empty() {
            main.clone()
        } else {
            main.join(rel)
        };
        return find_registry(&from, Some(&main))
            .map(|root| (root, None))
            .ok_or_else(|| {
                let mut msg = b"the main checkout ".to_vec();
                msg.extend_from_slice(&path_bytes(&main));
                msg.extend_from_slice(b" has no .blt registry.");
                let mut next = b"cd ".to_vec();
                next.extend_from_slice(&quote(&path_bytes(&main), false));
                next.extend_from_slice(b" && blt init");
                deny(&msg, Some(&next))
            });
    }
    find_registry(here, None)
        .map(|root| (root, None))
        .ok_or_else(|| {
            let pwd = env::var_os("PWD").unwrap_or_else(|| here.as_os_str().to_os_string());
            let mut msg = b"no .blt registry found above ".to_vec();
            msg.extend_from_slice(&path_bytes(Path::new(&pwd)));
            deny(&msg, None)
        })
}

fn jtext(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => "null".to_string(),
    }
}

fn jtext_or_empty(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

pub fn note_fields(line: &str) -> Option<(&str, &str, &str)> {
    let rest = line.strip_prefix("- ")?;
    let split = rest.find(' ')?;
    let date = &rest[..split];
    if date.is_empty() {
        return None;
    }
    let rest = &rest[split + 1..];
    let split = rest.find(' ')?;
    let time = &rest[..split];
    if time.is_empty() {
        return None;
    }
    let rest = rest[split + 1..].strip_prefix("UTC ")?;
    let split = rest.find(": ")?;
    let who = &rest[..split];
    if who.is_empty() || who.contains([' ', ':']) {
        return None;
    }
    let stamp_end = 2 + date.len() + 1 + time.len();
    Some((&line[2..stamp_end], who, &rest[split + 2..]))
}

pub fn role_note(role: &str, notes: &str) -> Option<String> {
    notes.split_terminator('\n').rev().find_map(|line| {
        let (stamp, who, text) = note_fields(line)?;
        (who == role).then(|| format!("{stamp}: {text}"))
    })
}

pub(crate) fn last_value(text: &[u8], prefix: &[u8], required_start: &[u8]) -> Option<Vec<u8>> {
    crate::text::lines(text)
        .rev()
        .filter_map(|line| line.strip_prefix(prefix))
        .find(|value| value.starts_with(required_start))
        .map(<[u8]>::to_vec)
}

pub fn recorded_fingerprint(path: &Path) -> Option<Vec<u8>> {
    let text = fs::read(path).ok()?;
    last_value(&text, b"Fingerprint: ", b"HEAD ")
}

pub fn value(path: &Path, key: &str) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let text = fs::read(path).ok()?;
    let prefix = format!("{key}=");
    last_value(&text, prefix.as_bytes(), b"")
        .map(|value| String::from_utf8_lossy(&value).into_owned())
}

pub fn need(cwd: &Path) -> Result<(), u8> {
    for tool in ["blt", "git"] {
        if on_path(tool, Some(cwd)).is_none() {
            let mut msg = tool.as_bytes().to_vec();
            msg.extend_from_slice(b" is required but not installed");
            return Err(deny(&msg, None));
        }
    }
    Ok(())
}

pub fn working_dir_and_tools() -> Result<PathBuf, u8> {
    let cwd = env::current_dir().map_err(|_| 2u8)?;
    let here = crate::paths::canonical(cwd).map_err(|_| 2u8)?;
    need(&here)?;
    Ok(here)
}

pub fn load(id: &OsStr, here: &Path) -> Result<Issue, u8> {
    let (root, blt_dir) = locate(here)?;
    load_at(id, root, blt_dir)
}

pub(crate) fn load_at(id: &OsStr, root: PathBuf, blt_dir: Option<Vec<u8>>) -> Result<Issue, u8> {
    let mut cmd = command("blt", &root).map_err(|_| 2u8)?;
    cmd.args([OsStr::new("show"), id, OsStr::new("--json")])
        .stderr(Stdio::piped());
    if let Some(registry) = &blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(registry));
    }
    let out = cmd.output().map_err(|_| 2u8)?;
    let _ = io::stderr().write_all(&out.stderr);
    if !out.status.success() {
        return Err(2);
    }
    Ok(decode_issue(&out.stdout, root, blt_dir))
}

fn decode_issue(bytes: &[u8], root: PathBuf, blt_dir: Option<Vec<u8>>) -> Issue {
    let info = serde_json::from_slice::<Value>(bytes).ok();
    let field = |name: &str| {
        info.as_ref()
            .map(|info| jtext(info.get(name)))
            .unwrap_or_default()
    };
    let history = field("history");
    let mut rounds = 0i64;
    let mut reopen_rounds = 0i64;
    for line in history.lines() {
        if let Some(rest) = line.strip_prefix("- ")
            && let Some((_, text)) = rest.split_once(" UTC ")
        {
            if text.starts_with("submitted for review") {
                rounds += 1;
            } else if text.starts_with("reopened:") {
                reopen_rounds = rounds;
            }
        }
    }
    let docs = field("docs_dir");
    let docs = docs.strip_suffix('/').unwrap_or(&docs).to_string();
    Issue {
        id: field("id"),
        key: field("key"),
        status: field("status"),
        title: field("title"),
        assignee: jtext_or_empty(info.as_ref().and_then(|info| info.get("assignee"))),
        deferred: jtext_or_empty(
            info.as_ref()
                .and_then(|info| info.get("readiness"))
                .and_then(|r| r.get("deferred_until")),
        ),
        docs,
        notes: field("notes"),
        depends_on: info
            .as_ref()
            .and_then(|info| info.get("depends_on"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default(),
        history,
        rounds,
        reopen_rounds,
        created_at: info
            .as_ref()
            .and_then(|info| info.get("created_at"))
            .and_then(Value::as_str)
            .map(String::from),
        root,
        blt_dir,
    }
}

pub(crate) fn load_for_acceptance(id: &OsStr, here: &Path) -> Result<(Issue, PathBuf), u8> {
    let (root, blt_dir, registry) = if billet::store::dir_variable().is_some() {
        let registry = billet::store::discover(here).map_err(|message| deny_str(&message, None))?;
        let root = registry.parent().ok_or(2u8)?.to_path_buf();
        let blt_dir = Some(path_bytes(&registry).into_owned());
        (root, blt_dir, registry)
    } else {
        let (root, blt_dir) = locate(here)?;
        let registry =
            billet::store::discover(&root).map_err(|message| deny_str(&message, None))?;
        (root, blt_dir, registry)
    };
    let info = billet::commands::show_for_acceptance(&root, &registry, id.to_str().ok_or(2u8)?)
        .map_err(|error| deny_str(&error.msg, None))?;
    Ok((
        decode_issue(info.stdout.as_bytes(), root, blt_dir),
        registry,
    ))
}

pub fn loop_name(self_path: &Path) -> Vec<u8> {
    let resolved = on_path("blt-loop", None).and_then(|path| crate::paths::canonical(path).ok());
    let native = if cfg!(windows) { "loop.exe" } else { "loop" };
    let is_loop = resolved.as_ref().is_some_and(|path| {
        if path == self_path {
            return true;
        }
        let mut parts = path.components().rev();
        parts
            .next()
            .is_some_and(|c| c.as_os_str() == OsStr::new(native))
            && parts.next().is_some_and(|c| c.as_os_str() == "bin")
            && parts.next().is_some_and(|c| c.as_os_str() == "blt-loop")
            && parts.next().is_some_and(|c| c.as_os_str() == "skills")
    });
    if is_loop {
        return b"blt-loop".to_vec();
    }
    let shown = path_bytes(self_path).into_owned();
    let home = env::var_os("HOME").unwrap_or_default();
    let home = path_bytes(Path::new(&home));
    if !home.is_empty()
        && let Some(rest) = shown.strip_prefix(&home[..])
        && rest.first() == Some(&b'/')
    {
        let mut out = b"~".to_vec();
        out.extend_from_slice(rest);
        return out;
    }
    shown
}

pub fn loop_command(issue: &Issue, loop_name: &[u8]) -> Vec<u8> {
    match &issue.blt_dir {
        Some(registry) => {
            let mut out = b"BLT_DIR=".to_vec();
            out.extend_from_slice(&quote(registry, false));
            out.push(b' ');
            out.extend_from_slice(loop_name);
            out
        }
        None => loop_name.to_vec(),
    }
}

pub(crate) fn blt_command(issue: &Issue) -> Vec<u8> {
    let mut out = b"cd ".to_vec();
    out.extend_from_slice(&quote(&path_bytes(&issue.root), false));
    out.extend_from_slice(b" && ");
    if let Some(dir) = &issue.blt_dir {
        out.extend_from_slice(b"BLT_DIR=");
        out.extend_from_slice(&quote(dir, false));
        out.push(b' ');
    }
    out.extend_from_slice(b"blt");
    out
}

pub fn role_command(role: &str) -> &str {
    match role {
        "designer" => "design",
        "architect" => "arch",
        "navigator" | "nav" => "navigate",
        other => other,
    }
}

pub fn section(path: &Path, name: &str) -> Vec<u8> {
    fs::read(path)
        .map(|text| section_text(&text, name))
        .unwrap_or_default()
}

pub(crate) fn section_text(text: &[u8], name: &str) -> Vec<u8> {
    let heading = format!("## {name}");
    let mut out = Vec::new();
    let mut on = false;
    for line in crate::text::lines(text) {
        if line
            .strip_prefix(heading.as_bytes())
            .is_some_and(|rest| rest.iter().copied().all(crate::text::c_space))
        {
            on = true;
        } else if on {
            if line.starts_with(b"## ") {
                break;
            }
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

pub fn awk_has_field(line: &[u8]) -> bool {
    line.iter().any(|&b| !matches!(b, b' ' | b'\t'))
}

pub fn verdict(path: &Path) -> String {
    let section = section(path, "Verdict");
    let found = crate::text::lines(&section)
        .find(|line| awk_has_field(line))
        .unwrap_or(b"");
    let prefixed = |name: &[u8]| {
        found == name
            || found
                .strip_prefix(name)
                .is_some_and(|rest| rest.first().is_none_or(|b| !b.is_ascii_alphabetic()))
    };
    if found.is_empty()
        || found == b"changes needed | accepted"
        || found == b"changes needed | no findings"
        || found == b"changes needed | accepted with notes | no findings"
    {
        "in progress".to_string()
    } else if prefixed(b"changes needed") {
        "changes needed".to_string()
    } else if prefixed(b"accepted with notes") {
        "accepted with notes".to_string()
    } else if prefixed(b"accepted") {
        "accepted".to_string()
    } else if prefixed(b"no findings") {
        "no findings".to_string()
    } else {
        "unrecognized verdict".to_string()
    }
}

fn render(text: &str, auditor: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let Some(stop) = rest[start + 2..].find("}}") else {
            break;
        };
        let name = &rest[start + 2..start + 2 + stop];
        if name == "AUDITOR" {
            out.push_str(&rest[..start]);
            out.push_str(auditor);
            rest = &rest[start + 2 + stop + 2..];
        } else {
            out.push_str(&rest[..start + 2]);
            rest = &rest[start + 2..];
        }
    }
    out.push_str(rest);
    out
}

fn headings_text(text: &[u8], name: &str) -> Vec<Vec<u8>> {
    crate::text::lines(&section_text(text, name))
        .filter_map(|line| line.strip_prefix(b"### ").map(<[u8]>::to_vec))
        .collect()
}

fn placeholders(path: &Path, name: &str) -> Vec<Vec<u8>> {
    const AUDIT: &str = include_str!("../../loop/templates/audit.md");
    const DECISION: &str = include_str!("../../loop/templates/decision.md");
    let file = path.file_name().and_then(OsStr::to_str).unwrap_or("");
    if file == "decision.md" {
        return headings_text(render(DECISION, "").as_bytes(), name);
    }
    let stem = file.strip_suffix(".md").unwrap_or(file);
    let auditor = stem.strip_prefix("audit-").unwrap_or(stem);
    headings_text(render(AUDIT, auditor).as_bytes(), name)
}

pub fn headings(path: &Path, name: &str) -> Vec<Vec<u8>> {
    let Ok(text) = fs::read(path) else {
        return Vec::new();
    };
    headings_text(&text, name)
}

pub fn items(path: &Path, name: &str) -> Vec<Vec<u8>> {
    let drop: BTreeSet<Vec<u8>> = placeholders(path, name).into_iter().collect();
    headings(path, name)
        .into_iter()
        .filter(|item| !drop.contains(item))
        .collect()
}

fn priority(heading: &[u8]) -> Option<i64> {
    let split = heading.iter().position(|b| *b == b' ')?;
    if split == 0 {
        return None;
    }
    let rest = heading[split..].strip_prefix(b" (P")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if rest.get(digits) != Some(&b')') {
        return None;
    }
    std::str::from_utf8(&rest[..digits]).ok()?.parse().ok()
}

fn counts(path: &Path, name: &str) -> (usize, Vec<(i64, i64)>) {
    let items = items(path, name);
    let mut seen = std::collections::BTreeMap::new();
    for item in &items {
        if let Some(p) = priority(item) {
            *seen.entry(p).or_insert(0i64) += 1;
        }
    }
    (items.len(), seen.into_iter().collect())
}

pub fn tally(path: &Path, name: &str, noun: &str) -> String {
    let (total, list) = counts(path, name);
    if total == 0 {
        return String::new();
    }
    let mut out = format!(", {total} {noun}{}", if total == 1 { "" } else { "s" });
    if !list.is_empty() {
        let inner = list
            .iter()
            .map(|(p, n)| format!("P{p}: {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(" ({inner})"));
    }
    out
}

pub fn report_counts(path: &Path, name: &str) -> String {
    let (_, list) = counts(path, name);
    list.iter().map(|(p, n)| format!(", P{p} {n}")).collect()
}

pub fn summary(path: &Path, name: &str, noun: &str) -> String {
    let found = verdict(path);
    match found.as_str() {
        "in progress" | "unrecognized verdict" => found,
        _ => format!("{found}{}", tally(path, name, noun)),
    }
}

pub fn made_by(issue: &Issue, role: &str, round: &str) -> String {
    let found = issue
        .sessions()
        .iter()
        .rev()
        .find(|row| {
            row.get("role") == Some(&Value::String(role.to_string()))
                && (round.is_empty() || row.get("round") == Some(&Value::String(round.to_string())))
        })
        .map(|row| {
            (
                jtext_or_empty(row.get("agent")),
                jtext_or_empty(row.get("model")),
                jtext_or_empty(row.get("effort")),
            )
        });
    match found {
        Some((agent, model, effort)) => format!(
            " [{agent}, {}, {}]",
            if model.is_empty() {
                "default model"
            } else {
                &model
            },
            if effort.is_empty() {
                "default effort"
            } else {
                &effort
            },
        ),
        None => " [by hand]".to_string(),
    }
}

#[cfg(test)]
pub(crate) struct TestDir(pub PathBuf);

#[cfg(test)]
impl TestDir {
    pub(crate) fn new(tag: &str) -> TestDir {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp");
        fs::create_dir_all(&base).unwrap();
        for nonce in 0..128 {
            let dir = base.join(format!("{tag}-{}-{nonce}", std::process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => return TestDir(dir),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("test dir {}: {e}", dir.display()),
            }
        }
        panic!("test dir: no free name");
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::{TestDir, locate};
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn awk_has_field_counts_tabs_and_spaces_as_empty() {
        use super::awk_has_field;
        assert!(!awk_has_field(b""));
        assert!(!awk_has_field(b"  \t "));
        assert!(awk_has_field(b" x"));
        assert!(awk_has_field(b"\tx"));
    }

    #[test]
    fn locate_linked_worktree_uses_main_checkout_ending_in_newline() {
        assert!(
            std::env::var_os("BLT_DIR").is_none(),
            "BLT_DIR must not be set"
        );
        let sand = TestDir::new("locate-newline");
        let main = sand.0.join("main\n");
        fs::create_dir(&main).unwrap();
        git(&main, &["init", "-q"]);
        crate::test_git::disable_git_maintenance(&main, || Command::new("git")).unwrap();
        fs::create_dir(main.join(".blt")).unwrap();
        git(
            &main,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "init",
            ],
        );
        git(&main, &["worktree", "add", "-q", "--detach", "../linked"]);
        let linked = fs::canonicalize(sand.0.join("linked")).unwrap();
        fs::create_dir(linked.join(".blt")).unwrap();
        let (root, named) = locate(&linked).unwrap();
        assert_eq!(root, fs::canonicalize(&main).unwrap());
        assert!(named.is_none());
    }
}

use crate::{on_path, os_from_bytes, path_bytes, refuse};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const EXCLUDE: &str = ":(glob,exclude)**/.blt/**";

fn strip_lf(mut data: Vec<u8>) -> Vec<u8> {
    while data.last() == Some(&b'\n') {
        data.pop();
    }
    data
}

fn hash(mut cmd: Command, args: &[&str], bytes: &[u8]) -> (Vec<u8>, bool) {
    let mut child = match cmd
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return (Vec::new(), false),
    };
    let mut fed = true;
    if let Some(mut stdin) = child.stdin.take() {
        fed = stdin.write_all(bytes).is_ok();
        drop(stdin);
    }
    match child.wait_with_output() {
        Ok(out) => {
            let hashed = strip_lf(out.stdout);
            let ok = fed && out.status.success() && !hashed.is_empty();
            (hashed, ok)
        }
        Err(_) => (Vec::new(), false),
    }
}

fn diff_hash(mut diff: Command, mut hash_cmd: Command) -> (Vec<u8>, bool) {
    let Ok(mut diff) = diff.stdout(Stdio::piped()).spawn() else {
        return (hash(hash_cmd, &["hash-object", "--stdin"], b"").0, false);
    };
    let stdin = diff.stdout.take().map_or_else(Stdio::null, Stdio::from);
    let out = hash_cmd
        .args(["hash-object", "--stdin"])
        .stdin(stdin)
        .output();
    let (hashed, hashed_ok) = match out {
        Ok(out) => (strip_lf(out.stdout), out.status.success()),
        Err(_) => (Vec::new(), false),
    };
    let produced = diff.wait().is_ok_and(|status| status.success());
    let ok = produced && hashed_ok && !hashed.is_empty();
    (hashed, ok)
}

fn nested_worktree_root(top: &Path, full: &[u8]) -> bool {
    let Some(trimmed) = full.strip_suffix(b"/") else {
        return false;
    };
    if trimmed.is_empty() {
        return false;
    }
    let root = top.join(os_from_bytes(trimmed));
    let is_dir = std::fs::symlink_metadata(&root)
        .map(|meta| meta.file_type().is_dir() && !meta.file_type().is_symlink())
        .unwrap_or(false);
    if !is_dir {
        return false;
    }
    let Ok(resolved) = crate::paths::canonical(&root) else {
        return false;
    };
    let git = on_path("git", Some(&root)).unwrap_or_else(|| PathBuf::from("git"));
    let run = |args: &[&str]| -> Option<Vec<u8>> {
        let out = Command::new(&git)
            .current_dir(&root)
            .args(args)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status.success().then(|| strip_lf(out.stdout))
    };
    let Some(toplevel) = run(&["rev-parse", "--show-toplevel"]) else {
        return false;
    };
    let Ok(toplevel_abs) = std::fs::canonicalize(PathBuf::from(os_from_bytes(&toplevel))) else {
        return false;
    };
    if toplevel_abs != resolved {
        return false;
    }
    run(&["rev-parse", "--verify", "-q", "HEAD^{commit}"]).is_some_and(|head| !head.is_empty())
}

fn shown_path(path: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(path)
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | '"' | '\u{2028}' | '\u{2029}'))
    {
        return text.to_owned();
    }
    let mut shown = String::from("\"");
    shown.extend(
        path.iter()
            .flat_map(|&b| std::ascii::escape_default(b))
            .map(char::from),
    );
    shown.push('"');
    shown
}

fn fingerprint_in(top: &Path, warn: bool, checked: bool) -> Option<Vec<u8>> {
    let git = on_path("git", Some(top)).unwrap_or_else(|| PathBuf::from("git"));
    let cmd = || {
        let mut cmd = Command::new(&git);
        cmd.current_dir(top);
        if checked {
            cmd.stderr(Stdio::null()).env("GIT_OPTIONAL_LOCKS", "0");
        } else {
            cmd.stderr(Stdio::inherit());
        }
        cmd
    };
    let head = cmd()
        .args(["rev-parse", "--verify", "-q", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| strip_lf(out.stdout));
    if checked && head.is_none() {
        return None;
    }
    let head = head.unwrap_or_else(|| b"none".to_vec());
    let base = if head == b"none" {
        let (hashed, ok) = hash(cmd(), &["hash-object", "-t", "tree", "--stdin"], b"");
        if checked && !ok {
            return None;
        }
        hashed
    } else {
        head.clone()
    };
    let mut diff = cmd();
    diff.args(["diff", "--binary"])
        .arg(os_from_bytes(&base))
        .args(["--", ".", EXCLUDE]);
    let (diff, ok) = diff_hash(diff, cmd());
    if checked && !ok {
        return None;
    }
    let listed = match cmd()
        .args([
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--",
            ".",
            EXCLUDE,
        ])
        .output()
    {
        Ok(out) if out.status.success() || !checked => out.stdout,
        Err(_) if !checked => Vec::new(),
        _ => return None,
    };
    let mut untracked = Vec::new();
    for entry in listed.split_inclusive(|&b| b == 0) {
        if checked && !entry.ends_with(b"\0") {
            return None;
        }
        let Some(full) = entry.strip_suffix(b"\0") else {
            continue;
        };
        let file = top.join(os_from_bytes(full));
        if std::fs::symlink_metadata(&file)
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(false)
        {
            let blob = match std::fs::read_link(&file) {
                Ok(target) => {
                    let mut target_cmd = cmd();
                    if warn || checked {
                        target_cmd.stderr(Stdio::null());
                    }
                    let (blob, ok) = hash(
                        target_cmd,
                        &["hash-object", "--stdin"],
                        &path_bytes(&target),
                    );
                    if checked && !ok {
                        return None;
                    }
                    blob
                }
                Err(_) if checked => return None,
                Err(_) => Vec::new(),
            };
            untracked.extend_from_slice(&blob);
            untracked.push(b' ');
            untracked.extend_from_slice(full);
            untracked.push(b'\n');
            continue;
        }
        let has_lf = entry.contains(&b'\n');
        if checked && has_lf {
            let out = cmd()
                .args(["hash-object", "--"])
                .arg(os_from_bytes(full))
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
        }
        let nested = checked && !has_lf && nested_worktree_root(top, full);
        let check_blob = checked && !has_lf && !nested;
        for line in entry.split_inclusive(|b| matches!(*b, 0 | b'\n')) {
            let Some((&(0 | b'\n'), path)) = line.split_last() else {
                break;
            };
            let blob = if nested {
                Vec::new()
            } else {
                let mut blob_cmd = cmd();
                if warn || checked {
                    blob_cmd.stderr(Stdio::null());
                }
                let out = blob_cmd
                    .args(["hash-object", "--"])
                    .arg(os_from_bytes(path))
                    .output();
                match out {
                    Ok(out) if out.status.success() || !check_blob => strip_lf(out.stdout),
                    Err(_) if !check_blob => Vec::new(),
                    _ => return None,
                }
            };
            untracked.extend_from_slice(&blob);
            untracked.push(b' ');
            untracked.extend_from_slice(path);
            untracked.push(b'\n');
        }
    }
    let (untracked, ok) = hash(cmd(), &["hash-object", "--stdin"], &untracked);
    if checked && !ok {
        return None;
    }
    if warn {
        let mut err = io::stderr().lock();
        let mut more = 0usize;
        for (index, path) in listed
            .split(|b| *b == 0)
            .filter(|path| !path.is_empty())
            .enumerate()
        {
            if index < 10 {
                let _ = writeln!(
                    err,
                    "blt-loop: warning: untracked {} is part of the handoff code; commit it with the change, remove it, or add it to .git/info/exclude",
                    shown_path(path)
                );
            } else {
                more += 1;
            }
        }
        if more > 0 {
            let _ = writeln!(err, "... and {more} more");
        }
    }
    let mut line = b"HEAD ".to_vec();
    line.extend_from_slice(&head);
    line.extend_from_slice(b" diff ");
    line.extend_from_slice(&diff[..diff.len().min(12)]);
    line.extend_from_slice(b" untracked ");
    line.extend_from_slice(&untracked[..untracked.len().min(12)]);
    Some(line)
}

pub(crate) enum FingerprintAt {
    Found(Vec<u8>),
    GitFailed,
    Unavailable,
}

fn can_enter(path: &Path) -> bool {
    let is_dir = path.is_dir();
    #[cfg(unix)]
    let is_dir = is_dir && crate::unix::can_execute(path);
    is_dir
}

fn at_with(cwd: &Path, checked: bool) -> FingerprintAt {
    if !can_enter(cwd) {
        return FingerprintAt::Unavailable;
    }
    let Some(git) = on_path("git", Some(cwd)) else {
        return FingerprintAt::GitFailed;
    };
    let out = Command::new(git)
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .stderr(Stdio::null())
        .output();
    let Ok(out) = out else {
        return if can_enter(cwd) {
            FingerprintAt::GitFailed
        } else {
            FingerprintAt::Unavailable
        };
    };
    if !out.status.success() {
        return FingerprintAt::GitFailed;
    }
    let top = PathBuf::from(os_from_bytes(
        out.stdout.strip_suffix(b"\n").unwrap_or(&out.stdout),
    ));
    if !can_enter(&top) {
        return FingerprintAt::Unavailable;
    }
    match fingerprint_in(&top, false, checked) {
        Some(found) => FingerprintAt::Found(found),
        None => FingerprintAt::GitFailed,
    }
}

pub(crate) fn at(cwd: &Path) -> FingerprintAt {
    at_with(cwd, false)
}

pub(crate) fn checked_at(cwd: &Path) -> FingerprintAt {
    at_with(cwd, true)
}

pub fn run() -> io::Result<u8> {
    let Some(git) = on_path("git", None) else {
        return refuse(b"git is required but not installed", None);
    };
    let top = Command::new(&git)
        .args(["rev-parse", "--show-toplevel"])
        .stderr(Stdio::null())
        .output();
    let Ok(top) = top else {
        return refuse(b"not inside a git repository", None);
    };
    if !top.status.success() {
        return refuse(b"not inside a git repository", None);
    }
    let top = PathBuf::from(os_from_bytes(
        top.stdout.strip_suffix(b"\n").unwrap_or(&top.stdout),
    ));
    if !top.is_dir() {
        return Ok(2);
    }
    let mut out = io::stdout().lock();
    out.write_all(&fingerprint_in(&top, true, false).unwrap_or_default())?;
    out.write_all(b"\n")?;
    Ok(0)
}

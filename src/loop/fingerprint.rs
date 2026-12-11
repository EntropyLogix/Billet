use crate::{on_path, os_from_bytes, refuse};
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

fn hash(mut cmd: Command, args: &[&str], bytes: &[u8]) -> Vec<u8> {
    let mut child = match cmd
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return Vec::new(),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(bytes);
        drop(stdin);
    }
    child
        .wait_with_output()
        .map(|out| strip_lf(out.stdout))
        .unwrap_or_default()
}

fn diff_hash(mut diff: Command, mut hash_cmd: Command) -> Vec<u8> {
    let Ok(mut diff) = diff.stdout(Stdio::piped()).spawn() else {
        return hash(hash_cmd, &["hash-object", "--stdin"], b"");
    };
    let stdin = diff.stdout.take().map_or_else(Stdio::null, Stdio::from);
    let hashed = hash_cmd
        .args(["hash-object", "--stdin"])
        .stdin(stdin)
        .output()
        .map(|out| strip_lf(out.stdout))
        .unwrap_or_default();
    drop(hash_cmd);
    let _ = diff.wait();
    hashed
}

fn fingerprint_in(top: &Path) -> Vec<u8> {
    let git = on_path("git", Some(top)).unwrap_or_else(|| PathBuf::from("git"));
    let cmd = || {
        let mut cmd = Command::new(&git);
        cmd.current_dir(top).stderr(Stdio::inherit());
        cmd
    };
    let head = cmd()
        .args(["rev-parse", "--verify", "-q", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| strip_lf(out.stdout))
        .unwrap_or_else(|| b"none".to_vec());
    let base = if head == b"none" {
        hash(cmd(), &["hash-object", "-t", "tree", "--stdin"], b"")
    } else {
        head.clone()
    };
    let mut diff = cmd();
    diff.args(["diff", "--binary"])
        .arg(os_from_bytes(&base))
        .args(["--", ".", EXCLUDE]);
    let diff = diff_hash(diff, cmd());
    let listed = cmd()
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
        .map(|out| out.stdout)
        .unwrap_or_default();
    let mut untracked = Vec::new();
    for line in listed.split_inclusive(|b| matches!(*b, 0 | b'\n')) {
        let Some((&(0 | b'\n'), path)) = line.split_last() else {
            break;
        };
        let blob = cmd()
            .args(["hash-object", "--"])
            .arg(os_from_bytes(path))
            .output()
            .map(|out| strip_lf(out.stdout))
            .unwrap_or_default();
        untracked.extend_from_slice(&blob);
        untracked.push(b' ');
        untracked.extend_from_slice(path);
        untracked.push(b'\n');
    }
    let untracked = hash(cmd(), &["hash-object", "--stdin"], &untracked);
    let mut line = b"HEAD ".to_vec();
    line.extend_from_slice(&head);
    line.extend_from_slice(b" diff ");
    line.extend_from_slice(&diff[..diff.len().min(12)]);
    line.extend_from_slice(b" untracked ");
    line.extend_from_slice(&untracked[..untracked.len().min(12)]);
    line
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

pub(crate) fn at(cwd: &Path) -> FingerprintAt {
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
    FingerprintAt::Found(fingerprint_in(&top))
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
    out.write_all(&fingerprint_in(&top))?;
    out.write_all(b"\n")?;
    Ok(0)
}

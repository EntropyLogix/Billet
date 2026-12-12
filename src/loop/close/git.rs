use super::{CODE_EXCLUDE, CloseResult};
use crate::{issue, os_from_bytes};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub(super) fn git(dir: &Path) -> Option<Command> {
    let mut cmd = issue::command("git", dir).ok()?;
    cmd.stderr(Stdio::inherit());
    Some(cmd)
}

pub(super) fn out(dir: &Path, args: &[&OsStr]) -> Option<Output> {
    git(dir)?.args(args).output().ok()
}

pub(super) fn silent(dir: &Path, args: &[&OsStr]) -> Option<Output> {
    let mut cmd = git(dir)?;
    cmd.stderr(Stdio::null());
    cmd.args(args).output().ok()
}

pub(super) fn line(dir: &Path, args: &[&OsStr]) -> Option<Vec<u8>> {
    let out = out(dir, args)?;
    out.status
        .success()
        .then(|| issue::strip_git_terminator(&out.stdout).to_vec())
}

pub(super) fn quiet(dir: &Path, args: &[&OsStr]) -> Option<u8> {
    out(dir, args)?.status.code().map(|code| code as u8)
}

pub(super) fn quiet_silent(dir: &Path, args: &[&OsStr]) -> Option<u8> {
    silent(dir, args)?.status.code().map(|code| code as u8)
}

pub(super) fn os(text: &str) -> OsString {
    os_from_bytes(text.as_bytes())
}

pub(super) fn bytes_path(path: &[u8]) -> PathBuf {
    PathBuf::from(os_from_bytes(path))
}

pub(super) fn absolute(path: &Path) -> Option<PathBuf> {
    crate::paths::canonical(path).ok()
}

pub(super) fn hash_stdin(dir: &Path, args: &[&OsStr], bytes: &[u8]) -> Option<Vec<u8>> {
    let mut cmd = git(dir)?;
    let mut child = cmd
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(bytes);
        drop(stdin);
    }
    let out = child.wait_with_output().ok()?;
    out.status
        .success()
        .then(|| issue::strip_git_terminator(&out.stdout).to_vec())
}

pub(super) fn hash_text(dir: &Path, bytes: &[u8]) -> Option<Vec<u8>> {
    hash_stdin(
        dir,
        &[OsStr::new("hash-object"), OsStr::new("--stdin")],
        bytes,
    )
}

pub(super) fn empty_hash(dir: &Path) -> Option<Vec<u8>> {
    hash_text(dir, b"")
}

pub(super) fn normalized(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        if line.starts_with(b"index ") {
            continue;
        }
        if line.starts_with(b"@@ ") {
            let tail = if line.ends_with(b"\n") {
                b"@@\n".as_slice()
            } else {
                b"@@".as_slice()
            };
            out.extend_from_slice(tail);
            continue;
        }
        out.extend_from_slice(line);
    }
    out
}

pub(crate) fn change_of(dir: &Path, a: &[u8], b: &[u8]) -> Option<Vec<u8>> {
    let diff = out(
        dir,
        &[
            OsStr::new("diff-tree"),
            OsStr::new("-p"),
            OsStr::new("-U0"),
            OsStr::new("--no-renames"),
            OsStr::new("--binary"),
            OsStr::new("--full-index"),
            OsStr::new("--ignore-submodules=none"),
            OsStr::new("--submodule=short"),
            os_from_bytes(a).as_os_str(),
            os_from_bytes(b).as_os_str(),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    )?;
    let diff = diff.stdout;
    hash_text(dir, &normalized(&diff))
}

fn index_path(dir: &Path) -> Option<PathBuf> {
    let name = format!("loop-close-index.{}", std::process::id());
    let rel = line(
        dir,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--git-path"),
            os(&name).as_os_str(),
        ],
    )?;
    let rel = bytes_path(&rel);
    let parent = rel
        .parent()
        .map_or(dir.to_path_buf(), |parent| dir.join(parent));
    Some(absolute(&parent)?.join(rel.file_name()?))
}

fn indexed(dir: &Path, index: &Path) -> Option<Command> {
    let mut cmd = git(dir)?;
    cmd.env("GIT_INDEX_FILE", crate::paths::plain(index).as_os_str());
    Some(cmd)
}

pub(super) fn code_tree(dir: &Path, tree: &[u8]) -> Option<Vec<u8>> {
    let index = index_path(dir)?;
    let _ = std::fs::remove_file(&index);
    let ok = indexed(dir, &index)?
        .args([OsStr::new("read-tree"), os_from_bytes(tree).as_os_str()])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
        && indexed(dir, &index)?
            .args([
                OsStr::new("rm"),
                OsStr::new("-r"),
                OsStr::new("-q"),
                OsStr::new("-f"),
                OsStr::new("--cached"),
                OsStr::new("--ignore-unmatch"),
                OsStr::new("--"),
                OsStr::new(":(glob)**/.blt"),
                OsStr::new(":(glob)**/.blt/**"),
            ])
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
    let tree = if ok {
        indexed(dir, &index)?
            .args([OsStr::new("write-tree")])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
    } else {
        None
    };
    let _ = std::fs::remove_file(&index);
    tree
}

pub(super) fn worktree_tree(dir: &Path, head: &[u8]) -> CloseResult<Vec<u8>> {
    let Some(index) = index_path(dir) else {
        return Err(2);
    };
    let _ = std::fs::remove_file(&index);
    let ok = indexed(dir, &index).is_some_and(|mut cmd| {
        cmd.args([OsStr::new("read-tree"), os_from_bytes(head).as_os_str()])
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }) && indexed(dir, &index).is_some_and(|mut cmd| {
        cmd.args([
            OsStr::new("add"),
            OsStr::new("-A"),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
    });
    let tree = if ok {
        indexed(dir, &index).and_then(|mut cmd| {
            cmd.args([OsStr::new("write-tree")])
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
        })
    } else {
        None
    };
    let _ = std::fs::remove_file(&index);
    tree.ok_or(2)
}

fn tree_commit(dir: &Path, tree: &[u8]) -> Option<Vec<u8>> {
    let mut cmd = git(dir)?;
    cmd.args([
        OsStr::new("commit-tree"),
        OsStr::new("-m"),
        OsStr::new("tree"),
        os_from_bytes(tree).as_os_str(),
    ])
    .env("GIT_AUTHOR_NAME", "blt-loop")
    .env("GIT_AUTHOR_EMAIL", "blt-loop@localhost")
    .env("GIT_COMMITTER_NAME", "blt-loop")
    .env("GIT_COMMITTER_EMAIL", "blt-loop@localhost");
    let out = cmd.output().ok()?;
    out.status
        .success()
        .then(|| issue::strip_git_terminator(&out.stdout).to_vec())
}

pub(super) fn moved_tree(dir: &Path, base: &[u8], theirs: &[u8], ours: &[u8]) -> Option<Vec<u8>> {
    let base = tree_commit(dir, base)?;
    let theirs = tree_commit(dir, theirs)?;
    let ours = tree_commit(dir, ours)?;
    let mut cmd = git(dir)?;
    let out = cmd
        .args([
            OsStr::new("merge-tree"),
            OsStr::new("--write-tree"),
            os(&format!("--merge-base={}", String::from_utf8_lossy(&base))).as_os_str(),
            os_from_bytes(&ours).as_os_str(),
            os_from_bytes(&theirs).as_os_str(),
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(crate::text::lines(&out.stdout).next()?.to_vec())
}

pub(super) fn has_gitlink(repo: &Path, trees: &[Vec<u8>]) -> bool {
    let staged = out(repo, &[OsStr::new("ls-files"), OsStr::new("--stage")]);
    let Some(staged) = staged.filter(|out| out.status.success()) else {
        return true;
    };
    if crate::text::lines(&staged.stdout).any(|line| line.starts_with(b"160000 ")) {
        return true;
    }
    for tree in trees {
        let Some(list) = out(
            repo,
            &[
                OsStr::new("ls-tree"),
                OsStr::new("-r"),
                os_from_bytes(tree).as_os_str(),
            ],
        )
        .filter(|out| out.status.success()) else {
            return true;
        };
        if crate::text::lines(&list.stdout).any(|line| line.starts_with(b"160000 ")) {
            return true;
        }
    }
    false
}

pub(super) fn joined(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, line) in crate::text::lines(text).enumerate() {
        if i > 0 {
            out.extend_from_slice(b", ");
        }
        out.extend_from_slice(line);
    }
    out
}

pub(super) fn dirty(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    out(
        dir,
        &[
            OsStr::new("status"),
            OsStr::new("--porcelain"),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    )
    .is_some_and(|out| !out.stdout.is_empty())
}

pub(super) fn files_git(dir: &Path, args: &[&OsStr], files: &[Vec<u8>]) -> Option<Output> {
    let mut cmd = git(dir)?;
    cmd.arg("--literal-pathspecs").args(args);
    for file in files {
        cmd.arg(os_from_bytes(file));
    }
    cmd.output().ok()
}

#[cfg(any(windows, test))]
fn ends_with_sep(path: &[u8]) -> bool {
    if path.ends_with(b"/") || path.ends_with(b"\\") {
        let is_root = path == b"/"
            || (path.len() == 3
                && path[0].is_ascii_alphabetic()
                && path[1] == b':'
                && matches!(path[2], b'/' | b'\\'));
        return !is_root;
    }
    false
}

#[cfg(any(windows, test))]
fn canonical_or_ancestor(path: &Path) -> Option<PathBuf> {
    if let Ok(resolved) = crate::paths::canonical(path) {
        return Some(resolved);
    }
    let mut suffix = Vec::new();
    let mut current = path;
    while let Some(name) = current.file_name() {
        suffix.push(name.to_os_string());
        let parent = current.parent()?;
        if let Ok(mut resolved) = crate::paths::canonical(parent) {
            for part in suffix.into_iter().rev() {
                resolved.push(part);
            }
            return Some(resolved);
        }
        current = parent;
    }
    None
}

fn worktree_matches(entry: &[u8], worktree: &[u8]) -> bool {
    #[cfg(windows)]
    if entry != worktree
        && !ends_with_sep(entry)
        && !ends_with_sep(worktree)
        && let (Some(a), Some(b)) = (
            canonical_or_ancestor(&bytes_path(entry)),
            canonical_or_ancestor(&bytes_path(worktree)),
        )
    {
        return crate::path_bytes(&a).eq_ignore_ascii_case(&crate::path_bytes(&b));
    }
    entry == worktree
}

pub(super) fn worktree_entry(main: &Path, worktree: &[u8]) -> Option<Vec<u8>> {
    let list = out(
        main,
        &[
            OsStr::new("worktree"),
            OsStr::new("list"),
            OsStr::new("--porcelain"),
        ],
    )
    .filter(|out| out.status.success())?;
    crate::text::lines(&list.stdout)
        .filter_map(|line| line.strip_prefix(b"worktree "))
        .find(|entry| worktree_matches(entry, worktree))
        .map(<[u8]>::to_vec)
}

pub(super) fn worktree_listed(main: &Path, worktree: &[u8]) -> bool {
    worktree_entry(main, worktree).is_some()
}

#[cfg(test)]
mod tests {
    use super::{canonical_or_ancestor, ends_with_sep, worktree_matches};

    #[test]
    fn worktree_matches_exact_bytes_and_separator_guard() {
        assert!(worktree_matches(b"/tmp/case/code", b"/tmp/case/code"));
        assert!(!worktree_matches(b"/tmp/case/code", b"/tmp/case/code/"));
        assert!(ends_with_sep(b"C:/work/"));
        assert!(ends_with_sep(b"C:\\work\\"));
        assert!(!ends_with_sep(b"C:/"));
        assert!(!ends_with_sep(b"C:\\"));
        assert!(!ends_with_sep(b"/"));
        assert!(!ends_with_sep(b"C:/work"));
    }

    #[test]
    fn canonical_or_ancestor_resolves_missing_leaf_from_existing_parent() {
        let dir = crate::issue::TestDir::new("close-git-ancestor");
        let missing = dir.0.join("missing-leaf");
        let resolved = canonical_or_ancestor(&missing).unwrap();
        assert_eq!(
            resolved,
            crate::paths::canonical(&dir.0)
                .unwrap()
                .join("missing-leaf")
        );
    }

    #[cfg(windows)]
    #[test]
    fn worktree_matches_handles_windows_slashes_and_case() {
        let dir = crate::issue::TestDir::new("close-git-win-match");
        let code = dir.0.join("code");
        std::fs::create_dir(&code).unwrap();
        let canonical = crate::paths::canonical(&code).unwrap();
        let forward = crate::path_bytes(&canonical).into_owned();
        let back = String::from_utf8_lossy(&forward)
            .replace('/', "\\")
            .into_bytes();
        assert!(worktree_matches(&forward, &back));
        let mut trailed = forward.clone();
        trailed.push(b'/');
        assert!(!worktree_matches(&forward, &trailed));
    }
}

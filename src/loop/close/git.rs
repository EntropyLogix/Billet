use super::{CODE_EXCLUDE, CloseResult};
use crate::{issue, os_from_bytes};
use std::collections::BTreeMap;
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

fn read_tree(dir: &Path, index: &Path, treeish: &[u8]) -> bool {
    indexed(dir, index).is_some_and(|mut cmd| {
        cmd.args([OsStr::new("read-tree"), os_from_bytes(treeish).as_os_str()])
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    })
}

fn worktree_index_tree(dir: &Path, seed: impl Fn(&Path, &Path) -> bool) -> CloseResult<Vec<u8>> {
    let Some(index) = index_path(dir) else {
        return Err(2);
    };
    let _ = std::fs::remove_file(&index);
    let ok = seed(dir, &index)
        && indexed(dir, &index).is_some_and(|mut cmd| {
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

pub(super) fn worktree_tree(dir: &Path, head: &[u8]) -> CloseResult<Vec<u8>> {
    worktree_index_tree(dir, |dir, index| read_tree(dir, index, head))
}

fn update_index(dir: &Path, index: &Path, args: &[&str], entries: &[u8]) -> bool {
    if entries.is_empty() {
        return true;
    }
    let Some(mut cmd) = indexed(dir, index) else {
        return false;
    };
    let Ok(mut child) = cmd
        .arg("update-index")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let wrote = match child.stdin.take() {
        Some(mut stdin) => {
            let ok = stdin.write_all(entries).is_ok();
            drop(stdin);
            ok
        }
        None => false,
    };
    let accepted = child.wait().is_ok_and(|status| status.success());
    wrote && accepted
}

pub(crate) fn current_code_tree(dir: &Path) -> CloseResult<Vec<u8>> {
    let listed = issue::git_stdout(dir, &["ls-files", "-v", "--stage", "-z"]).ok_or(2)?;
    let mut entries = Vec::new();
    let mut assume = Vec::new();
    let mut skip = Vec::new();
    for record in listed.split_inclusive(|&b| b == 0) {
        let [tag, b' ', entry @ .., 0] = record else {
            return Err(2);
        };
        let tab = entry.iter().position(|&b| b == b'\t').ok_or(2)?;
        let path = &entry[tab + 1..];
        entries.extend_from_slice(entry);
        entries.push(0);
        if tag.is_ascii_lowercase() {
            assume.extend_from_slice(path);
            assume.push(0);
        }
        if matches!(tag, b'S' | b's') {
            skip.extend_from_slice(path);
            skip.push(0);
        }
    }
    let tree = worktree_index_tree(dir, |dir, index| {
        update_index(dir, index, &["-z", "--index-info"], &entries)
            && update_index(
                dir,
                index,
                &["--assume-unchanged", "-z", "--stdin"],
                &assume,
            )
            && update_index(dir, index, &["--skip-worktree", "-z", "--stdin"], &skip)
    })?;
    code_tree(dir, &tree).ok_or(2)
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

pub(super) fn gitlinks(repo: &Path, rev: &[u8]) -> Option<BTreeMap<Vec<u8>, Vec<u8>>> {
    let out = out(
        repo,
        &[
            OsStr::new("ls-tree"),
            OsStr::new("-r"),
            OsStr::new("-z"),
            os_from_bytes(rev).as_os_str(),
        ],
    )?;
    if !out.status.success() {
        return None;
    }
    let mut links = BTreeMap::new();
    for entry in out.stdout.split(|b| *b == 0) {
        if entry.is_empty() {
            continue;
        }
        let tab = entry.iter().position(|b| *b == b'\t')?;
        let head = &entry[..tab];
        let path = &entry[tab + 1..];
        let mut fields = head.split(|b| *b == b' ');
        let mode = fields.next()?;
        let _kind = fields.next()?;
        let oid = fields.next()?;
        if fields.next().is_some() || mode != b"160000" {
            continue;
        }
        if path.split(|b| *b == b'/').any(|part| part == b".blt") {
            continue;
        }
        links.insert(path.to_vec(), oid.to_vec());
    }
    Some(links)
}

pub(super) enum GitlinkProof {
    Clear,
    Refused,
    Failed,
}

pub(super) fn gitlink_proof(
    repo: &Path,
    merged: &[u8],
    audited_base: &[u8],
    audited_tip: &[u8],
    main_target: &[u8],
) -> GitlinkProof {
    let Some(merged) = gitlinks(repo, merged) else {
        return GitlinkProof::Failed;
    };
    if merged.is_empty() {
        return GitlinkProof::Clear;
    }
    let Some(main) = gitlinks(repo, main_target) else {
        return GitlinkProof::Failed;
    };
    let Some(base) = gitlinks(repo, audited_base) else {
        return GitlinkProof::Failed;
    };
    let Some(tip) = gitlinks(repo, audited_tip) else {
        return GitlinkProof::Failed;
    };
    for (path, oid) in &merged {
        if main.get(path) == Some(oid) {
            continue;
        }
        if tip.get(path) == Some(oid) && base.get(path) != Some(oid) {
            continue;
        }
        return GitlinkProof::Refused;
    }
    GitlinkProof::Clear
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

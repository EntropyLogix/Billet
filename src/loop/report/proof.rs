use crate::issue::{Issue, command, verdict};
use crate::os_from_bytes;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const EXCLUDE: &str = ":(glob,exclude)**/.blt/**";

fn git(repo: &Path, args: &[&OsStr]) -> Option<Vec<u8>> {
    let out = command("git", repo)
        .ok()?
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

fn text(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out)
        .trim_end_matches('\n')
        .to_string()
}

fn hash_stdin(repo: &Path, bytes: &[u8]) -> Option<Vec<u8>> {
    let mut child = command("git", repo)
        .ok()?
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    {
        let mut stdin = child.stdin.take()?;
        stdin.write_all(bytes).ok()?;
    }
    let out = child.wait_with_output().ok()?;
    let mut bytes = out.stdout;
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Some(bytes)
}

fn normalized(repo: &Path, diff: &[u8]) -> Option<Vec<u8>> {
    let mut clean = Vec::new();
    for mut line in diff.split_inclusive(|b| *b == b'\n') {
        if line.starts_with(b"index ") {
            continue;
        }
        if line.starts_with(b"@@ ") {
            let tail: Vec<u8> = line.iter().filter(|b| **b == b'\n').copied().collect();
            line = b"@@";
            clean.extend_from_slice(line);
            clean.extend_from_slice(&tail);
            continue;
        }
        clean.extend_from_slice(line);
    }
    hash_stdin(repo, &clean)
}

fn change_of(repo: &Path, a: &str, b: &str) -> Option<Vec<u8>> {
    let out = command("git", repo)
        .ok()?
        .args([
            OsStr::new("diff-tree"),
            OsStr::new("-p"),
            OsStr::new("-U0"),
            OsStr::new("--no-renames"),
            OsStr::new("--binary"),
            OsStr::new("--full-index"),
            OsStr::new("--ignore-submodules=none"),
            OsStr::new("--submodule=short"),
            OsStr::new(a),
            OsStr::new(b),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(EXCLUDE),
        ])
        .stderr(Stdio::null())
        .output()
        .map(|out| out.stdout)
        .unwrap_or_default();
    normalized(repo, &out)
}

struct ScratchIndex {
    dir: PathBuf,
}

impl ScratchIndex {
    fn new(repo: &Path) -> Option<ScratchIndex> {
        let name = format!("loop-report-index.{}", std::process::id());
        let out = git(
            repo,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("--git-path"),
                OsStr::new(&name),
            ],
        )?;
        let raw = os_from_bytes(crate::issue::strip_git_terminator(&out));
        let parent = repo.join(raw).parent()?.to_path_buf();
        for nonce in 0..128 {
            let dir = parent.join(format!("{name}.{nonce}"));
            match fs::create_dir(&dir) {
                Ok(()) => return Some(ScratchIndex { dir }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(_) => return None,
            }
        }
        None
    }

    fn run(&self, repo: &Path, args: &[&OsStr]) -> Option<Vec<u8>> {
        let index = os_from_bytes(&crate::path_bytes(&self.dir.join("index")));
        let out = command("git", repo)
            .ok()?
            .args(args)
            .env("GIT_INDEX_FILE", index)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status.success().then_some(out.stdout)
    }
}

impl Drop for ScratchIndex {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.dir.join("index"));
        let _ = fs::remove_file(self.dir.join("index.lock"));
        let _ = fs::remove_dir(&self.dir);
    }
}

fn code_tree(repo: &Path, commit: &str) -> Option<Vec<u8>> {
    let index = ScratchIndex::new(repo)?;
    let out = index.run(repo, &[OsStr::new("read-tree"), OsStr::new(commit)])?;
    drop(out);
    index.run(
        repo,
        &[
            OsStr::new("rm"),
            OsStr::new("-r"),
            OsStr::new("-q"),
            OsStr::new("-f"),
            OsStr::new("--cached"),
            OsStr::new("--ignore-unmatch"),
            OsStr::new("--"),
            OsStr::new(":(glob)**/.blt"),
            OsStr::new(":(glob)**/.blt/**"),
        ],
    )?;
    let tree = index.run(repo, &[OsStr::new("write-tree")])?;
    let mut bytes = tree;
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Some(bytes)
}

fn tree_commit(repo: &Path, tree: &[u8]) -> Option<Vec<u8>> {
    let out = command("git", repo)
        .ok()?
        .args([
            OsStr::new("commit-tree"),
            OsStr::new("-m"),
            OsStr::new("tree"),
            os_from_bytes(tree).as_os_str(),
        ])
        .env("GIT_AUTHOR_NAME", "blt-loop")
        .env("GIT_AUTHOR_EMAIL", "blt-loop@localhost")
        .env("GIT_COMMITTER_NAME", "blt-loop")
        .env("GIT_COMMITTER_EMAIL", "blt-loop@localhost")
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut bytes = out.stdout;
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Some(bytes)
}

fn moved_tree(repo: &Path, base: &[u8], theirs: &[u8], ours: &[u8]) -> Option<Vec<u8>> {
    let base = tree_commit(repo, base)?;
    let theirs = tree_commit(repo, theirs)?;
    let ours = tree_commit(repo, ours)?;
    let merge_base = format!("--merge-base={}", String::from_utf8_lossy(&base));
    let out = command("git", repo)
        .ok()?
        .args([
            OsStr::new("merge-tree"),
            OsStr::new("--write-tree"),
            OsStr::new(&merge_base),
            os_from_bytes(&ours).as_os_str(),
            os_from_bytes(&theirs).as_os_str(),
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        out.stdout
            .split(|b| *b == b'\n')
            .next()
            .unwrap_or_default()
            .to_vec(),
    )
}

fn closer_lines(handoff: &Path, name: &str) -> Vec<String> {
    let Ok(text) = fs::read(handoff) else {
        return Vec::new();
    };
    let lines: Vec<&[u8]> = crate::text::lines(&text).collect();
    let Some(last) = lines
        .iter()
        .rposition(|line| line.starts_with(b"Fingerprint:"))
    else {
        return Vec::new();
    };
    let prefix = format!("{name}: ");
    lines[last + 1..]
        .iter()
        .filter_map(|line| line.strip_prefix(prefix.as_bytes()))
        .map(|value| String::from_utf8_lossy(value).into_owned())
        .collect()
}

struct Handoff {
    accepted: String,
    change_base: String,
    change_tree: String,
}

fn same_change(repo: &Path, base: &str, tip: &str, handoff: &Handoff) -> bool {
    if change_of(repo, base, tip).as_deref() == Some(handoff.accepted.as_bytes()) {
        return true;
    }
    if handoff.change_base.is_empty() || handoff.change_tree.is_empty() {
        return false;
    }
    let (Some(old), Some(new), Some(tip_tree)) = (
        code_tree(repo, &handoff.change_base),
        code_tree(repo, base),
        code_tree(repo, tip),
    ) else {
        return false;
    };
    moved_tree(repo, &old, handoff.change_tree.as_bytes(), &new).as_deref()
        == Some(tip_tree.as_slice())
        && moved_tree(repo, &new, &tip_tree, &old).as_deref()
            == Some(handoff.change_tree.as_bytes())
}

fn accepted_on_main(
    main: &Path,
    main_branch: &str,
    proof_base: &str,
    head0: &str,
    handoff: &Handoff,
) -> Option<(String, String)> {
    if handoff.accepted.is_empty() {
        return None;
    }
    let count = git(
        main,
        &[
            OsStr::new("rev-list"),
            OsStr::new("--count"),
            OsStr::new(&format!("{proof_base}..{head0}")),
        ],
    )
    .map(text)
    .and_then(|t| t.parse::<i64>().ok())?;
    let limit = (count + 1).max(2);
    let candidates = git(
        main,
        &[
            OsStr::new("rev-list"),
            OsStr::new(&format!("{proof_base}..{main_branch}")),
        ],
    )?;
    for candidate in text(candidates).lines() {
        let mut j = 1i64;
        while j <= limit {
            let Some(base) = git(
                main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    OsStr::new(&format!("{candidate}~{j}")),
                ],
            )
            .map(text) else {
                break;
            };
            let ancestor = command("git", main)
                .ok()
                .and_then(|mut cmd| {
                    cmd.args([
                        OsStr::new("merge-base"),
                        OsStr::new("--is-ancestor"),
                        OsStr::new(&base),
                        OsStr::new(main_branch),
                    ])
                    .stderr(Stdio::null())
                    .status()
                    .ok()
                })
                .is_some_and(|status| status.success());
            if ancestor && same_change(main, &base, candidate, handoff) {
                return Some((base, candidate.to_string()));
            }
            j += 1;
        }
    }
    None
}

pub fn code_commits(issue: &Issue) -> Option<String> {
    let review = issue.path("review");
    let mut top = String::new();
    for dir in crate::status::sorted_dir(&review) {
        let Some(name) = dir.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let Some(round) = name.strip_prefix("round-") else {
            continue;
        };
        let decision = dir.join("decision.md");
        if decision.is_file() && verdict(&decision) == "accepted" {
            top = round.to_string();
        }
    }
    if top.is_empty() {
        return None;
    }
    let handoff_rel = format!("{}/review/round-{top}/handoff.md", issue.docs);
    let handoff_path = issue.root.join(&handoff_rel);
    if !handoff_path.is_file() {
        return None;
    }
    let recorded = crate::issue::recorded_fingerprint(&handoff_path)?;
    let head0 = recorded
        .strip_prefix(b"HEAD ")
        .unwrap_or(&recorded)
        .split(|&b| b == b' ')
        .next()
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .unwrap_or_default();
    if head0.is_empty() || head0 == "none" {
        return None;
    }
    let (main, _) = crate::issue::worktree_main(&issue.root)?;
    let main_branch = text(git(
        &main,
        &[
            OsStr::new("symbolic-ref"),
            OsStr::new("-q"),
            OsStr::new("--short"),
            OsStr::new("HEAD"),
        ],
    )?);
    let base = git(
        &main,
        &[
            OsStr::new("merge-base"),
            OsStr::new(&head0),
            OsStr::new(&main_branch),
        ],
    )
    .map(text)
    .unwrap_or_else(|| head0.clone());
    let last_change = closer_lines(&handoff_path, "Change")
        .last()
        .cloned()
        .unwrap_or_default();
    let empty_hash = hash_stdin(&issue.root, b"").unwrap_or_default();
    if last_change.as_bytes() == empty_hash.as_slice() {
        return None;
    }
    let handoff = Handoff {
        accepted: last_change,
        change_base: closer_lines(&handoff_path, "Change base")
            .last()
            .cloned()
            .unwrap_or_default(),
        change_tree: closer_lines(&handoff_path, "Change tree")
            .last()
            .cloned()
            .unwrap_or_default(),
    };
    let (found_base, found_tip) = accepted_on_main(&main, &main_branch, &base, &head0, &handoff)?;
    let commits = text(git(
        &main,
        &[
            OsStr::new("rev-list"),
            OsStr::new("--reverse"),
            OsStr::new("--no-merges"),
            OsStr::new(&format!("{found_base}..{found_tip}")),
        ],
    )?);
    let mut kept: Vec<String> = Vec::new();
    for commit in commits.lines() {
        let named = git(
            &main,
            &[
                OsStr::new("diff-tree"),
                OsStr::new("-r"),
                OsStr::new("--name-only"),
                OsStr::new("--no-commit-id"),
                OsStr::new("--no-renames"),
                OsStr::new(commit),
                OsStr::new("--"),
                OsStr::new("."),
                OsStr::new(EXCLUDE),
            ],
        )
        .unwrap_or_default();
        if !named.is_empty() && named != b"\n" {
            kept.push(commit.to_string());
        }
    }
    if kept.is_empty() {
        return None;
    }
    let mut seen = std::collections::HashSet::new();
    let mut files = 0i64;
    let mut added = 0i64;
    let mut removed = 0i64;
    for commit in &kept {
        let numstat = command("git", &main)
            .ok()
            .and_then(|mut cmd| {
                cmd.args([
                    OsStr::new("-c"),
                    OsStr::new("core.quotePath=false"),
                    OsStr::new("diff-tree"),
                    OsStr::new("-r"),
                    OsStr::new("--numstat"),
                    OsStr::new("--no-commit-id"),
                    OsStr::new("--no-renames"),
                    OsStr::new(commit.as_str()),
                    OsStr::new("--"),
                    OsStr::new("."),
                    OsStr::new(EXCLUDE),
                ])
                .stderr(Stdio::null())
                .output()
                .ok()
            })
            .map(|out| out.stdout)
            .unwrap_or_default();
        for line in String::from_utf8_lossy(&numstat).lines() {
            let mut fields = line.splitn(3, '\t');
            let (Some(a), Some(d), Some(path)) = (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if seen.insert(path.to_string()) {
                files += 1;
            }
            if a != "-" {
                added += a.parse::<i64>().unwrap_or(0);
            }
            if d != "-" {
                removed += d.parse::<i64>().unwrap_or(0);
            }
        }
    }
    let stats = format!(
        "{files} file{}, +{added} -{removed}",
        if files == 1 { "" } else { "s" }
    );
    let short = |rev: &str| {
        git(
            &main,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("--short"),
                OsStr::new(rev),
            ],
        )
        .map(text)
        .unwrap_or_default()
    };
    if kept.len() == 1 {
        let subject = git(
            &main,
            &[
                OsStr::new("log"),
                OsStr::new("-1"),
                OsStr::new("--format=%s"),
                OsStr::new(kept[0].as_str()),
            ],
        )
        .map(text)
        .unwrap_or_default();
        Some(format!("commit: {} {subject}, {stats}", short(&kept[0])))
    } else {
        Some(format!(
            "commits: {}, {}..{}, {stats}",
            kept.len(),
            short(kept.first().unwrap()),
            short(kept.last().unwrap())
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::ScratchIndex;
    use crate::issue::TestDir;
    use std::ffi::OsStr;
    use std::fs;
    use std::process::Command;

    #[test]
    fn scratch_index_skips_an_existing_dir_and_removes_only_its_own() {
        let sand = TestDir::new("scratch-index");
        let repo = sand.0.join("repo");
        fs::create_dir(&repo).unwrap();
        let init = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q"])
            .output()
            .unwrap();
        assert!(init.status.success());
        crate::test_git::disable_git_maintenance(&repo, || Command::new("git")).unwrap();
        let taken = repo
            .join(".git")
            .join(format!("loop-report-index.{}.0", std::process::id()));
        fs::create_dir(&taken).unwrap();
        fs::write(taken.join("sentinel"), b"keep").unwrap();
        let dir;
        {
            let index = ScratchIndex::new(&repo).unwrap();
            dir = index.dir.clone();
            assert_eq!(
                dir.file_name().unwrap(),
                OsStr::new(&format!("loop-report-index.{}.1", std::process::id()))
            );
            assert!(
                index
                    .run(&repo, &[OsStr::new("read-tree"), OsStr::new("--empty")])
                    .is_some()
            );
        }
        assert!(!dir.exists());
        assert!(taken.join("sentinel").is_file());
    }
}

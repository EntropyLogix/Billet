use super::git;
use super::{CODE_EXCLUDE, Close, CloseResult, ConflictMode, Steps, refuse_lines};
use crate::{issue, os_from_bytes, quote, text};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub(super) fn conflict_file(ctx: &Close, suffix: &str) -> PathBuf {
    ctx.conflict_file.with_file_name(format!(
        "{}{}",
        ctx.conflict_file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy(),
        suffix
    ))
}

pub(super) fn conflict_refusal(ctx: &Close, message: &[u8], next: Option<Vec<u8>>) -> u8 {
    let next = next.unwrap_or_else(|| {
        format!(
            "Next: a person restores the accepted code or returns it with blt rework {} --reason TEXT",
            ctx.issue.id
        )
        .into_bytes()
    });
    refuse_lines(message, &[next])
}

pub(super) fn gitlink_refusal(ctx: &Close) -> u8 {
    refuse_lines(
        &format!(
            "{} touches a gitlink (submodule); the closer stops.",
            ctx.issue.id
        )
        .into_bytes(),
        &[format!(
            "Next: a person checks and handles the gitlink case for {} by hand",
            ctx.issue.id
        )
        .into_bytes()],
    )
}

pub(super) fn gitlink_handoff(ctx: &Close) -> u8 {
    let marker = conflict_file(ctx, ".gitlink");
    if super::gates::save_gate_state(&marker, &[b"gitlink"]).is_err() {
        return refuse_lines(
            &format!(
                "the gitlink stop of {} could not be saved: {}",
                ctx.issue.id,
                marker.display()
            )
            .into_bytes(),
            &[b"Next: fix the save error, then run this command again".to_vec()],
        );
    }
    gitlink_refusal(ctx)
}

pub(super) enum Gitlink {
    Found,
    Clear,
    Failed,
}

pub(super) fn gitlink_index(worktree: &Path) -> Gitlink {
    let Some(out) = git::out(
        worktree,
        &[OsStr::new("ls-files"), OsStr::new("--unmerged")],
    ) else {
        return Gitlink::Failed;
    };
    if !out.status.success() {
        return Gitlink::Failed;
    }
    if text::lines(&out.stdout).any(|line| line.starts_with(b"160000 ")) {
        return Gitlink::Found;
    }
    Gitlink::Clear
}

fn gitlink_change(main: &Path, a: &[u8], b: &[u8]) -> Gitlink {
    let Some(out) = git::out(
        main,
        &[
            OsStr::new("diff-tree"),
            OsStr::new("-r"),
            OsStr::new("--raw"),
            OsStr::new("--no-renames"),
            OsStr::new("--ignore-submodules=none"),
            os_from_bytes(a).as_os_str(),
            os_from_bytes(b).as_os_str(),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    ) else {
        return Gitlink::Failed;
    };
    if !out.status.success() {
        return Gitlink::Failed;
    }
    let octal = |s: &[u8]| s.len() == 6 && s.iter().all(|b| (b'0'..=b'7').contains(b));
    let found = text::lines(&out.stdout).any(|line| {
        let Some(rest) = line.strip_prefix(b":") else {
            return false;
        };
        if let Some(rest) = rest.strip_prefix(b"160000 ") {
            return rest.len() > 6 && octal(&rest[..6]) && rest[6] == b' ';
        }
        rest.len() > 13 && octal(&rest[..6]) && rest[6] == b' ' && rest[7..].starts_with(b"160000 ")
    });
    if found {
        Gitlink::Found
    } else {
        Gitlink::Clear
    }
}

pub(super) fn check_gitlink_change(ctx: &Close, a: &[u8], b: &[u8]) -> CloseResult<()> {
    match gitlink_change(&ctx.main, a, b) {
        Gitlink::Found => Err(gitlink_handoff(ctx)),
        Gitlink::Clear => Ok(()),
        Gitlink::Failed => Err(refuse_lines(
            &format!(
                "the change of {} could not be checked for gitlinks.",
                ctx.issue.id
            )
            .into_bytes(),
            &[format!("Next: a person checks the git error for {}", ctx.issue.id).into_bytes()],
        )),
    }
}

fn conflict_snapshot(
    git_dir: &Path,
    worktree: &Path,
    old_tip: &[u8],
    onto: &[u8],
) -> Option<Vec<u8>> {
    let rebase = git_dir.join("rebase-merge");
    let orig = std::fs::read(rebase.join("orig-head")).ok()?;
    let target = std::fs::read(rebase.join("onto")).ok()?;
    let orig = issue::strip_git_terminator(&orig).to_vec();
    let target = issue::strip_git_terminator(&target).to_vec();
    if orig != old_tip || target != onto {
        return None;
    }
    let stopped = git::line(
        worktree,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("-q"),
            OsStr::new("--verify"),
            OsStr::new("REBASE_HEAD^{commit}"),
        ],
    )?;
    let entries = git::out(
        worktree,
        &[
            OsStr::new("-c"),
            OsStr::new("core.quotePath=true"),
            OsStr::new("ls-files"),
            OsStr::new("--unmerged"),
        ],
    )
    .filter(|out| out.status.success())?;
    if entries.stdout.is_empty() {
        return None;
    }
    let mut input = orig;
    input.push(b'\n');
    input.extend_from_slice(&stopped);
    input.push(b'\n');
    let mut entries = entries.stdout;
    while entries.last() == Some(&b'\n') {
        entries.pop();
    }
    input.extend_from_slice(&entries);
    input.push(b'\n');
    let digest = git::hash_text(worktree, &input)?;
    let mut key = target;
    key.push(b':');
    key.extend_from_slice(&digest);
    Some(key)
}

fn fold_path(raw: &[u8], fold: bool) -> Vec<u8> {
    let mut path = raw;
    if path.first() == Some(&b'"') && path.len() >= 2 {
        path = &path[1..path.len() - 1];
    } else if path.first() == Some(&b'"') {
        path = &path[1..];
    }
    let mut path = path.to_vec();
    if path.last() == Some(&b'/') {
        path.pop();
    }
    if fold {
        for byte in &mut path {
            byte.make_ascii_lowercase();
        }
    }
    path
}

fn strip_last_segment(path: &mut Vec<u8>) -> bool {
    match path.iter().rposition(|b| *b == b'/') {
        Some(index) => {
            path.truncate(index);
            true
        }
        None => false,
    }
}

fn strip_conflict_suffix(name: &mut Vec<u8>) -> bool {
    let Some(tilde) = name.iter().rposition(|b| *b == b'~') else {
        return false;
    };
    if name[tilde + 1..].iter().any(|b| *b == b'/' || *b == b'~') {
        return false;
    }
    name.truncate(tilde);
    true
}

struct IgnoredScan {
    below: BTreeMap<Vec<u8>, Vec<u8>>,
    ignored: BTreeMap<Vec<u8>, Vec<u8>>,
    conflict_name: BTreeMap<Vec<u8>, Vec<u8>>,
    added: BTreeSet<Vec<u8>>,
    destinations: BTreeSet<Vec<u8>>,
    sources: BTreeSet<Vec<u8>>,
}

impl IgnoredScan {
    fn check(&self, path: &[u8], risky: &mut Option<Vec<u8>>) {
        if risky.is_some() {
            return;
        }
        if let Some(raw) = self.below.get(path) {
            *risky = Some(raw.clone());
            return;
        }
        if let Some(raw) = self.conflict_name.get(path) {
            *risky = Some(raw.clone());
            return;
        }
        let mut parent = path.to_vec();
        while strip_last_segment(&mut parent) {
            if let Some(raw) = self.ignored.get(&parent) {
                *risky = Some(raw.clone());
                return;
            }
        }
    }
}

fn ignored_paths_safe(worktree: &Path, from: &[u8], to: &[u8]) -> CloseResult<bool> {
    let ignored = git::out(
        worktree,
        &[
            OsStr::new("-c"),
            OsStr::new("core.quotePath=true"),
            OsStr::new("ls-files"),
            OsStr::new("--others"),
            OsStr::new("--ignored"),
            OsStr::new("--exclude-standard"),
        ],
    )
    .filter(|out| out.status.success())
    .ok_or(2)?;
    if ignored.stdout.is_empty() {
        return Ok(true);
    }
    let ignore_case = git::line(
        worktree,
        &[
            OsStr::new("config"),
            OsStr::new("--bool"),
            OsStr::new("--default"),
            OsStr::new("false"),
            OsStr::new("--get"),
            OsStr::new("core.ignoreCase"),
        ],
    )
    .ok_or(2)?;
    let fold = ignore_case == b"true";
    let path_changes = |a: &[u8], b: &[u8]| -> CloseResult<Vec<u8>> {
        git::out(
            worktree,
            &[
                OsStr::new("-c"),
                OsStr::new("core.quotePath=true"),
                OsStr::new("diff"),
                OsStr::new("--name-status"),
                OsStr::new("--no-renames"),
                OsStr::new("--no-relative"),
                OsStr::new("--no-ext-diff"),
                OsStr::new("--no-color"),
                OsStr::new("--ignore-submodules=none"),
                os_from_bytes(a).as_os_str(),
                os_from_bytes(b).as_os_str(),
                OsStr::new("--"),
            ],
        )
        .filter(|out| out.status.success())
        .map(|out| out.stdout)
        .ok_or(2)
    };
    let checkout_paths = path_changes(from, to)?;
    let bases = git::line(
        worktree,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--all"),
            os_from_bytes(from).as_os_str(),
            os_from_bytes(to).as_os_str(),
        ],
    )
    .ok_or(2)?;
    let mut target_paths = Vec::new();
    for base in text::lines(&bases) {
        let changes = path_changes(base, to)?;
        target_paths.extend_from_slice(&changes);
    }
    let range = format!(
        "{}..{}",
        String::from_utf8_lossy(to),
        String::from_utf8_lossy(from)
    );
    let replay_paths = git::out(
        worktree,
        &[
            OsStr::new("-c"),
            OsStr::new("core.quotePath=true"),
            OsStr::new("log"),
            OsStr::new("--format="),
            OsStr::new("--name-status"),
            OsStr::new("--diff-merges=separate"),
            OsStr::new("--no-renames"),
            OsStr::new("--no-notes"),
            OsStr::new("--no-show-signature"),
            OsStr::new("--no-relative"),
            OsStr::new("--no-ext-diff"),
            OsStr::new("--no-color"),
            OsStr::new("--ignore-submodules=none"),
            git::os(&range).as_os_str(),
            OsStr::new("--"),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| out.stdout)
    .ok_or(2)?;
    let mut scan = IgnoredScan {
        below: BTreeMap::new(),
        ignored: BTreeMap::new(),
        conflict_name: BTreeMap::new(),
        added: BTreeSet::new(),
        destinations: BTreeSet::new(),
        sources: BTreeSet::new(),
    };
    let mut risky = None;
    for raw in text::lines(&ignored.stdout) {
        let path = fold_path(raw, fold);
        scan.ignored.insert(path.clone(), raw.to_vec());
        let mut p = path;
        loop {
            scan.below.insert(p.clone(), raw.to_vec());
            let mut name = p.clone();
            while strip_conflict_suffix(&mut name) {
                scan.conflict_name.insert(name.clone(), raw.to_vec());
            }
            if !strip_last_segment(&mut p) {
                break;
            }
        }
    }
    for (phase, paths) in [
        ("checkout", &checkout_paths),
        ("target", &target_paths),
        ("replay", &replay_paths),
    ] {
        for line in text::lines(paths) {
            if line.is_empty() {
                continue;
            }
            let mut fields = line.split(|b| *b == b'\t');
            let status = fields.next().unwrap_or_default();
            let Some(raw) = fields.next() else {
                continue;
            };
            let path = fold_path(raw, fold);
            if phase != "target" {
                scan.check(&path, &mut risky);
            }
            if phase == "checkout" {
                continue;
            }
            if status == b"A" {
                scan.added.insert(path.clone());
                scan.destinations.insert(Vec::new());
                let mut p = path;
                while strip_last_segment(&mut p) {
                    if scan.below.contains_key(&p) {
                        scan.destinations.insert(p.clone());
                    }
                }
            } else if status == b"D" {
                let mut p = path;
                while strip_last_segment(&mut p) {
                    scan.sources.insert(p.clone());
                }
            }
        }
    }
    if risky.is_none() {
        for added in &scan.added {
            let mut src = added.clone();
            while strip_last_segment(&mut src) {
                if !scan.sources.contains(&src) {
                    continue;
                }
                let tail = &added[src.len()..];
                for dst in &scan.destinations {
                    if dst == &src {
                        continue;
                    }
                    let moved = if dst.is_empty() {
                        tail[1..].to_vec()
                    } else {
                        let mut path = dst.clone();
                        path.extend_from_slice(tail);
                        path
                    };
                    scan.check(&moved, &mut risky);
                }
            }
        }
    }
    if let Some(raw) = risky {
        let mut err = std::io::stderr().lock();
        let _ = err.write_all(b"Ignored path at risk: ");
        let _ = err.write_all(&raw);
        let _ = err.write_all(b"\n");
        return Ok(false);
    }
    Ok(true)
}

pub(super) fn rebase(ctx: &mut Close, key: Option<&[u8]>) -> CloseResult<()> {
    ctx.conflict_mode = Some(ConflictMode::Rebase);
    ctx.close_checks()?;
    let close_cmd = ctx.close_command();
    let rebase_next = format!(
        "Next: run {} and do the steps it prints",
        String::from_utf8_lossy(&close_cmd)
    )
    .into_bytes();
    let retry_next = format!(
        "Next: run {} --rebase, show any new conflict, and wait for a new yes before a fix",
        String::from_utf8_lossy(&close_cmd)
    )
    .into_bytes();
    if ctx.issue.status != "review" || ctx.steps != Steps::Branch {
        return Err(refuse_lines(
            b"the closer can rebase only a linked branch for an issue in review.",
            &[rebase_next],
        ));
    }
    if !matches!(ctx.start, 2 | 3) || !ctx.worktree_path.is_dir() {
        return Err(refuse_lines(
            &format!(
                "{} is not ready to rebase: the worktree must exist and the code must be committed and not merged.",
                ctx.issue.id
            )
            .into_bytes(),
            &[rebase_next],
        ));
    }
    let dirty_status = git::out(
        &ctx.worktree_path,
        &[OsStr::new("status"), OsStr::new("--porcelain")],
    )
    .filter(|out| out.status.success())
    .ok_or(2)?;
    if !dirty_status.stdout.is_empty() {
        return Err(refuse_lines(
            &format!(
                "the worktree of {} has uncommitted changes: {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.worktree)
            )
            .into_bytes(),
            &[rebase_next],
        ));
    }
    let rebase_git = git::line(
        &ctx.worktree_path,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .ok_or(2)?;
    let rebase_git = git::bytes_path(&rebase_git);
    ctx.conflict_old_tip = ctx.branch_tip.clone();
    let target_ref = format!(
        "refs/heads/{}^{{commit}}",
        String::from_utf8_lossy(&ctx.main_branch)
    );
    ctx.conflict_onto = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--verify"),
            git::os(&target_ref).as_os_str(),
        ],
    )
    .ok_or(2)?;
    ctx.conflict_attempt = Vec::new();
    let mut rebase_action = "rebase";
    ctx.conflict_old_base = if ctx.found_base.is_empty() {
        super::proof::closer_lines(ctx, "Change base")
            .last()
            .cloned()
            .unwrap_or_default()
    } else {
        ctx.found_base.clone()
    };
    if key.is_some() {
        let key = key.unwrap_or_default();
        let key_target = key.split(|b| *b == b':').next().unwrap_or_default();
        if key_target != &ctx.conflict_onto[..] {
            return Err(refuse_lines(
                &format!(
                    "the target of {} moved after the conflict was shown.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[retry_next],
            ));
        }
        if ctx.start != 2 {
            return Err(refuse_lines(
                &format!(
                    "{} is not ready for --approve-conflict: the branch does not need a rebase.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[rebase_next],
            ));
        }
        let verify = |commit: &[u8]| {
            git::silent(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&format!("{}^{{commit}}", String::from_utf8_lossy(commit))).as_os_str(),
                ],
            )
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
                == Some(commit.to_vec())
        };
        let last_change = super::proof::closer_lines(ctx, "Change")
            .last()
            .cloned()
            .unwrap_or_default();
        if ctx.conflict_old_base.is_empty()
            || ctx.conflict_old_tip.is_empty()
            || ctx.conflict_old_base == ctx.conflict_old_tip
            || !verify(&ctx.conflict_old_base)
            || !verify(&ctx.conflict_old_tip)
            || git::change_of(&ctx.main, &ctx.conflict_old_base, &ctx.conflict_old_tip).as_deref()
                != Some(&last_change[..])
        {
            return Err(conflict_refusal(
                ctx,
                &format!(
                    "{} has no accepted commit range on {} that --approve-conflict can save.",
                    ctx.issue.id,
                    String::from_utf8_lossy(&ctx.branch)
                )
                .into_bytes(),
                None,
            ));
        }
        rebase_action = "retry";
    }
    match ignored_paths_safe(
        &ctx.worktree_path,
        &ctx.conflict_old_tip,
        &ctx.conflict_onto,
    ) {
        Ok(true) => {}
        Ok(false) => {
            return Err(refuse_lines(
                &format!(
                    "the {rebase_action} of {} could replace an ignored file.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[format!(
                    "Next: move the ignored file out of {}, then run this command again",
                    String::from_utf8_lossy(&quote(&ctx.worktree, false))
                )
                .into_bytes()],
            ));
        }
        Err(_) => {
            return Err(refuse_lines(
                &format!(
                    "the ignored files of {} could not be checked.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[format!(
                    "Next: a person checks git status in {}",
                    String::from_utf8_lossy(&quote(&ctx.worktree, false))
                )
                .into_bytes()],
            ));
        }
    }
    if key.is_some() {
        check_gitlink_change(
            ctx,
            &ctx.conflict_old_base.clone(),
            &ctx.conflict_old_tip.clone(),
        )?;
        ctx.conflict_attempt = super::gates::new_gate_check(&ctx.conflict_file).map_err(|_| {
            conflict_refusal(
                ctx,
                &format!(
                    "the conflict approval of {} could not be saved: {}",
                    ctx.issue.id,
                    ctx.conflict_file.display()
                )
                .into_bytes(),
                Some(b"Next: fix the save error, then run this command again".to_vec()),
            )
        })?;
    }
    let reflog_action = format!(
        "blt-loop conflict {}",
        String::from_utf8_lossy(&ctx.conflict_attempt)
    );
    let mut cmd = git::git(&ctx.worktree_path).ok_or(2)?;
    cmd.args([
        OsStr::new("-c"),
        OsStr::new("core.logAllRefUpdates=true"),
        OsStr::new("-c"),
        OsStr::new("rerere.enabled=false"),
        OsStr::new("rebase"),
        OsStr::new("--merge"),
    ]);
    if !ctx.conflict_attempt.is_empty() {
        cmd.arg("--no-update-refs");
    }
    cmd.arg(os_from_bytes(&ctx.conflict_onto).as_os_str())
        .stdout(Stdio::from(std::io::stderr()));
    if !ctx.conflict_attempt.is_empty() {
        cmd.env("GIT_REFLOG_ACTION", &reflog_action);
    }
    let rebased = cmd.status().map(|status| status.success()).unwrap_or(false);
    if rebased {
        if ctx.conflict_attempt.is_empty() {
            return Ok(());
        }
        let restored = git::git(&ctx.worktree_path)
            .and_then(|mut cmd| {
                cmd.env("GIT_REFLOG_ACTION", &reflog_action);
                cmd.args([
                    OsStr::new("reset"),
                    OsStr::new("--keep"),
                    os_from_bytes(&ctx.conflict_old_tip).as_os_str(),
                ])
                .stdout(Stdio::from(std::io::stderr()))
                .status()
                .ok()
            })
            .is_some_and(|status| status.success());
        if !restored {
            return Err(refuse_lines(
                &format!(
                    "the branch of {} could not be restored after the retry.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[format!(
                    "Next: a person checks git status in {}",
                    String::from_utf8_lossy(&quote(&ctx.worktree, false))
                )
                .into_bytes()],
            ));
        }
        return Err(refuse_lines(
            &format!(
                "the retry of {} did not stop at the conflict shown before; the branch was restored.",
                ctx.issue.id
            )
            .into_bytes(),
            &[retry_next],
        ));
    }
    let rebase_dir = rebase_git.join("rebase-merge");
    let conflict_key = conflict_snapshot(
        &rebase_git,
        &ctx.worktree_path,
        &ctx.conflict_old_tip,
        &ctx.conflict_onto,
    )
    .unwrap_or_default();
    if rebase_dir.is_dir() {
        match gitlink_index(&ctx.worktree_path) {
            Gitlink::Clear => {}
            index => {
                let aborted = git::git(&ctx.worktree_path)
                    .and_then(|mut cmd| {
                        if !ctx.conflict_attempt.is_empty() {
                            cmd.env("GIT_REFLOG_ACTION", &reflog_action);
                        }
                        cmd.args([OsStr::new("rebase"), OsStr::new("--abort")])
                            .stdout(Stdio::from(std::io::stderr()))
                            .status()
                            .ok()
                    })
                    .is_some_and(|status| status.success());
                if !aborted {
                    return Err(refuse_lines(
                        &format!("the rebase of {} could not be aborted.", ctx.issue.id)
                            .into_bytes(),
                        &[format!(
                            "Next: a person checks git status in {}",
                            String::from_utf8_lossy(&quote(&ctx.worktree, false))
                        )
                        .into_bytes()],
                    ));
                }
                if matches!(index, Gitlink::Found) {
                    return Err(gitlink_handoff(ctx));
                }
                return Err(refuse_lines(
                    &format!(
                        "the conflicts of {} could not be checked for gitlinks.",
                        ctx.issue.id
                    )
                    .into_bytes(),
                    &[
                        format!("Next: a person checks the git error for {}", ctx.issue.id)
                            .into_bytes(),
                    ],
                ));
            }
        }
    }
    let current_onto = git::silent(
        &ctx.main,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("-q"),
            OsStr::new("--verify"),
            git::os(&target_ref).as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
    .unwrap_or_default();
    if !ctx.conflict_attempt.is_empty()
        && !conflict_key.is_empty()
        && current_onto == ctx.conflict_onto
        && key == Some(&conflict_key[..])
    {
        let approval = format!(
            "{} {} {} {}",
            String::from_utf8_lossy(&ctx.conflict_old_base),
            String::from_utf8_lossy(&ctx.conflict_old_tip),
            String::from_utf8_lossy(&ctx.conflict_onto),
            String::from_utf8_lossy(&ctx.conflict_attempt)
        );
        super::gates::save_gate_state(&ctx.conflict_file, &[approval.as_bytes()])
            .map_err(|_| {
                refuse_lines(
                    &format!(
                        "the conflict approval of {} could not be saved: {}",
                        ctx.issue.id,
                        ctx.conflict_file.display()
                    )
                    .into_bytes(),
                    &[format!(
                        "Next: a person aborts the rebase in {}, fixes the save error, then starts this step again",
                        String::from_utf8_lossy(&quote(&ctx.worktree, false))
                    )
                    .into_bytes()],
                )
            })?;
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(b"Conflict: approval saved\n");
        let _ = out.write_all(
            format!(
                "Next: follow the conflict fix steps; after the rebase ends, run {} --check-base to check the gates\n",
                String::from_utf8_lossy(&close_cmd)
            )
            .as_bytes(),
        );
        return Ok(());
    }
    if !conflict_key.is_empty() || (!ctx.conflict_attempt.is_empty() && rebase_dir.is_dir()) {
        let aborted = git::git(&ctx.worktree_path)
            .and_then(|mut cmd| {
                if !ctx.conflict_attempt.is_empty() {
                    cmd.env("GIT_REFLOG_ACTION", &reflog_action);
                }
                cmd.args([OsStr::new("rebase"), OsStr::new("--abort")])
                    .stdout(Stdio::from(std::io::stderr()))
                    .status()
                    .ok()
            })
            .is_some_and(|status| status.success());
        if !aborted {
            return Err(refuse_lines(
                &format!("the rebase of {} could not be aborted.", ctx.issue.id).into_bytes(),
                &[format!(
                    "Next: a person checks git status in {}",
                    String::from_utf8_lossy(&quote(&ctx.worktree, false))
                )
                .into_bytes()],
            ));
        }
    }
    if !ctx.conflict_attempt.is_empty() && conflict_key.is_empty() {
        return Err(refuse_lines(
            &format!(
                "the retry of {} did not stop at the conflict shown before.",
                ctx.issue.id
            )
            .into_bytes(),
            &[retry_next],
        ));
    }
    if conflict_key.is_empty() {
        return Err(refuse_lines(
            &format!(
                "the rebase of {} failed without a conflict key.",
                ctx.issue.id
            )
            .into_bytes(),
            &[format!(
                "Next: a person checks git status in {}",
                String::from_utf8_lossy(&quote(&ctx.worktree, false))
            )
            .into_bytes()],
        ));
    }
    if current_onto != ctx.conflict_onto {
        return Err(refuse_lines(
            &format!("the target of {} moved during the rebase.", ctx.issue.id).into_bytes(),
            &[retry_next],
        ));
    }
    if !ctx.conflict_old_base.is_empty() {
        check_gitlink_change(
            ctx,
            &ctx.conflict_old_base.clone(),
            &ctx.conflict_old_tip.clone(),
        )?;
    }
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(b"Conflict key: ");
    let _ = err.write_all(&conflict_key);
    let _ = err.write_all(b"\n");
    drop(err);
    let approve_next = format!(
        "Next: show this conflict and wait for a yes for it, then run {} --approve-conflict {}",
        String::from_utf8_lossy(&close_cmd),
        String::from_utf8_lossy(&conflict_key)
    )
    .into_bytes();
    if !ctx.conflict_attempt.is_empty() {
        return Err(refuse_lines(
            &format!(
                "the retry of {} stopped at a different conflict; the rebase was aborted.",
                ctx.issue.id
            )
            .into_bytes(),
            &[approve_next],
        ));
    }
    Err(refuse_lines(
        &format!(
            "the rebase of {} stopped at a conflict and was aborted.",
            ctx.issue.id
        )
        .into_bytes(),
        &[approve_next],
    ))
}

fn rebase_finished(ctx: &Close) -> bool {
    let Some(out) = git::out(
        &ctx.worktree_path,
        &[
            OsStr::new("reflog"),
            OsStr::new("show"),
            OsStr::new("--format=%H %gs"),
            OsStr::new("HEAD"),
        ],
    )
    .filter(|out| out.status.success()) else {
        return false;
    };
    let finish = format!(
        "{} rebase (finish): returning to refs/heads/{}",
        String::from_utf8_lossy(&ctx.branch_tip),
        String::from_utf8_lossy(&ctx.branch)
    );
    let start = format!(
        "{} blt-loop conflict {} (start): checkout {}",
        String::from_utf8_lossy(&ctx.conflict_onto),
        String::from_utf8_lossy(&ctx.conflict_attempt),
        String::from_utf8_lossy(&ctx.conflict_onto)
    );
    let action = format!(
        "blt-loop conflict {}",
        String::from_utf8_lossy(&ctx.conflict_attempt)
    );
    let mut lines = text::lines(&out.stdout);
    if lines.next() != Some(finish.as_bytes()) {
        return false;
    }
    for line in lines {
        if line == start.as_bytes() {
            return true;
        }
        let text = match line.iter().position(|b| *b == b' ') {
            Some(space) => &line[space + 1..],
            None => line,
        };
        let rebase_step = text.strip_prefix(b"rebase (").is_some_and(|rest| {
            rest.starts_with(b"continue): ")
                || rest.starts_with(b"pick): ")
                || rest.starts_with(b"fast-forward): ")
                || rest.starts_with(b"skip): ")
        });
        let action_step = text.strip_prefix(action.as_bytes()).is_some_and(|rest| {
            rest.starts_with(b" (pick): ") || rest.starts_with(b" (fast-forward): ")
        });
        if !rebase_step && !action_step {
            return false;
        }
    }
    false
}

pub(super) fn conflict_gates(ctx: &mut Close, flag: &[u8], check: &[u8]) -> CloseResult<()> {
    if !ctx.worktree_path.is_dir() {
        return Err(refuse_lines(
            &format!(
                "the worktree of {} is missing: {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.worktree)
            )
            .into_bytes(),
            &[format!(
                "Next: a person checks the worktree of {}, then runs {} close {} --check-base again",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    let gates_head =
        git::line(&ctx.main, &[OsStr::new("rev-parse"), OsStr::new("HEAD")]).ok_or(2)?;
    if gates_head != ctx.conflict_onto {
        return Err(refuse_lines(
            &format!(
                "{} moved after the conflict fix of {} was approved.",
                String::from_utf8_lossy(&ctx.main_branch),
                ctx.issue.id
            )
            .into_bytes(),
            &[format!(
                "Next: a person checks {}, then returns the issue with blt rework {} --reason TEXT or integrates the code by hand",
                String::from_utf8_lossy(&ctx.main_branch),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    let expected_pending = format!(
        "{} {}",
        String::from_utf8_lossy(check),
        String::from_utf8_lossy(&ctx.branch_tip)
    );
    if flag == b"--gates-passed" && ctx.conflict_pending != expected_pending.as_bytes() {
        return Err(refuse_lines(
            &format!("the gates of {} were not checked for this conflict fix.", ctx.issue.id)
                .into_bytes(),
            &[format!(
                "Next: run {} close {} --check-base after the last rebase, then run the gates and use the new save command",
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    if !rebase_finished(ctx) {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the branch of {} did not finish its approved rebase.",
                ctx.issue.id
            )
            .into_bytes(),
            None,
        ));
    }
    let save_failed = format!(
        "the gate state of {} could not be saved: {}",
        ctx.issue.id,
        ctx.conflict_file.display()
    )
    .into_bytes();
    if flag == b"--check-base" {
        let approval = ctx.conflict_approval.clone();
        let check = super::gates::new_gate_check(&ctx.conflict_file)
            .and_then(|token| {
                let pending = format!(
                    "{} {}",
                    String::from_utf8_lossy(&token),
                    String::from_utf8_lossy(&ctx.branch_tip)
                );
                super::gates::save_gate_state(
                    &ctx.conflict_file,
                    &[approval.as_slice(), pending.as_bytes()],
                )
                .map(|_| token)
            })
            .map_err(|_| refuse_lines(&save_failed, &[b"Next: run this command again".to_vec()]))?;
        println!("Gates: run again");
        super::gates::gate_save_command(&ctx.close_command(), &check);
        return Ok(());
    }
    let approval = ctx.conflict_approval.clone();
    let tip = ctx.branch_tip.clone();
    super::gates::save_gate_state(
        &ctx.conflict_file,
        &[approval.as_slice(), b"", tip.as_slice()],
    )
    .map_err(|_| refuse_lines(&save_failed, &[b"Next: run this command again".to_vec()]))?;
    println!("Gates: saved");
    Ok(())
}

pub(super) fn checks(ctx: &mut Close, tip: &[u8]) -> CloseResult<()> {
    let text_in = std::fs::read(&ctx.conflict_file).map_err(|_| 2)?;
    if !text_in.ends_with(b"\n") {
        return Err(2);
    }
    let first = text::lines(&text_in).next().unwrap_or_default();
    let mut fields = first
        .split(|b| *b == b' ')
        .filter(|field| !field.is_empty());
    let mut take = || fields.next().map(<[u8]>::to_vec).unwrap_or_default();
    ctx.conflict_old_base = take();
    ctx.conflict_old_tip = take();
    ctx.conflict_onto = take();
    ctx.conflict_attempt = fields
        .by_ref()
        .map(|field| field.to_vec())
        .collect::<Vec<_>>()
        .join(&b" "[..]);
    let mut lines = text::lines(&text_in);
    let _ = lines.next();
    ctx.conflict_pending = lines.next().map(<[u8]>::to_vec).unwrap_or_default();
    ctx.conflict_passed = lines.next().map(<[u8]>::to_vec).unwrap_or_default();
    if ctx.conflict_attempt.is_empty()
        || !ctx
            .conflict_attempt
            .iter()
            .all(|b| b.is_ascii_alphanumeric())
    {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the saved conflict approval of {} cannot be read.",
                ctx.issue.id
            )
            .into_bytes(),
            None,
        ));
    }
    ctx.conflict_approval = format!(
        "{} {} {} {}",
        String::from_utf8_lossy(&ctx.conflict_old_base),
        String::from_utf8_lossy(&ctx.conflict_old_tip),
        String::from_utf8_lossy(&ctx.conflict_onto),
        String::from_utf8_lossy(&ctx.conflict_attempt)
    )
    .into_bytes();
    for commit in [
        ctx.conflict_old_base.clone(),
        ctx.conflict_old_tip.clone(),
        ctx.conflict_onto.clone(),
    ] {
        let verified = !commit.is_empty()
            && git::silent(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&format!("{}^{{commit}}", String::from_utf8_lossy(&commit)))
                        .as_os_str(),
                ],
            )
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
                == Some(commit);
        if !verified {
            return Err(conflict_refusal(
                ctx,
                &format!(
                    "the saved conflict approval of {} cannot be read.",
                    ctx.issue.id
                )
                .into_bytes(),
                None,
            ));
        }
    }
    let last_change = super::proof::closer_lines(ctx, "Change")
        .last()
        .cloned()
        .unwrap_or_default();
    if ctx.conflict_old_base == ctx.conflict_old_tip
        || git::change_of(&ctx.main, &ctx.conflict_old_base, &ctx.conflict_old_tip).as_deref()
            != Some(&last_change[..])
    {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the saved conflict approval of {} no longer matches the accepted change of round {}.",
                ctx.issue.id, ctx.round
            )
            .into_bytes(),
            None,
        ));
    }
    let candidate;
    if !tip.is_empty() {
        candidate = tip.to_vec();
        ctx.branch_tip = tip.to_vec();
    } else if !ctx.conflict_passed.is_empty()
        && git::silent(
            &ctx.main,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("-q"),
                OsStr::new("--verify"),
                git::os(&format!(
                    "{}^{{commit}}",
                    String::from_utf8_lossy(&ctx.conflict_passed)
                ))
                .as_os_str(),
            ],
        )
        .filter(|out| out.status.success())
        .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
            == Some(ctx.conflict_passed.clone())
        && git::quiet(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&ctx.conflict_passed).as_os_str(),
                os_from_bytes(&ctx.main_branch).as_os_str(),
            ],
        ) == Some(0)
    {
        candidate = ctx.conflict_passed.clone();
    } else {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the branch of {} is gone, and no passed conflict fix of {} is on {}.",
                ctx.issue.id,
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.main_branch)
            )
            .into_bytes(),
            None,
        ));
    }
    check_gitlink_change(
        ctx,
        &ctx.conflict_old_base.clone(),
        &ctx.conflict_old_tip.clone(),
    )?;
    check_gitlink_change(ctx, &ctx.conflict_onto.clone(), &candidate.clone())?;
    if ctx.issue.status == "review" {
        match ctx.conflict_mode {
            Some(ConflictMode::Gate) | Some(ConflictMode::Finish) => {}
            _ => {
                return Err(refuse_lines(
                    &format!("a conflict fix of {} is in progress.", ctx.issue.id).into_bytes(),
                    &[format!(
                        "Next: finish the rebase in {}, then run {} close {} --check-base; after the merge run {} close {} --finish-conflict --summary TEXT",
                        String::from_utf8_lossy(&quote(&ctx.worktree, false)),
                        String::from_utf8_lossy(&ctx.loop_command()),
                        ctx.issue.id,
                        String::from_utf8_lossy(&ctx.loop_command()),
                        ctx.issue.id
                    )
                    .into_bytes()],
                ));
            }
        }
    }
    if git::quiet_silent(
        &ctx.main,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            os_from_bytes(&ctx.conflict_onto).as_os_str(),
            os_from_bytes(&candidate).as_os_str(),
        ],
    ) != Some(0)
    {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the conflict fix of {} is not on top of the approved commit of {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.main_branch)
            )
            .into_bytes(),
            None,
        ));
    }
    let range = format!(
        "{}..{}",
        String::from_utf8_lossy(&ctx.conflict_onto),
        String::from_utf8_lossy(&candidate)
    );
    let merges = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-list"),
            OsStr::new("--merges"),
            git::os(&range).as_os_str(),
        ],
    )
    .ok_or(2)?;
    if !merges.is_empty() {
        return Err(conflict_refusal(
            ctx,
            &format!("the conflict fix of {} has a merge commit.", ctx.issue.id).into_bytes(),
            None,
        ));
    }
    if ctx.worktree_path.is_dir() {
        let dirty_status = git::out(
            &ctx.worktree_path,
            &[OsStr::new("status"), OsStr::new("--porcelain")],
        )
        .filter(|out| out.status.success())
        .ok_or(2)?;
        if !dirty_status.stdout.is_empty() {
            return Err(conflict_refusal(
                ctx,
                &format!(
                    "{} has uncommitted changes.",
                    String::from_utf8_lossy(&quote(&ctx.worktree, false))
                )
                .into_bytes(),
                None,
            ));
        }
    }
    let merged = git::quiet(
        &ctx.main,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            os_from_bytes(&candidate).as_os_str(),
            os_from_bytes(&ctx.main_branch).as_os_str(),
        ],
    ) == Some(0);
    if merged {
        let target = format!("refs/heads/{}", String::from_utf8_lossy(&ctx.main_branch));
        let first_parents = git::line(
            &ctx.main,
            &[
                OsStr::new("rev-list"),
                OsStr::new("--first-parent"),
                git::os(&target).as_os_str(),
            ],
        )
        .unwrap_or_default();
        if !text::lines(&first_parents).any(|line| line == &candidate[..]) {
            return Err(conflict_refusal(
                ctx,
                &format!(
                    "the conflict fix of {} is not on the first-parent history of {}.",
                    ctx.issue.id,
                    String::from_utf8_lossy(&ctx.main_branch)
                )
                .into_bytes(),
                None,
            ));
        }
    }
    if !ctx.worktree_path.is_dir() && !merged {
        return Err(conflict_refusal(
            ctx,
            &format!(
                "the worktree of {} is missing, and the conflict fix is not on {}: {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.main_branch),
                String::from_utf8_lossy(&ctx.worktree)
            )
            .into_bytes(),
            None,
        ));
    }
    if ctx.conflict_mode != Some(ConflictMode::Gate)
        && (ctx.conflict_passed.is_empty() || ctx.conflict_passed != candidate)
    {
        return Err(refuse_lines(
            &format!("the gates of {} were not checked for this conflict fix.", ctx.issue.id)
                .into_bytes(),
            &[format!(
                "Next: run {} close {} --check-base, run the gates, and save the pass with the command it prints",
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    if ctx.issue.status == "closed" && !merged {
        return Err(ctx.closed_before_integration());
    }
    ctx.found_base = ctx.conflict_onto.clone();
    ctx.found_tip = candidate.clone();
    if tip.is_empty() && !git::worktree_listed(&ctx.main, &ctx.worktree) {
        ctx.removed = b", removed".to_vec();
        ctx.state = format!(
            "merged into {}; the worktree and the branch are removed",
            String::from_utf8_lossy(&ctx.main_branch)
        )
        .into_bytes();
        ctx.start = 6;
        if ctx.issue.status == "closed" {
            ctx.start = 7;
        }
    } else {
        let short = git::line(
            &ctx.main,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("--short"),
                os_from_bytes(&candidate).as_os_str(),
            ],
        )
        .unwrap_or_else(|| candidate.clone());
        ctx.state = format!(
            "the approved conflict fix of round {} ({})",
            ctx.round,
            String::from_utf8_lossy(&short)
        )
        .into_bytes();
        if merged {
            ctx.start = 5;
            if git::worktree_listed(&ctx.main, &ctx.worktree) {
                ctx.start = 4;
            }
        } else {
            ctx.start = 3;
        }
    }
    Ok(())
}

fn conflict_patch(main: &Path, a: &[u8], b: &[u8]) -> CloseResult<Vec<u8>> {
    git::out(
        main,
        &[
            OsStr::new("diff"),
            OsStr::new("--no-color"),
            OsStr::new("--no-ext-diff"),
            OsStr::new("--no-textconv"),
            OsStr::new("--no-renames"),
            OsStr::new("--ignore-submodules=none"),
            OsStr::new("--submodule=short"),
            OsStr::new("--binary"),
            OsStr::new("--full-index"),
            OsStr::new("-U0"),
            os_from_bytes(a).as_os_str(),
            os_from_bytes(b).as_os_str(),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| out.stdout)
    .ok_or(2)
}

pub(super) fn report(ctx: &Close) -> CloseResult<()> {
    let dir = match ctx.handoff.rsplit_once('/') {
        Some((dir, _)) => dir,
        None => "",
    };
    let mut rest = dir;
    let mut check = ctx.issue.root.clone();
    loop {
        let part = match rest.split_once('/') {
            Some((part, _)) => part,
            None => rest,
        };
        check = check.join(part);
        let meta = std::fs::symlink_metadata(&check).map_err(|_| 1u8)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(1);
        }
        match rest.split_once('/') {
            Some((_, tail)) => rest = tail,
            None => break,
        }
    }
    let out_path = ctx.issue.root.join(dir).join("conflict-fix.diff");
    if out_path.is_symlink() {
        return Err(1);
    }
    let git_dir = git::line(
        &ctx.main,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .ok_or(1)?;
    let tmp =
        super::proof::unique_dir(&git::bytes_path(&git_dir), "loop-close-report", 8).ok_or(1)?;
    let result = report_in(ctx, &tmp, &out_path);
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

fn report_in(ctx: &Close, tmp: &Path, out_path: &Path) -> CloseResult<()> {
    let accepted = conflict_patch(&ctx.main, &ctx.conflict_old_base, &ctx.conflict_old_tip)
        .map_err(|_| 1u8)?;
    std::fs::write(tmp.join("accepted.diff"), &accepted).map_err(|_| 1u8)?;
    let merged = conflict_patch(&ctx.main, &ctx.conflict_onto, &ctx.found_tip).map_err(|_| 1u8)?;
    std::fs::write(tmp.join("merged.diff"), &merged).map_err(|_| 1u8)?;
    let delta = git::git(tmp).and_then(|mut cmd| {
        cmd.args([
            OsStr::new("diff"),
            OsStr::new("--no-index"),
            OsStr::new("--no-color"),
            OsStr::new("--no-ext-diff"),
            OsStr::new("--no-textconv"),
            OsStr::new("--no-prefix"),
            OsStr::new("--text"),
            OsStr::new("--"),
            OsStr::new("accepted.diff"),
            OsStr::new("merged.diff"),
        ])
        .output()
        .ok()
    });
    let Some(delta) = delta else {
        return Err(1);
    };
    let same = match delta.status.code() {
        Some(0) => true,
        Some(1) => false,
        _ => return Err(1),
    };
    let mut report = Vec::new();
    report.extend_from_slice(b"Approval: the person said yes in the session.\n");
    report.extend_from_slice(
        format!(
            "Gates: passed for {}\n",
            String::from_utf8_lossy(&ctx.found_tip)
        )
        .as_bytes(),
    );
    report.extend_from_slice(
        format!(
            "Accepted: {}..{}\n",
            String::from_utf8_lossy(&ctx.conflict_old_base),
            String::from_utf8_lossy(&ctx.conflict_old_tip)
        )
        .as_bytes(),
    );
    report.extend_from_slice(
        format!(
            "Merged: {}..{}\n",
            String::from_utf8_lossy(&ctx.conflict_onto),
            String::from_utf8_lossy(&ctx.found_tip)
        )
        .as_bytes(),
    );
    report.push(b'\n');
    if same {
        report.extend_from_slice(b"The accepted patch and the merged patch are the same.\n");
    } else {
        report.extend_from_slice(&delta.stdout);
    }
    std::fs::write(tmp.join("report"), &report).map_err(|_| 1u8)?;
    if out_path.exists() || out_path.is_symlink() {
        let meta = std::fs::symlink_metadata(out_path).map_err(|_| 1u8)?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err(1);
        }
        let existing = std::fs::read(out_path).map_err(|_| 1u8)?;
        return if existing == report { Ok(()) } else { Err(1) };
    }
    let mut stem = out_path.as_os_str().to_os_string();
    stem.push(".");
    let staged = super::proof::unique_prefixed(&stem, 8).ok_or(1)?;
    let written = std::fs::write(&staged, &report);
    if written.is_err() {
        let _ = std::fs::remove_file(&staged);
        return Err(1);
    }
    if std::fs::hard_link(&staged, out_path).is_err() {
        let meta = std::fs::symlink_metadata(out_path).map_err(|_| {
            let _ = std::fs::remove_file(&staged);
            1u8
        })?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            let _ = std::fs::remove_file(&staged);
            return Err(1);
        }
        let existing = std::fs::read(out_path).map_err(|_| {
            let _ = std::fs::remove_file(&staged);
            1u8
        })?;
        if existing != report {
            let _ = std::fs::remove_file(&staged);
            return Err(1);
        }
    }
    let _ = std::fs::remove_file(&staged);
    Ok(())
}

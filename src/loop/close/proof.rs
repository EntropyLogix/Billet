use super::git;
use super::{CODE_EXCLUDE, Close, CloseResult, Gates, refuse_lines};
use crate::{fingerprint, issue, os_from_bytes, path_bytes, quote, text};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};

fn handoff_closer_lines(path: &Path, name: &str) -> Vec<Vec<u8>> {
    let text = std::fs::read(path).unwrap_or_default();
    let last = text::lines(&text)
        .enumerate()
        .filter(|(_, line)| line.starts_with(b"Fingerprint:"))
        .last()
        .map(|(index, _)| index + 1)
        .unwrap_or(0);
    let prefix = format!("{name}: ");
    text::lines(&text)
        .enumerate()
        .filter(|(index, _)| last != 0 && index + 1 > last)
        .filter_map(|(_, line)| line.strip_prefix(prefix.as_bytes()).map(<[u8]>::to_vec))
        .collect()
}

pub(super) fn closer_lines(ctx: &Close, name: &str) -> Vec<Vec<u8>> {
    handoff_closer_lines(&ctx.handoff_path(), name)
}

pub(crate) fn accepted_tree(path: &Path) -> Option<Vec<u8>> {
    handoff_closer_lines(path, "Change tree")
        .pop()
        .filter(|tree| !tree.is_empty())
}

fn closer_line(ctx: &Close, name: &str) -> Vec<u8> {
    closer_lines(ctx, name).last().cloned().unwrap_or_default()
}

pub(super) fn accepted_list(ctx: &Close) -> Vec<Vec<u8>> {
    closer_lines(ctx, "File")
}

pub(super) fn accepted_joined(ctx: &Close) -> Vec<u8> {
    git::joined(&accepted_list(ctx).join(&b"\n"[..]))
}

pub(super) fn audited_gitlink_refs(ctx: &Close) -> (Vec<u8>, Vec<u8>) {
    let base = closer_line(ctx, "Change base");
    let base = if base.is_empty() {
        ctx.base.clone()
    } else {
        base
    };
    let tip = closer_line(ctx, "Change tree");
    let tip = if tip.is_empty() {
        ctx.head0.clone()
    } else {
        tip
    };
    (base, tip)
}

pub(super) fn check_gitlinks_range(
    ctx: &Close,
    merged: &[u8],
    audited_base: &[u8],
    audited_tip: &[u8],
    main_target: &[u8],
) -> CloseResult<()> {
    match git::gitlink_proof(&ctx.main, merged, audited_base, audited_tip, main_target) {
        git::GitlinkProof::Clear => Ok(()),
        git::GitlinkProof::Refused => Err(super::conflict::gitlink_handoff(ctx)),
        git::GitlinkProof::Failed => Err(refuse_lines(
            &format!("the gitlinks of {} could not be checked.", ctx.issue.id).into_bytes(),
            &[format!("Next: a person checks the git error for {}", ctx.issue.id).into_bytes()],
        )),
    }
}

pub(super) fn check_gitlinks(ctx: &Close, merged: &[u8], main_target: &[u8]) -> CloseResult<()> {
    let (base, tip) = audited_gitlink_refs(ctx);
    check_gitlinks_range(ctx, merged, &base, &tip, main_target)
}

fn fingerprint_token(recorded: &[u8], name: &[u8]) -> Option<Vec<u8>> {
    let mut tokens = recorded
        .split(|b| b.is_ascii_whitespace())
        .filter(|token| !token.is_empty());
    while let Some(token) = tokens.next() {
        if token == name {
            return tokens.next().map(<[u8]>::to_vec);
        }
    }
    None
}

fn worktree_diff_matches_recorded(ctx: &Close, base: &[u8]) -> bool {
    let Some(out) = git::out(
        &ctx.main,
        &[
            OsStr::new("diff"),
            OsStr::new("--binary"),
            OsStr::new("--ignore-submodules=none"),
            os_from_bytes(base).as_os_str(),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    ) else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let Some(hashed) = git::hash_stdin(
        &ctx.main,
        &[OsStr::new("hash-object"), OsStr::new("--stdin")],
        &out.stdout,
    ) else {
        return false;
    };
    let Some(token) = fingerprint_token(&ctx.recorded, b"diff") else {
        return false;
    };
    hashed.starts_with(&token)
}

pub(super) fn main_moved_gitlinks(ctx: &Close, merged_tree: &[u8], main_head: &[u8]) -> bool {
    let accepted = worktree_diff_matches_recorded(ctx, main_head);
    let Some(merged) = git::gitlinks(&ctx.main, merged_tree) else {
        return false;
    };
    if merged.is_empty() {
        return true;
    }
    let Some(main_links) = git::gitlinks(&ctx.main, main_head) else {
        return false;
    };
    if accepted {
        return true;
    }
    merged
        .iter()
        .all(|(path, oid)| main_links.get(path) == Some(oid))
}

fn store_change(
    ctx: &Close,
    change: &[u8],
    files: &[u8],
    base_line: Option<&[u8]>,
    tree_line: Option<&[u8]>,
) -> CloseResult<()> {
    let path = ctx.handoff_path();
    let text_in = std::fs::read(&path).unwrap_or_default();
    let last = text::lines(&text_in)
        .enumerate()
        .filter(|(_, line)| line.starts_with(b"Fingerprint:"))
        .last()
        .map(|(index, _)| index + 1)
        .unwrap_or(0);
    let drop_prefixes: [&[u8]; 4] = [b"Change: ", b"Change base: ", b"Change tree: ", b"File: "];
    let mut out = Vec::new();
    for (index, line) in text::lines(&text_in).enumerate() {
        let nr = index + 1;
        if nr > last && drop_prefixes.iter().any(|prefix| line.starts_with(prefix)) {
            continue;
        }
        out.extend_from_slice(line);
        out.push(b'\n');
        if nr == last {
            out.extend_from_slice(b"Change: ");
            out.extend_from_slice(change);
            out.push(b'\n');
            if let Some(base) = base_line.filter(|base| !base.is_empty()) {
                out.extend_from_slice(b"Change base: ");
                out.extend_from_slice(base);
                out.push(b'\n');
            }
            if let Some(tree) = tree_line.filter(|tree| !tree.is_empty()) {
                out.extend_from_slice(b"Change tree: ");
                out.extend_from_slice(tree);
                out.push(b'\n');
            }
            for file in text::lines(files) {
                if file.is_empty() {
                    continue;
                }
                out.extend_from_slice(b"File: ");
                out.extend_from_slice(file);
                out.push(b'\n');
            }
        }
    }
    let tmp = path.with_file_name(format!(
        "{}.loop-tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    let ok = std::fs::write(&tmp, &out).is_ok() && std::fs::rename(&tmp, &path).is_ok();
    if !ok {
        return Err(2);
    }
    Ok(())
}

fn same_change(ctx: &Close, a: &[u8], b: &[u8]) -> bool {
    if git::change_of(&ctx.main, a, b).as_deref() == Some(&ctx.accepted[..]) {
        return true;
    }
    let base_line = closer_line(ctx, "Change base");
    let tree_line = closer_line(ctx, "Change tree");
    if base_line.is_empty() || tree_line.is_empty() {
        return false;
    }
    let Some(old) = git::code_tree(&ctx.main, &base_line) else {
        return false;
    };
    let Some(new) = git::code_tree(&ctx.main, a) else {
        return false;
    };
    let Some(tip) = git::code_tree(&ctx.main, b) else {
        return false;
    };
    git::moved_tree(&ctx.main, &old, &tree_line, &new).as_deref() == Some(&tip[..])
        && git::moved_tree(&ctx.main, &new, &tip, &old).as_deref() == Some(&tree_line[..])
}

enum Handoff {
    Matched,
    Search,
}

fn follows_acceptance(ctx: &Close) -> bool {
    issue::section(&ctx.handoff_path(), "Summary")
        .starts_with(b"\nChange after acceptance of round ")
}

fn handoff_code(ctx: &mut Close) -> CloseResult<Handoff> {
    let current = if ctx.worktree_path.is_dir() {
        match fingerprint::at(&ctx.worktree_path) {
            fingerprint::FingerprintAt::Found(current) => current,
            fingerprint::FingerprintAt::GitFailed => {
                let _ = std::io::stderr().write_all(b"blt-loop: not inside a git repository\n");
                Vec::new()
            }
            fingerprint::FingerprintAt::Unavailable => Vec::new(),
        }
    } else {
        Vec::new()
    };
    if current == ctx.recorded {
        ctx.state = b"matches the handoff (".to_vec();
        ctx.state.extend_from_slice(&current);
        ctx.state.push(b')');
        if ctx.base == ctx.head0
            && !git::dirty(&ctx.worktree_path)
            && !closer_line(ctx, "Change").is_empty()
        {
            return Ok(Handoff::Matched);
        }
        let tree = git::current_code_tree(&ctx.worktree_path)?;
        let Some(change) = git::change_of(&ctx.worktree_path, &ctx.base, &tree) else {
            return Err(2);
        };
        store_change(ctx, &change, b"", Some(&ctx.base.clone()), Some(&tree))?;
        return Ok(Handoff::Matched);
    }
    ctx.accepted = closer_line(ctx, "Change");
    let same_head = ctx.worktree_path.is_dir()
        && git::line(
            &ctx.worktree_path,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("-q"),
                OsStr::new("--verify"),
                OsStr::new("HEAD"),
            ],
        )
        .as_deref()
            == Some(&ctx.head0[..]);
    if ctx.accepted.is_empty() || same_head {
        return Err(ctx.refuse_code(
            format!(
                "the code of {} is not the code of the last handoff.",
                ctx.issue.id
            )
            .as_bytes(),
            ctx.accept_or_rework_next(),
        ));
    }
    if ctx.worktree_path.is_dir() && git::dirty(&ctx.worktree_path) {
        let mut detail = quote(&ctx.worktree, false);
        detail.extend_from_slice(b" has uncommitted changes outside .blt.");
        return Err(ctx.changed_refusal(&detail));
    }
    Ok(Handoff::Search)
}

fn is_ancestor(dir: &Path, base: &[u8], tip: &[u8]) -> bool {
    git::quiet_silent(
        dir,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            os_from_bytes(base).as_os_str(),
            os_from_bytes(tip).as_os_str(),
        ],
    ) == Some(0)
}

fn found_branch_change(ctx: &mut Close, base: Vec<u8>, tip: &[u8]) {
    let short = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--short"),
            os_from_bytes(tip).as_os_str(),
        ],
    )
    .unwrap_or_else(|| tip.to_vec());
    ctx.found_base = base;
    ctx.found_tip = tip.to_vec();
    ctx.state = format!(
        "the accepted change of round {}, committed by the closer ({})",
        ctx.round,
        String::from_utf8_lossy(&short)
    )
    .into_bytes();
}

fn wrong_branch_change(ctx: &Close) -> u8 {
    ctx.changed_refusal(
        &format!(
            "the commits of {} are not the accepted change of round {}.",
            String::from_utf8_lossy(&ctx.branch),
            ctx.round
        )
        .into_bytes(),
    )
}

pub(super) fn check_code(ctx: &mut Close, tip: &[u8]) -> CloseResult<()> {
    if matches!(handoff_code(ctx)?, Handoff::Matched) {
        return Ok(());
    }
    let saved = closer_line(ctx, "Change base");
    if follows_acceptance(ctx)
        && !saved.is_empty()
        && is_ancestor(&ctx.main, &ctx.head0, tip)
        && is_ancestor(&ctx.main, tip, &ctx.main_branch)
    {
        if is_ancestor(&ctx.main, &saved, &ctx.head0)
            && git::change_of(&ctx.main, &saved, tip).as_deref() == Some(ctx.accepted.as_slice())
        {
            found_branch_change(ctx, saved, tip);
            return Ok(());
        }
        return Err(wrong_branch_change(ctx));
    }
    let count = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-list"),
            OsStr::new("--count"),
            git::os(&format!(
                "{}..{}",
                String::from_utf8_lossy(&ctx.base),
                String::from_utf8_lossy(&ctx.head0)
            ))
            .as_os_str(),
        ],
    )
    .and_then(|text| String::from_utf8_lossy(&text).trim().parse::<i64>().ok())
    .unwrap_or(0);
    let limit = (count + 1).max(2);
    for j in 1..=limit {
        let spec = format!("{}~{}", String::from_utf8_lossy(tip), j);
        let Some(base) = git::line(
            &ctx.main,
            &[
                OsStr::new("rev-parse"),
                OsStr::new("-q"),
                OsStr::new("--verify"),
                git::os(&spec).as_os_str(),
            ],
        ) else {
            break;
        };
        let ancestor = git::quiet(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&base).as_os_str(),
                os_from_bytes(&ctx.main_branch).as_os_str(),
            ],
        ) == Some(0);
        if ancestor && same_change(ctx, &base, tip) {
            found_branch_change(ctx, base, tip);
            return Ok(());
        }
    }
    Err(wrong_branch_change(ctx))
}

pub(super) fn accepted_on_main(
    ctx: &mut Close,
    floor: &[u8],
    proof_base: &[u8],
) -> CloseResult<bool> {
    ctx.accepted = closer_line(ctx, "Change");
    if ctx.accepted.is_empty() {
        return Ok(false);
    }
    let count = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-list"),
            OsStr::new("--count"),
            git::os(&format!(
                "{}..{}",
                String::from_utf8_lossy(proof_base),
                String::from_utf8_lossy(&ctx.head0)
            ))
            .as_os_str(),
        ],
    )
    .and_then(|text| String::from_utf8_lossy(&text).trim().parse::<i64>().ok())
    .unwrap_or(0);
    let limit = (count + 1).max(2);
    let range = format!(
        "{}..{}",
        String::from_utf8_lossy(proof_base),
        String::from_utf8_lossy(&ctx.main_branch)
    );
    let candidates = git::line(
        &ctx.main,
        &[OsStr::new("rev-list"), git::os(&range).as_os_str()],
    )
    .unwrap_or_default();
    for candidate in text::lines(&candidates) {
        for j in 1..=limit {
            let spec = format!("{}~{}", String::from_utf8_lossy(candidate), j);
            let Some(base) = git::line(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&spec).as_os_str(),
                ],
            ) else {
                break;
            };
            let ancestor = git::quiet(
                &ctx.main,
                &[
                    OsStr::new("merge-base"),
                    OsStr::new("--is-ancestor"),
                    os_from_bytes(&base).as_os_str(),
                    os_from_bytes(&ctx.main_branch).as_os_str(),
                ],
            ) == Some(0);
            if !ancestor {
                continue;
            }
            if !floor.is_empty() {
                let floored = git::quiet(
                    &ctx.main,
                    &[
                        OsStr::new("merge-base"),
                        OsStr::new("--is-ancestor"),
                        os_from_bytes(floor).as_os_str(),
                        os_from_bytes(&base).as_os_str(),
                    ],
                ) == Some(0);
                if !floored {
                    continue;
                }
            }
            if !same_change(ctx, &base, candidate) {
                continue;
            }
            let proof = git::line(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("--short"),
                    os_from_bytes(candidate).as_os_str(),
                ],
            )
            .unwrap_or_default();
            ctx.proof = proof;
            ctx.found_base = base;
            ctx.found_tip = candidate.to_vec();
            ctx.state = format!(
                "the accepted change of round {}, on {} ({})",
                ctx.round,
                String::from_utf8_lossy(&ctx.main_branch),
                String::from_utf8_lossy(&ctx.proof)
            )
            .into_bytes();
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn accepted_worktree_on_main(ctx: &mut Close) -> CloseResult<bool> {
    let saved_base = closer_line(ctx, "Change base");
    if !saved_base.is_empty() {
        let on_head = git::quiet_silent(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&saved_base).as_os_str(),
                os_from_bytes(&ctx.head0).as_os_str(),
            ],
        ) == Some(0);
        let on_main = git::quiet_silent(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&saved_base).as_os_str(),
                os_from_bytes(&ctx.main_branch).as_os_str(),
            ],
        ) == Some(0);
        if !(on_head && on_main) {
            return Ok(false);
        }
    }
    let accepted = closer_line(ctx, "Change");
    let empty = git::empty_hash(&ctx.main).unwrap_or_default();
    if accepted == empty
        && git::quiet_silent(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&ctx.head0).as_os_str(),
                os_from_bytes(&ctx.main_branch).as_os_str(),
            ],
        ) == Some(0)
    {
        return Ok(true);
    }
    let proof_base = if saved_base.is_empty() {
        ctx.base.clone()
    } else {
        saved_base.clone()
    };
    accepted_on_main(ctx, &saved_base, &proof_base)
}

fn main_gate_diff(main: &Path, revs: &[Vec<u8>]) -> CloseResult<Gates> {
    let mut args = vec![
        OsString::from("diff-tree"),
        OsString::from("--quiet"),
        OsString::from("--root"),
        OsString::from("-r"),
        OsString::from("--no-renames"),
        OsString::from("--ignore-submodules=none"),
    ];
    for rev in revs {
        args.push(os_from_bytes(rev));
    }
    args.push(OsString::from("--"));
    args.push(OsString::from("."));
    args.push(OsString::from(CODE_EXCLUDE));
    let refs: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
    match git::quiet(main, &refs) {
        Some(0) => Ok(Gates::StillValid),
        Some(1) => Ok(Gates::RunAgain),
        _ => Err(2),
    }
}

pub(super) fn main_gate_commits(main: &Path, a: &[u8], b: &[u8]) -> CloseResult<Vec<u8>> {
    let range = format!(
        "{}..{}",
        String::from_utf8_lossy(a),
        String::from_utf8_lossy(b)
    );
    let out = git::out(
        main,
        &[
            OsStr::new("log"),
            OsStr::new("--no-show-signature"),
            OsStr::new("--reverse"),
            OsStr::new("--format=%h %s"),
            git::os(&range).as_os_str(),
        ],
    )
    .filter(|out| out.status.success());
    out.map(|out| out.stdout).ok_or(2)
}

fn main_gate_range(ctx: &mut Close, a: &[u8], b: &[u8]) -> CloseResult<()> {
    if a == b {
        return Ok(());
    }
    match git::quiet(
        &ctx.main,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            os_from_bytes(a).as_os_str(),
            os_from_bytes(b).as_os_str(),
        ],
    ) {
        Some(0) => {}
        Some(1) => {
            ctx.main_gates = Gates::RunAgain;
            return Ok(());
        }
        _ => return Err(2),
    }
    ctx.main_gates = main_gate_diff(&ctx.main, &[a.to_vec(), b.to_vec()])?;
    if ctx.main_gates != Gates::StillValid {
        return Ok(());
    }
    let range = format!(
        "{}..{}",
        String::from_utf8_lossy(a),
        String::from_utf8_lossy(b)
    );
    let history = git::line(
        &ctx.main,
        &[
            OsStr::new("log"),
            OsStr::new("--no-show-signature"),
            OsStr::new("--format=%H %P"),
            git::os(&range).as_os_str(),
        ],
    )
    .ok_or(2)?;
    for line in text::lines(&history) {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split(|b| *b == b' ');
        let Some(commit) = fields.next() else {
            continue;
        };
        if let Some(parent) = fields.next() {
            ctx.main_gates = main_gate_diff(&ctx.main, &[parent.to_vec(), commit.to_vec()])?;
        } else {
            ctx.main_gates = main_gate_diff(&ctx.main, &[commit.to_vec()])?;
        }
        if ctx.main_gates != Gates::StillValid {
            break;
        }
    }
    Ok(())
}

pub(super) fn main_gate_history(ctx: &mut Close, a: &[u8], b: &[u8]) -> CloseResult<()> {
    if !ctx.found_tip.is_empty() {
        let range = format!(
            "{}..{}",
            String::from_utf8_lossy(&ctx.found_base),
            String::from_utf8_lossy(&ctx.found_tip)
        );
        let list = git::line(
            &ctx.main,
            &[
                OsStr::new("rev-list"),
                OsStr::new("--first-parent"),
                OsStr::new("--no-merges"),
                git::os(&range).as_os_str(),
            ],
        )
        .ok_or(2)?;
        for commit in text::lines(&list) {
            let spec = format!("{}^", String::from_utf8_lossy(commit));
            let parent = git::line(
                &ctx.main,
                &[OsStr::new("rev-parse"), git::os(&spec).as_os_str()],
            )
            .ok_or(2)?;
            let ancestor = git::quiet(
                &ctx.main,
                &[
                    OsStr::new("merge-base"),
                    OsStr::new("--is-ancestor"),
                    os_from_bytes(a).as_os_str(),
                    os_from_bytes(&parent).as_os_str(),
                ],
            ) == Some(0);
            if ancestor && same_change(ctx, &parent, commit) {
                main_gate_range(ctx, a, &parent)?;
                if ctx.main_gates != Gates::StillValid {
                    return Ok(());
                }
                return main_gate_range(ctx, commit, b);
            }
        }
    }
    main_gate_range(ctx, a, b)
}

pub(super) fn main_gate_snapshot(ctx: &mut Close) -> CloseResult<()> {
    if !ctx.main_gate_state.is_empty() {
        return Ok(());
    }
    if ctx.main_tree.is_empty() {
        ctx.main_tree = git::worktree_tree(&ctx.main, &ctx.main_head)?;
    }
    ctx.main_gate_state = main_gate_tree_state(ctx, &ctx.main_tree.clone())?;
    Ok(())
}

fn main_gate_tree_state(ctx: &Close, tree: &[u8]) -> CloseResult<Vec<u8>> {
    let main = &ctx.main;
    let empty = git::hash_stdin(
        main,
        &[
            OsStr::new("hash-object"),
            OsStr::new("-t"),
            OsStr::new("tree"),
            OsStr::new("--stdin"),
        ],
        b"",
    )
    .ok_or(2)?;
    let git_dir = git::line(
        main,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .ok_or(2)?;
    let tmp = unique_dir(&git::bytes_path(&git_dir), "loop-close-files", 8).ok_or(2)?;
    let result = main_gate_tree_state_in(ctx, &tmp, &empty, tree);
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

fn main_gate_tree_state_in(
    ctx: &Close,
    tmp: &Path,
    empty: &[u8],
    tree: &[u8],
) -> CloseResult<Vec<u8>> {
    let main = &ctx.main;
    let state = tmp.join("state");
    let diff = git::out(
        main,
        &[
            OsStr::new("-c"),
            OsStr::new("core.quotePath=true"),
            OsStr::new("diff-tree"),
            OsStr::new("--raw"),
            OsStr::new("-r"),
            OsStr::new("--no-abbrev"),
            OsStr::new("--no-renames"),
            OsStr::new("--ignore-submodules=none"),
            os_from_bytes(empty).as_os_str(),
            os_from_bytes(tree).as_os_str(),
            OsStr::new("--"),
            OsStr::new("."),
            OsStr::new(CODE_EXCLUDE),
        ],
    )
    .filter(|out| out.status.success())
    .ok_or(2)?;
    std::fs::write(&state, &diff.stdout).map_err(|_| 2)?;
    let paths = git::out(
        main,
        &[
            OsStr::new("ls-tree"),
            OsStr::new("-r"),
            OsStr::new("-z"),
            os_from_bytes(tree).as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .ok_or(2)?;
    let mut extra = Vec::new();
    for entry in paths
        .stdout
        .split(|b| *b == 0)
        .filter(|entry| !entry.is_empty())
    {
        let Some(space) = entry.iter().position(|b| *b == b' ') else {
            continue;
        };
        let mode = &entry[..space];
        let Some(tab) = entry.iter().position(|b| *b == b'\t') else {
            continue;
        };
        let path = &entry[tab + 1..];
        if path.split(|b| *b == b'/').any(|part| part == b".blt") {
            continue;
        }
        if mode == b"160000" {
            continue;
        }
        let file = main.join(os_from_bytes(path));
        let (kind, hash) = if file.is_symlink() {
            let target = std::fs::read_link(&file).map_err(|_| 2)?;
            let mut content =
                os_from_bytes(target.as_os_str().as_encoded_bytes()).into_encoded_bytes();
            content.push(b'\n');
            let link = tmp.join("link");
            std::fs::write(&link, &content).map_err(|_| 2)?;
            let hash = git::out(
                main,
                &[
                    OsStr::new("hash-object"),
                    OsStr::new("--no-filters"),
                    OsStr::new("--"),
                    link.as_os_str(),
                ],
            )
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
            .ok_or(2)?;
            ("link", hash)
        } else if file.is_file() {
            let hash = git::out(
                main,
                &[
                    OsStr::new("hash-object"),
                    OsStr::new("--no-filters"),
                    OsStr::new("--"),
                    file.as_os_str(),
                ],
            )
            .filter(|out| out.status.success())
            .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
            .ok_or(2)?;
            ("file", hash)
        } else {
            continue;
        };
        extra.extend_from_slice(kind.as_bytes());
        extra.push(b' ');
        extra.extend_from_slice(&hash);
        extra.push(b' ');
        extra.extend_from_slice(path);
        extra.push(0);
    }
    {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&state)
            .map_err(|_| 2)?;
        file.write_all(&extra).map_err(|_| 2)?;
    }
    git::out(
        main,
        &[
            OsStr::new("hash-object"),
            OsStr::new("--no-filters"),
            OsStr::new("--"),
            state.as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec())
    .ok_or(2)
}

fn random_tag(len: usize) -> Option<String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .subsec_nanos();
    let mut seed = u64::from(nanos) ^ (u64::from(std::process::id()) << 32) ^ u64::from(len as u32);
    let mut out = String::with_capacity(len);
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    for _ in 0..len {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        out.push(SET[(seed >> 33) as usize % SET.len()] as char);
    }
    Some(out)
}

pub(super) fn unique_dir(parent: &Path, prefix: &str, len: usize) -> Option<PathBuf> {
    for _ in 0..100 {
        let name = format!("{prefix}.{tag}", tag = random_tag(len)?);
        let dir = parent.join(name);
        match std::fs::create_dir(&dir) {
            Ok(()) => return Some(dir),
            Err(_) => continue,
        }
    }
    None
}

pub(super) fn unique_prefixed(stem: &OsStr, len: usize) -> Option<PathBuf> {
    for _ in 0..100 {
        let tag = random_tag(len)?;
        let mut name = stem.to_os_string();
        name.push(tag);
        let candidate = PathBuf::from(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(_) => return Some(candidate),
            Err(_) => continue,
        }
    }
    None
}

pub(super) fn main_gate_status(ctx: &mut Close) -> CloseResult<()> {
    let git_dir = git::line(
        &ctx.main,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .ok_or(2)?;
    ctx.main_gate_file = git::bytes_path(&git_dir).join(format!(
        "loop-close-main-gates-{}-{}",
        ctx.issue.key, ctx.round
    ));
    ctx.main_gated = ctx.head0.clone();
    ctx.main_gated_state = Vec::new();
    if ctx.main_gate_file.is_file() {
        let state = std::fs::read(&ctx.main_gate_file).map_err(|_| 2)?;
        let mut lines = text::lines(&state);
        let first = lines.next().map(<[u8]>::to_vec);
        let _ = lines.next();
        let third = lines.next().map(<[u8]>::to_vec).unwrap_or_default();
        ctx.main_gated_state = third;
        if !ctx.main_gated_state.is_empty() {
            ctx.main_gated = first.unwrap_or_default();
        }
    }
    if ctx.main_head != ctx.head0 {
        ctx.main_past = main_gate_commits(&ctx.main, &ctx.head0.clone(), &ctx.main_head.clone())?;
    }
    main_gate_history(ctx, &ctx.main_gated.clone(), &ctx.main_head.clone())?;
    if ctx.main_gates == Gates::StillValid && !ctx.main_gated_state.is_empty() {
        main_gate_snapshot(ctx)?;
        if ctx.main_gated_state != ctx.main_gate_state {
            ctx.main_gates = Gates::RunAgain;
        }
    }
    Ok(())
}

pub(super) fn main_code(ctx: &mut Close) -> CloseResult<()> {
    let current = match fingerprint::at(&ctx.main) {
        fingerprint::FingerprintAt::Found(current) => current,
        fingerprint::FingerprintAt::GitFailed => {
            let _ = std::io::stderr().write_all(b"blt-loop: not inside a git repository\n");
            return Err(2);
        }
        fingerprint::FingerprintAt::Unavailable => return Err(2),
    };
    ctx.main_head = current
        .strip_prefix(b"HEAD ")
        .unwrap_or(&current)
        .split(|b| *b == b' ')
        .next()
        .unwrap_or_default()
        .to_vec();
    ctx.main_tree = Vec::new();
    ctx.main_gate_state = Vec::new();
    let mut main_forward = false;
    if ctx.main_head != ctx.head0
        && git::quiet_silent(
            &ctx.main,
            &[
                OsStr::new("merge-base"),
                OsStr::new("--is-ancestor"),
                os_from_bytes(&ctx.head0).as_os_str(),
                os_from_bytes(&ctx.main_head).as_os_str(),
            ],
        ) == Some(0)
    {
        main_forward = true;
        let tree = git::worktree_tree(&ctx.main, &ctx.main_head).unwrap_or_default();
        if git::has_gitlink(
            &ctx.main,
            &[ctx.head0.clone(), ctx.main_head.clone(), tree.clone()],
        ) {
            if main_moved_gitlinks(ctx, &tree, &ctx.main_head) {
                ctx.main_gitlink_move = true;
            } else {
                main_forward = false;
            }
        }
    }
    let recorded_rest = ctx.recorded.strip_prefix(b"HEAD ").unwrap_or(&ctx.recorded);
    let recorded_rest = recorded_rest
        .strip_prefix(&ctx.head0[..])
        .and_then(|rest| rest.strip_prefix(b" "))
        .unwrap_or(&ctx.recorded);
    let current_rest = current
        .strip_prefix(b"HEAD ")
        .unwrap_or(&current)
        .strip_prefix(&ctx.main_head[..])
        .and_then(|rest| rest.strip_prefix(b" "))
        .unwrap_or(&current);
    let main_matches = current == ctx.recorded || (main_forward && current_rest == recorded_rest);
    if main_matches {
        ctx.state = if current == ctx.recorded {
            let mut state = b"matches the handoff (".to_vec();
            state.extend_from_slice(&current);
            state.push(b')');
            state
        } else {
            let mut state = b"the diff and untracked files match the handoff (".to_vec();
            state.extend_from_slice(&current);
            state.push(b')');
            state
        };
        ctx.main_tree = if follows_acceptance(ctx) {
            git::current_code_tree(&ctx.main)?
        } else {
            git::worktree_tree(&ctx.main, &ctx.main_head)?
        };
        let names = git::out(
            &ctx.main,
            &[
                OsStr::new("diff-tree"),
                OsStr::new("-r"),
                OsStr::new("--name-only"),
                OsStr::new("-z"),
                OsStr::new("--no-renames"),
                os_from_bytes(&ctx.main_head).as_os_str(),
                os_from_bytes(&ctx.main_tree).as_os_str(),
                OsStr::new("--"),
                OsStr::new("."),
                OsStr::new(CODE_EXCLUDE),
            ],
        )
        .map(|out| out.stdout)
        .unwrap_or_default();
        let files: Vec<u8> = names
            .split(|b| *b == 0)
            .filter(|name| !name.is_empty())
            .map(|name| {
                let mut line = name.to_vec();
                line.push(b'\n');
                line
            })
            .collect::<Vec<_>>()
            .concat();
        let change = git::change_of(&ctx.main, &ctx.main_head, &ctx.main_tree).ok_or(2)?;
        store_change(ctx, &change, &files, None, None)?;
    }
    ctx.accepted = closer_line(ctx, "Change");
    if ctx.accepted.is_empty() {
        return Err(ctx.refuse_code(
            format!(
                "the code of {} is not the code of the last handoff.",
                ctx.issue.id
            )
            .as_bytes(),
            ctx.accept_or_rework_next(),
        ));
    }
    let audited = git::line(
        &ctx.main,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("-q"),
            OsStr::new("--short"),
            OsStr::new("--verify"),
            git::os(&format!(
                "{}^{{commit}}",
                String::from_utf8_lossy(&ctx.head0)
            ))
            .as_os_str(),
        ],
    )
    .unwrap_or_else(|| ctx.head0.clone());
    let on_main = git::quiet_silent(
        &ctx.main,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            os_from_bytes(&ctx.head0).as_os_str(),
            os_from_bytes(&ctx.main_branch).as_os_str(),
        ],
    ) == Some(0);
    if !on_main {
        if ctx.issue.status == "closed" {
            return Err(ctx.closed_before_integration());
        }
        return Err(refuse_lines(
            &format!(
                "the audited commit of {} ({}) is not on {}: the branch was rewritten after the handoff.",
                ctx.issue.id,
                String::from_utf8_lossy(&audited),
                String::from_utf8_lossy(&ctx.main_branch)
            )
            .into_bytes(),
            &[format!(
                "Next: a person puts the audited commit and the accepted code back on {} and runs {} close {} again, or returns it with blt rework {} --reason TEXT",
                String::from_utf8_lossy(&ctx.main_branch),
                String::from_utf8_lossy(&ctx.loop_name),
                ctx.issue.id,
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    ctx.start = 2;
    let empty = git::empty_hash(&ctx.main).unwrap_or_default();
    if ctx.accepted == empty {
        if !main_matches {
            ctx.state = format!(
                "the accepted change of round {} is empty, and the audited commit ({}) is on {}",
                ctx.round,
                String::from_utf8_lossy(&audited),
                String::from_utf8_lossy(&ctx.main_branch)
            )
            .into_bytes();
        }
        return Ok(());
    }
    if ctx.issue.status == "review" && main_matches {
        ctx.start = 1;
        return Ok(());
    }
    if accepted_list(ctx).is_empty() {
        return Err(ctx.refuse_code(
            format!(
                "the code of {} is not the code of the last handoff.",
                ctx.issue.id
            )
            .as_bytes(),
            ctx.accept_or_rework_next(),
        ));
    }
    if accepted_on_main(ctx, &ctx.head0.clone(), &ctx.base.clone())? {
        let files = accepted_list(ctx);
        let args = [
            OsString::from("status"),
            OsString::from("--porcelain"),
            OsString::from("-z"),
            OsString::from("--no-renames"),
            OsString::from("--"),
        ];
        let changed = git::files_git(
            &ctx.main,
            &args.iter().map(OsString::as_os_str).collect::<Vec<_>>(),
            &files,
        )
        .map(|out| {
            out.stdout
                .split(|b| *b == 0)
                .filter(|entry| entry.len() > 3)
                .map(|entry| {
                    let mut line = entry[3..].to_vec();
                    line.push(b'\n');
                    line
                })
                .collect::<Vec<_>>()
                .concat()
        })
        .map(|list| git::joined(&list))
        .unwrap_or_default();
        if !changed.is_empty() {
            return Err(refuse_lines(
                &format!(
                    "the code of {} changed after the closer committed it: {} has uncommitted changes in files of the accepted change: {}.",
                    ctx.issue.id,
                    String::from_utf8_lossy(&quote(&path_bytes(&ctx.main), false)),
                    String::from_utf8_lossy(&changed)
                )
                .into_bytes(),
                &[ctx.accept_or_rework_next()],
            ));
        }
        return Ok(());
    }
    if ctx.issue.status == "closed" {
        return Err(ctx.closed_before_integration());
    }
    let later = format!(
        "Next: a person restores the accepted change of round {} in these files and runs {} close {} again, or returns it with blt rework {} --reason TEXT",
        ctx.round,
        String::from_utf8_lossy(&ctx.loop_name),
        ctx.issue.id,
        ctx.issue.id
    );
    let files = accepted_list(ctx);
    let changed = git::files_git(
        &ctx.main,
        &[
            OsStr::new("-c"),
            OsStr::new("core.quotePath=false"),
            OsStr::new("diff"),
            OsStr::new("--name-only"),
            os_from_bytes(&ctx.head0).as_os_str(),
            os_from_bytes(&ctx.main_branch).as_os_str(),
            OsStr::new("--"),
        ],
        &files,
    )
    .map(|out| git::joined(&out.stdout))
    .unwrap_or_default();
    if !changed.is_empty() {
        return Err(refuse_lines(
            &format!(
                "files of the accepted change of {} were changed by commits on {} after the handoff: {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.main_branch),
                String::from_utf8_lossy(&changed)
            )
            .into_bytes(),
            &[later.clone().into_bytes()],
        ));
    }
    ctx.main_tree = git::worktree_tree(&ctx.main, &ctx.main_head)?;
    let diff = git::files_git(
        &ctx.main,
        &[
            OsStr::new("diff-tree"),
            OsStr::new("-p"),
            OsStr::new("-U0"),
            OsStr::new("--no-renames"),
            OsStr::new("--binary"),
            OsStr::new("--full-index"),
            os_from_bytes(&ctx.main_branch).as_os_str(),
            os_from_bytes(&ctx.main_tree).as_os_str(),
            OsStr::new("--"),
        ],
        &files,
    )
    .map(|out| git::hash_text(&ctx.main, &git::normalized(&out.stdout)).unwrap_or_default())
    .unwrap_or_default();
    if diff != ctx.accepted {
        return Err(refuse_lines(
            &format!(
                "the uncommitted changes in the files of the accepted change of {} ({}) are not the accepted change of round {}: they changed after the handoff.",
                ctx.issue.id,
                String::from_utf8_lossy(&accepted_joined(ctx)),
                ctx.round
            )
            .into_bytes(),
            &[later.into_bytes()],
        ));
    }
    if !main_matches {
        ctx.state = format!(
            "the accepted change of round {}, not yet committed; the audited commit ({}) is on {}",
            ctx.round,
            String::from_utf8_lossy(&audited),
            String::from_utf8_lossy(&ctx.main_branch)
        )
        .into_bytes();
    }
    ctx.start = 1;
    Ok(())
}

pub(super) fn code_commits(ctx: &mut Close) -> Vec<u8> {
    ctx.accepted = closer_line(ctx, "Change");
    let empty = git::empty_hash(&ctx.main).unwrap_or_default();
    if !ctx.conflict_active
        && !ctx.branch_tip.is_empty()
        && !ctx.accepted.is_empty()
        && ctx.accepted != empty
    {
        ctx.found_base = Vec::new();
        ctx.found_tip = Vec::new();
        for j in 1..=200 {
            let spec = format!("{}~{}", String::from_utf8_lossy(&ctx.branch_tip), j);
            let Some(base) = git::line(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&spec).as_os_str(),
                ],
            ) else {
                break;
            };
            if same_change(ctx, &base, &ctx.branch_tip.clone()) {
                ctx.found_base = base;
                ctx.found_tip = ctx.branch_tip.clone();
                break;
            }
        }
    }
    let mut listed = Vec::new();
    if !ctx.found_base.is_empty() && !ctx.found_tip.is_empty() && ctx.accepted != empty {
        let range = format!(
            "{}..{}",
            String::from_utf8_lossy(&ctx.found_base),
            String::from_utf8_lossy(&ctx.found_tip)
        );
        let commits = git::line(
            &ctx.main,
            &[
                OsStr::new("rev-list"),
                OsStr::new("--reverse"),
                OsStr::new("--no-merges"),
                git::os(&range).as_os_str(),
            ],
        )
        .unwrap_or_default();
        for commit in text::lines(&commits) {
            let parent = format!("{}^", String::from_utf8_lossy(commit));
            let change = git::change_of(&ctx.main, git::os(&parent).as_encoded_bytes(), commit)
                .unwrap_or_default();
            if change == empty {
                continue;
            }
            if !listed.is_empty() {
                listed.extend_from_slice(b", ");
            }
            listed.extend_from_slice(commit);
            listed.push(b' ');
            listed.extend_from_slice(&change);
        }
    }
    let mut out = b"code commits: ".to_vec();
    if listed.is_empty() {
        out.extend_from_slice(b"none");
    } else {
        out.extend_from_slice(&listed);
    }
    out
}

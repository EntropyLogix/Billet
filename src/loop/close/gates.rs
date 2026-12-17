use super::git;
use super::{CODE_EXCLUDE, Close, CloseResult, ConflictMode, Gates, Steps, refuse_lines};
use crate::{os_from_bytes, text};
use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;

fn first_word(text: &[u8]) -> (&[u8], &[u8]) {
    match text.iter().position(|b| *b == b' ') {
        Some(index) => (&text[..index], &text[index + 1..]),
        None => (text, text),
    }
}

pub(super) fn save_gate_state(path: &Path, lines: &[&[u8]]) -> CloseResult<()> {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".{}", std::process::id()));
    let tmp = std::path::PathBuf::from(name);
    let mut content = Vec::new();
    for line in lines {
        content.extend_from_slice(line);
        content.push(b'\n');
    }
    content.extend(std::iter::repeat_n(
        b'\n',
        3usize.saturating_sub(lines.len()),
    ));
    let ok = std::fs::write(&tmp, &content).is_ok() && std::fs::rename(&tmp, path).is_ok();
    let _ = std::fs::remove_file(&tmp);
    if !ok {
        return Err(2);
    }
    Ok(())
}

pub(super) fn new_gate_check(path: &Path) -> CloseResult<Vec<u8>> {
    let mut stem = path.as_os_str().to_os_string();
    stem.push(".check.");
    let Some(created) = super::proof::unique_prefixed(&stem, 12) else {
        return Err(2);
    };
    if std::fs::remove_file(&created).is_err() {
        return Err(2);
    }
    let name = created.file_name().unwrap_or_default().to_string_lossy();
    Ok(name
        .rsplit_once('.')
        .map(|(_, tag)| tag.to_string())
        .unwrap_or_default()
        .into_bytes())
}

pub(super) fn gate_save_command(close_cmd: &[u8], check: &[u8]) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(b"Save the pass: `");
    let _ = out.write_all(close_cmd);
    let _ = out.write_all(b" --gates-passed ");
    let _ = out.write_all(check);
    let _ = out.write_all(b"`\n");
}

fn gate_state_failed(ctx: &Close, file: &Path) -> Vec<u8> {
    format!(
        "the gate state of {} could not be saved: {}",
        ctx.issue.id,
        file.display()
    )
    .into_bytes()
}

fn main_gates_passed(ctx: &mut Close, check: &[u8]) -> CloseResult<()> {
    let mut pending = Vec::new();
    if ctx.main_gate_file.is_file() {
        let state = std::fs::read(&ctx.main_gate_file).map_err(|_| 2)?;
        pending = text::lines(&state)
            .nth(1)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
    }
    let (mg_check, rest) = first_word(&pending);
    let mg_check = mg_check.to_vec();
    let (pending_head, pending_state) = first_word(rest);
    let pending_head = pending_head.to_vec();
    let pending_state = pending_state.to_vec();
    if check == mg_check
        && !pending_head.is_empty()
        && pending_head != b"HEAD"
        && !pending_state.is_empty()
    {
        super::proof::main_gate_snapshot(ctx)?;
        if pending_state == ctx.main_gate_state {
            ctx.main_gates = Gates::StillValid;
            super::proof::main_gate_history(ctx, &pending_head, &ctx.main_head.clone())?;
            if ctx.main_gates == Gates::StillValid {
                save_gate_state(
                    &ctx.main_gate_file,
                    &[&ctx.main_head, b"", &ctx.main_gate_state],
                )
                .map_err(|_| {
                    refuse_lines(
                        &gate_state_failed(ctx, &ctx.main_gate_file),
                        &[b"Next: run this command again".to_vec()],
                    )
                })?;
                println!("Gates: saved");
                return Ok(());
            }
        }
    }
    Err(refuse_lines(
        &format!(
            "the gates of {} were not checked for this code.",
            ctx.issue.id
        )
        .into_bytes(),
        &[format!(
            "Next: run {} close {} and do the steps it prints",
            String::from_utf8_lossy(&ctx.loop_command()),
            ctx.issue.id
        )
        .into_bytes()],
    ))
}

pub(super) fn gate_command(ctx: &mut Close, flag: &[u8], check: &[u8]) -> CloseResult<()> {
    ctx.conflict_mode = Some(ConflictMode::Gate);
    ctx.close_checks()?;
    if ctx.issue.status != "review" {
        return Err(refuse_lines(
            &format!(
                "{} is {}: the gate commands work on an issue in review.",
                ctx.issue.id, ctx.issue.status
            )
            .into_bytes(),
            &[ctx.next_line()],
        ));
    }
    if ctx.conflict_active {
        return super::conflict::conflict_gates(ctx, flag, check);
    }
    if ctx.steps == Steps::Main {
        if flag != b"--gates-passed" {
            return Err(refuse_lines(
                &format!(
                    "the code of {} is in the main checkout: the base check is for a linked worktree.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[format!(
                    "Next: run {} close {} and do the steps it prints",
                    String::from_utf8_lossy(&ctx.loop_command()),
                    ctx.issue.id
                )
                .into_bytes()],
            ));
        }
        return main_gates_passed(ctx, check);
    }
    if !ctx.worktree_path.is_dir() {
        return Err(refuse_lines(
            &format!(
                "the worktree of {} is missing: {}.",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.worktree)
            )
            .into_bytes(),
            &[format!(
                "Next: run {} close {} and do the steps it prints",
                String::from_utf8_lossy(&ctx.loop_name),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    if !matches!(ctx.start, 2 | 3) {
        return Err(refuse_lines(
            &format!(
                "{} is not ready for the gate check: the code must be committed, clean, and not merged.",
                ctx.issue.id
            )
            .into_bytes(),
            &[format!(
                "Next: run {} close {} and do the steps it prints",
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    let git_dir = git::line(
        &ctx.worktree_path,
        &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
    )
    .ok_or(2)?;
    let gs_file =
        git::bytes_path(&git_dir).join(format!("loop-close-gates-{}-{}", ctx.issue.key, ctx.round));
    let mut gs_gated = ctx.base.clone();
    if gs_file.is_file() {
        let state = std::fs::read(&gs_file).map_err(|_| 2)?;
        gs_gated = text::lines(&state)
            .next()
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
    }
    let gs_new = git::line(
        &ctx.worktree_path,
        &[
            OsStr::new("merge-base"),
            os_from_bytes(&ctx.branch_tip).as_os_str(),
            os_from_bytes(&ctx.main_branch).as_os_str(),
        ],
    )
    .ok_or(2)?;
    let save_failed = gate_state_failed(ctx, &gs_file);
    if flag == b"--check-base" {
        super::proof::check_gitlinks(ctx, &ctx.branch_tip, &gs_new)?;
        let diff_status = if git::has_gitlink(
            &ctx.worktree_path,
            &[
                ctx.head0.clone(),
                gs_gated.clone(),
                gs_new.clone(),
                ctx.branch_tip.clone(),
            ],
        ) {
            1
        } else {
            git::quiet(
                &ctx.worktree_path,
                &[
                    OsStr::new("diff"),
                    OsStr::new("--quiet"),
                    OsStr::new("--ignore-submodules=none"),
                    os_from_bytes(&gs_gated).as_os_str(),
                    os_from_bytes(&gs_new).as_os_str(),
                    OsStr::new("--"),
                    OsStr::new("."),
                    OsStr::new(CODE_EXCLUDE),
                ],
            )
            .map(|code| code as i64)
            .unwrap_or(255)
        };
        let mut check_token = Vec::new();
        match diff_status {
            0 => {
                if gs_file.is_file() {
                    save_gate_state(&gs_file, &[&gs_gated]).map_err(|_| {
                        refuse_lines(&save_failed, &[b"Next: run this command again".to_vec()])
                    })?;
                }
                println!("Gates: still valid");
            }
            1 => {
                check_token = new_gate_check(&gs_file)
                    .and_then(|token| {
                        let pending = format!(
                            "{} {} {}",
                            String::from_utf8_lossy(&token),
                            String::from_utf8_lossy(&gs_new),
                            String::from_utf8_lossy(&ctx.branch_tip)
                        );
                        save_gate_state(&gs_file, &[&gs_gated, pending.as_bytes()]).map(|_| token)
                    })
                    .map_err(|_| {
                        refuse_lines(&save_failed, &[b"Next: run this command again".to_vec()])
                    })?;
                println!("Gates: run again");
            }
            _ => {
                return Err(refuse_lines(
                    &format!(
                        "git diff --quiet failed in {}.",
                        String::from_utf8_lossy(&ctx.worktree)
                    )
                    .into_bytes(),
                    &[b"Next: fix the git error, then run this command again".to_vec()],
                ));
            }
        }
        if gs_gated != gs_new {
            let range = format!(
                "{}..{}",
                String::from_utf8_lossy(&gs_gated),
                String::from_utf8_lossy(&gs_new)
            );
            let past = git::line(
                &ctx.worktree_path,
                &[
                    OsStr::new("log"),
                    OsStr::new("--reverse"),
                    OsStr::new("--format=%h %s"),
                    git::os(&range).as_os_str(),
                ],
            )
            .ok_or(2)?;
            if !past.is_empty() {
                let mut out = std::io::stdout().lock();
                let _ = out.write_all(b"Commits since the gate base:\n");
                let _ = out.write_all(&past);
                let _ = out.write_all(b"\n");
            }
        }
        if !check_token.is_empty() {
            gate_save_command(&ctx.close_command(), &check_token);
        }
        return Ok(());
    }
    let mut pending = Vec::new();
    if gs_file.is_file() {
        let state = std::fs::read(&gs_file).map_err(|_| 2)?;
        pending = text::lines(&state)
            .nth(1)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
    }
    let expected = format!(
        "{} {} {}",
        String::from_utf8_lossy(check),
        String::from_utf8_lossy(&gs_new),
        String::from_utf8_lossy(&ctx.branch_tip)
    );
    if pending != expected.as_bytes() {
        return Err(refuse_lines(
            &format!("the gates of {} were not checked for this code.", ctx.issue.id).into_bytes(),
            &[format!(
                "Next: run {} close {} --check-base after the last rebase, then run the gates and use the new save command",
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id
            )
            .into_bytes()],
        ));
    }
    super::proof::check_gitlinks(ctx, &ctx.branch_tip, &gs_new)?;
    save_gate_state(&gs_file, &[&gs_new])
        .map_err(|_| refuse_lines(&save_failed, &[b"Next: run this command again".to_vec()]))?;
    println!("Gates: saved");
    Ok(())
}

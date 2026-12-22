use crate::issue::{self, Issue};
use crate::session_state::SessionState;
use crate::{close, fingerprint, os_from_bytes, path_bytes, status, text};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const USAGE: &[u8] = b"blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Caller {
    Person,
    Navigator,
}

impl Caller {
    fn label(self) -> &'static str {
        match self {
            Caller::Person => "person",
            Caller::Navigator => "navigator",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Caller::Person => "The person",
            Caller::Navigator => "The navigator",
        }
    }
}

const DECISION: &str = include_str!("../../loop/templates/decision.md");

fn missing(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

fn usage_refuse(loop_name: &[u8], id: Option<&OsStr>) -> io::Result<u8> {
    let mut message = b"usage: ".to_vec();
    message.extend_from_slice(USAGE);
    let mut next = loop_name.to_vec();
    next.extend_from_slice(b" accept ");
    next.extend_from_slice(id.map_or(b"ID".as_slice(), |id| id.as_encoded_bytes()));
    next.extend_from_slice(b" --reason TEXT");
    crate::refuse(&message, Some(&next))
}

fn refused(message: &[u8], next: &[u8]) -> u8 {
    crate::refuse(message, Some(next)).unwrap_or(2)
}

fn save_failed(id: &str, error: &str) -> u8 {
    eprintln!(
        "accept: could not finish saving the acceptance of {id}: {error}\nNext: fix the save error, then run this command again"
    );
    1
}

fn line_break(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c,
            '\r' | '\n' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    })
}

fn audit_running(issue: &Issue) -> bool {
    let state = SessionState::new(issue);
    state.session_dirs().iter().any(|dir| {
        let role = issue::value(&dir.join("info"), "role").unwrap_or_default();
        (matches!(role.as_str(), "lead" | "gate" | "contract-audit") || role.starts_with("audit-"))
            && state.session_running(dir)
    }) || status::audit_reports(
        &issue.path(&format!("review/{}", status::round_name(issue.rounds))),
    )
    .into_iter()
    .any(|(name, path)| name != "lead" && issue::verdict(&path) == "in progress")
}

fn next_step(issue: &Issue, loop_name: &[u8]) -> Vec<u8> {
    let step = status::next_step(issue, loop_name);
    if step == b"none" {
        let mut out = loop_name.to_vec();
        out.extend_from_slice(b" status ");
        out.extend_from_slice(issue.id.as_bytes());
        return out;
    }
    step
}

fn rework_next(issue: &Issue) -> Vec<u8> {
    let mut next = b"a person runs ".to_vec();
    next.extend_from_slice(&issue::blt_command(issue));
    next.extend_from_slice(b" rework ");
    next.extend_from_slice(issue.id.as_bytes());
    next.extend_from_slice(b" --reason TEXT");
    next
}

fn print_already_saved(issue: &Issue, loop_name: &[u8]) -> io::Result<u8> {
    let mut out = io::stdout().lock();
    writeln!(out, "the acceptance of {} is already saved.", issue.id)?;
    out.write_all(b"Next: ")?;
    out.write_all(&next_step(issue, loop_name))?;
    out.write_all(b"\n")?;
    Ok(0)
}

fn decision_doc(id: &[u8], round: &str, body: &str, caller: Caller) -> Vec<u8> {
    let template = DECISION
        .replace("changes needed | accepted", "accepted")
        .replace(
            "### D1 (P?) Title\n\n- Change:\n- Where:\n- Done when:",
            "None.",
        );
    let mut rendered = Vec::new();
    let _ = text::write_rendered(
        &mut rendered,
        &template,
        &[(b"ID", id), (b"ROUND", round.as_bytes())],
    );
    let heading = format!("## Decided by the {}\n\n", caller.label());
    String::from_utf8(rendered)
        .unwrap_or_default()
        .replacen(
            "## Decided by the person\n\n",
            &format!("{heading}{body}\n\n"),
            1,
        )
        .into_bytes()
}

fn replace_verdict_accepted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_verdict = false;
    let mut replaced = false;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let heading = body.trim_end();
        if heading == "## Verdict" {
            in_verdict = true;
            out.push_str(line);
            continue;
        }
        if in_verdict && heading.starts_with("## ") {
            if !replaced {
                out.push_str("\naccepted\n\n");
                replaced = true;
            }
            in_verdict = false;
        }
        if in_verdict {
            continue;
        }
        out.push_str(line);
    }
    if in_verdict && !replaced {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\naccepted\n");
    }
    out
}

fn section_is_empty(text: &str, heading: &str) -> bool {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let Some(index) = lines
        .iter()
        .position(|line| line.trim_end_matches(['\n', '\r']).trim_end() == heading)
    else {
        return false;
    };
    lines[index + 1..]
        .iter()
        .take_while(|line| !line.starts_with("## "))
        .all(|line| line.trim().is_empty())
}

fn with_decision_body(text: &str, heading: &str, body: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    if let Some(index) = lines
        .iter()
        .position(|line| line.trim_end_matches(['\n', '\r']).trim_end() == heading)
    {
        let mut end = index + 1;
        while end < lines.len() && !lines[end].starts_with("## ") {
            end += 1;
        }
        let mut out = String::new();
        for line in &lines[..end] {
            out.push_str(line);
        }
        while out.ends_with("\n\n") {
            out.pop();
        }
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(body);
        out.push('\n');
        if end < lines.len() {
            out.push('\n');
        }
        for line in &lines[end..] {
            out.push_str(line);
        }
        return out;
    }
    let insert = format!("{heading}\n\n{body}\n");
    if let Some(index) = lines
        .iter()
        .position(|line| line.trim_end_matches(['\n', '\r']).trim_end() == "## Sources")
    {
        let offset: usize = lines[..index].iter().map(|line| line.len()).sum();
        let mut before = text[..offset].to_string();
        if !before.is_empty() && !before.ends_with('\n') {
            before.push('\n');
        }
        if !before.is_empty() && !before.ends_with("\n\n") {
            before.push('\n');
        }
        let after = &text[offset..];
        return format!("{before}{insert}\n{after}");
    }
    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(&insert);
    out
}

fn accepted_changes_decision(
    decision: &Path,
    bytes: &[u8],
    reason: &str,
    caller: Caller,
) -> Vec<u8> {
    let changes: Vec<String> = issue::items(decision, "Changes")
        .into_iter()
        .map(|item| String::from_utf8_lossy(&item).into_owned())
        .collect();
    let mut body = format!(
        "The {} accepted this round with changes not done: {reason}",
        caller.label()
    );
    if changes.is_empty() {
        body.push_str("\n\nChanges not done: None.");
    } else {
        body.push_str("\n\nChanges not done:");
        for item in changes {
            body.push_str("\n- ");
            body.push_str(&item);
        }
    }
    let mut text = String::from_utf8_lossy(bytes).into_owned();
    if matches!(caller, Caller::Navigator) && section_is_empty(&text, "## Decided by the person") {
        text = text.replacen("## Decided by the person", "## Decided by the navigator", 1);
    }
    let text = replace_verdict_accepted(&text);
    let heading = format!("## Decided by the {}", caller.label());
    with_decision_body(&text, &heading, &body).into_bytes()
}

struct CodePlace<'a> {
    worktree: &'a [u8],
    branch: &'a [u8],
    fingerprint: &'a [u8],
}

fn handoff_doc(
    id: &[u8],
    round: &str,
    summary: &str,
    changes: &[u8],
    evidence: &[u8],
    contract_notes: &[u8],
    place: &CodePlace<'_>,
) -> Vec<u8> {
    let mut doc = b"# Handoff: ".to_vec();
    doc.extend_from_slice(id);
    doc.extend_from_slice(
        format!(", round {round}\n\n## Summary\n\n{summary}\n\n## Changes\n\n").as_bytes(),
    );
    doc.extend_from_slice(changes);
    doc.extend_from_slice(b"\n\n## Evidence\n\n");
    doc.extend_from_slice(evidence);
    doc.extend_from_slice(b"\n\n## Contract notes\n");
    doc.extend_from_slice(contract_notes);
    if !doc.ends_with(b"\n\n") {
        doc.push(b'\n');
    }
    doc.extend_from_slice(
        b"## Checks run\n\n## Disputed\n\n## Unrelated problems recorded\n\nWorktree: ",
    );
    doc.extend_from_slice(place.worktree);
    doc.extend_from_slice(b"\nBranch: ");
    doc.extend_from_slice(place.branch);
    doc.extend_from_slice(b"\nFingerprint: ");
    doc.extend_from_slice(place.fingerprint);
    doc.push(b'\n');
    doc
}

fn tree_oid(repo: &Path, oid: &[u8]) -> bool {
    if !matches!(oid.len(), 40 | 64) || !oid.iter().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let name = String::from_utf8_lossy(oid).into_owned();
    issue::git_stdout(repo, &["cat-file", "-t", name.as_str()])
        .is_some_and(|out| issue::strip_git_terminator(&out) == b"tree")
}

fn path_diff(top: &Path, old: &[u8], new: &[u8]) -> Option<Vec<u8>> {
    let args = [
        OsString::from("-c"),
        OsString::from("core.quotePath=false"),
        OsString::from("diff-tree"),
        OsString::from("--no-commit-id"),
        OsString::from("-r"),
        OsString::from("--name-status"),
        OsString::from("--no-renames"),
        os_from_bytes(old),
        os_from_bytes(new),
        OsString::from("--"),
        OsString::from("."),
        OsString::from(close::CODE_EXCLUDE),
    ];
    let diff = issue::git_stdout(top, &args)?;
    let mut lines = Vec::new();
    for line in text::lines(&diff) {
        if line.is_empty() {
            continue;
        }
        let tab = line.iter().position(|b| *b == b'\t')?;
        let status = match &line[..tab] {
            b"A" | b"D" | b"M" => &line[..tab],
            b"T" => b"M".as_slice(),
            _ => return None,
        };
        let mut out = status.to_vec();
        out.push(b' ');
        out.extend_from_slice(&line[tab + 1..]);
        lines.push(out);
    }
    Some(if lines.is_empty() {
        b"None.".to_vec()
    } else {
        lines.join(&b"\n"[..])
    })
}

struct RoundFiles {
    handoff: PathBuf,
    handoff_bytes: Vec<u8>,
    decision: PathBuf,
}

struct Code {
    dir: PathBuf,
    fingerprint: Vec<u8>,
}

struct Plan {
    dir: Option<PathBuf>,
    handoff: Option<Vec<u8>>,
    decision: Option<Vec<u8>>,
    old_decision: Option<Vec<u8>>,
    decision_bytes: Vec<u8>,
    decision_missing: bool,
    changes_needed: bool,
    code: Option<Code>,
}

fn git_status(dir: &Path, args: &[&str]) -> Option<std::process::Output> {
    issue::command("git", dir)
        .ok()?
        .env("LC_ALL", "C")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .arg("-c")
        .arg("color.status=false")
        .args(["-c", "advice.statusHints=false"])
        .args(args)
        .output()
        .ok()
        .filter(|out| out.status.success())
}

fn check_git_state(dir: &Path, shown: &str) -> Result<(), u8> {
    let failed = || {
        refused(
            format!("git could not check the worktree of {shown}.").as_bytes(),
            b"run this command again",
        )
    };
    let unmerged = issue::git_stdout(dir, &["ls-files", "--unmerged", "-z"]).ok_or_else(failed)?;
    if !unmerged.is_empty() {
        return Err(refused(
            format!("the index of {shown} has conflicts.").as_bytes(),
            b"a person finishes or stops the Git operation and runs this command again",
        ));
    }
    let out = git_status(
        dir,
        &[
            "status",
            "--long",
            "--untracked-files=no",
            "--ignore-submodules=all",
            "--",
            ":(top,exclude,glob)**",
        ],
    )
    .ok_or_else(failed)?;
    let head =
        |name: &str| issue::git_stdout(dir, &["rev-parse", "--verify", "-q", name]).is_some();
    let mut ops = Vec::new();
    if head("MERGE_HEAD") {
        ops.push("a merge");
    }
    if out
        .stdout
        .starts_with(b"interactive rebase in progress; onto ")
        || out.stdout.starts_with(b"rebase in progress; onto ")
        || head("REBASE_HEAD")
    {
        ops.push("a rebase");
    }
    if head("CHERRY_PICK_HEAD")
        || text::lines(&out.stdout).any(|line| line == b"Cherry-pick currently in progress.")
    {
        ops.push("a cherry-pick");
    }
    if !ops.is_empty() {
        let message = format!("{shown} is in the middle of {}.", ops.join(" and "));
        return Err(refused(
            message.as_bytes(),
            b"a person finishes or stops the Git operation and runs this command again",
        ));
    }
    let out = issue::command("git", dir)
        .ok()
        .and_then(|mut cmd| {
            cmd.args([
                "--no-optional-locks",
                "status",
                "--porcelain=v2",
                "-z",
                "--no-renames",
                "--ignore-submodules=none",
                "--untracked-files=normal",
                "--",
                ".",
                close::CODE_EXCLUDE,
            ])
            .output()
            .ok()
        })
        .filter(|out| out.status.success())
        .ok_or_else(failed)?;
    for entry in out.stdout.split(|b| *b == 0) {
        if !(entry.starts_with(b"1 ") || entry.starts_with(b"2 ")) {
            continue;
        }
        let Some(sub) = entry.split(|b| *b == b' ').nth(2) else {
            continue;
        };
        if sub.starts_with(b"S") && sub.get(2..4).is_some_and(|d| d != b"..") {
            return Err(refused(
                format!("a submodule of {shown} has uncommitted changes.").as_bytes(),
                b"a person commits or removes the submodule edits, then runs this command again",
            ));
        }
    }
    Ok(())
}

fn preflight(
    issue: &Issue,
    loop_name: &[u8],
    reason: &str,
    no_audit: bool,
    caller: Caller,
    round: &str,
    files: &RoundFiles,
) -> Result<Plan, u8> {
    let loop_cmd = issue::loop_command(issue, loop_name);
    let id = issue.id.as_bytes();
    let retry: &[u8] = b"run this command again";
    let decision = &files.decision;
    if missing(decision) {
        if !no_audit {
            let mut next = loop_cmd.to_vec();
            next.extend_from_slice(b" audit ");
            next.extend_from_slice(id);
            let message = format!(
                "{} has no decision of {round}: audit it, or run this command with --no-audit.",
                issue.id
            );
            return Err(refused(message.as_bytes(), &next));
        }
        let body = format!(
            "{} accepted this round with no audit: {reason}",
            caller.title()
        );
        let digits = round.strip_prefix("round-").unwrap_or(round);
        return Ok(Plan {
            dir: None,
            handoff: None,
            decision: Some(decision_doc(id, digits, &body, caller)),
            old_decision: None,
            decision_bytes: Vec::new(),
            decision_missing: true,
            changes_needed: false,
            code: None,
        });
    }
    let unreadable = || {
        let rel = decision.strip_prefix(&issue.root).unwrap_or(decision);
        let message = format!(
            "{} exists but is not a readable file.",
            String::from_utf8_lossy(&path_bytes(rel))
        );
        refused(
            message.as_bytes(),
            b"a person removes it, then runs this command again",
        )
    };
    if !decision.is_file() {
        return Err(unreadable());
    }
    let decision_bytes = match fs::read(decision) {
        Ok(bytes) => bytes,
        Err(_) => return Err(unreadable()),
    };
    let changes_needed = match issue::verdict(decision).as_str() {
        "accepted" | "accepted with notes" => false,
        "changes needed" => true,
        "missing Verdict section" => {
            let rel = decision.strip_prefix(&issue.root).unwrap_or(decision);
            let message = format!(
                "the {round} decision of {} is not accepted: {} has no ## Verdict heading.",
                issue.id,
                String::from_utf8_lossy(&path_bytes(rel))
            );
            return Err(refused(message.as_bytes(), &next_step(issue, loop_name)));
        }
        verdict => {
            let message = format!(
                "the {round} decision of {} is \"{verdict}\", not \"accepted\".",
                issue.id
            );
            return Err(refused(message.as_bytes(), &next_step(issue, loop_name)));
        }
    };
    let worktree = issue::last_value(&files.handoff_bytes, b"Worktree: ", b"")
        .filter(|value| !value.is_empty())
        .unwrap_or_default();
    let shown = String::from_utf8_lossy(&worktree);
    let code_path = issue.root.join(os_from_bytes(&worktree));
    let top = issue::git_stdout(&code_path, &["rev-parse", "--show-toplevel"])
        .map(|out| issue::strip_git_terminator(&out).to_vec())
        .filter(|out| !out.is_empty());
    let Some(top) = top else {
        let message = format!(
            "the worktree recorded in the {round} handoff of {} is not a git repository: {shown}.",
            issue.id
        );
        return Err(refused(
            message.as_bytes(),
            b"a person restores the worktree and runs this command again",
        ));
    };
    let top = PathBuf::from(os_from_bytes(&top));
    check_git_state(&top, &shown)?;
    let current = match fingerprint::checked_at(&top) {
        fingerprint::FingerprintAt::Found(current) => current,
        _ => {
            return Err(refused(
                format!("git could not get the code fingerprint of {shown}.").as_bytes(),
                retry,
            ));
        }
    };
    let recorded = issue::last_value(&files.handoff_bytes, b"Fingerprint: ", b"HEAD ");
    if changes_needed {
        if recorded.as_deref() != Some(current.as_slice()) {
            let message = format!(
                "the code of {} is not the code of the {round} handoff.",
                issue.id
            );
            return Err(refused(
                message.as_bytes(),
                b"a person restores the worktree code, then runs this command again",
            ));
        }
        let next = accepted_changes_decision(decision, &decision_bytes, reason, caller);
        return Ok(Plan {
            dir: None,
            handoff: None,
            decision: Some(next),
            old_decision: Some(decision_bytes.clone()),
            decision_bytes,
            decision_missing: false,
            changes_needed: true,
            code: Some(Code {
                dir: top,
                fingerprint: current,
            }),
        });
    }
    if recorded == Some(current.clone()) {
        let message = format!(
            "the code of {} did not change after the acceptance of {round}.",
            issue.id
        );
        return Err(refused(message.as_bytes(), &next_step(issue, loop_name)));
    }
    let branch = issue::git_stdout(&code_path, &["symbolic-ref", "-q", "--short", "HEAD"])
        .map(|out| issue::strip_git_terminator(&out).to_vec())
        .filter(|out| !out.is_empty());
    let Some(branch) = branch else {
        return Err(refused(
            format!("{shown} is not on a branch (detached HEAD).").as_bytes(),
            b"a person checks out the work branch there, then runs this command again",
        ));
    };
    let old = close::accepted_tree(&files.handoff).filter(|tree| tree_oid(&top, tree));
    let next_round = status::round_name(issue.rounds + 1);
    let (changes, mut evidence) = match &old {
        Some(old) => {
            let Ok(new) = close::current_code_tree(&top) else {
                return Err(refused(
                    format!("git could not build the code tree of {shown}.").as_bytes(),
                    retry,
                ));
            };
            let Some(changes) = path_diff(&top, old, &new) else {
                return Err(refused(
                    format!(
                        "git could not diff the accepted code and the worktree of {}.",
                        issue.id
                    )
                    .as_bytes(),
                    retry,
                ));
            };
            let mut evidence = b"Accepted tree: ".to_vec();
            evidence.extend_from_slice(old);
            evidence.extend_from_slice(b"\nCurrent tree: ");
            evidence.extend_from_slice(&new);
            (changes, evidence)
        }
        None => (
            b"The accepted code is not known. The lead audits the full change.".to_vec(),
            b"| Item | Evidence (test file:line, or command and result) |\n| --- | --- |".to_vec(),
        ),
    };
    let contract_notes = issue::section_text(&files.handoff_bytes, "Contract notes");
    let contract_notes = if contract_notes.trim_ascii().is_empty() {
        b"".as_slice()
    } else {
        evidence.extend_from_slice(
            format!("\n\nOld evidence: [{round} handoff](../{round}/handoff.md).").as_bytes(),
        );
        contract_notes.as_slice()
    };
    let next = format!("{:02}", issue.rounds + 1);
    let summary = format!(
        "Change after acceptance of round {:02}: {reason}",
        issue.rounds
    );
    let next_dir = issue.path(&format!("review/{next_round}"));
    let top_bytes = path_bytes(&top);
    let place = CodePlace {
        worktree: &top_bytes,
        branch: &branch,
        fingerprint: &current,
    };
    let new_handoff = handoff_doc(
        id,
        &next,
        &summary,
        &changes,
        &evidence,
        contract_notes,
        &place,
    );
    let decision = no_audit.then(|| {
        let body = format!(
            "{} accepted this round with no audit: {reason}",
            caller.title()
        );
        decision_doc(id, &next, &body, caller)
    });
    Ok(Plan {
        dir: Some(next_dir),
        handoff: Some(new_handoff),
        decision,
        old_decision: None,
        decision_bytes,
        decision_missing: false,
        changes_needed: false,
        code: Some(Code {
            dir: top,
            fingerprint: current,
        }),
    })
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let loop_name = issue::loop_name(self_path);
    let Some((id, rest)) = args.split_first() else {
        return usage_refuse(&loop_name, None);
    };
    if id.is_empty()
        || id.as_encoded_bytes()[0] == b'-'
        || id.as_encoded_bytes().iter().any(u8::is_ascii_whitespace)
    {
        return usage_refuse(&loop_name, None);
    }
    let mut reason: Option<Vec<u8>> = None;
    let mut no_audit = false;
    let mut by_navigator = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_encoded_bytes() {
            b"--no-audit" if !no_audit => {
                no_audit = true;
                i += 1;
            }
            b"--by" if !by_navigator => {
                let Some(value) = rest.get(i + 1) else {
                    return usage_refuse(&loop_name, Some(id));
                };
                if value.as_encoded_bytes() != b"navigator" {
                    return usage_refuse(&loop_name, Some(id));
                }
                by_navigator = true;
                i += 2;
            }
            b"--reason" if reason.is_none() => {
                let Some(value) = rest.get(i + 1) else {
                    return usage_refuse(&loop_name, Some(id));
                };
                if matches!(
                    value.as_encoded_bytes(),
                    b"--no-audit" | b"--reason" | b"--by"
                ) {
                    return usage_refuse(&loop_name, Some(id));
                }
                reason = Some(value.as_encoded_bytes().to_vec());
                i += 2;
            }
            _ => return usage_refuse(&loop_name, Some(id)),
        }
    }
    let caller = if by_navigator {
        Caller::Navigator
    } else {
        Caller::Person
    };
    let Some(reason_bytes) = reason else {
        return usage_refuse(&loop_name, Some(id));
    };
    let Ok(reason) = String::from_utf8(reason_bytes) else {
        return usage_refuse(&loop_name, Some(id));
    };
    if reason.trim().is_empty() || line_break(&reason) {
        return usage_refuse(&loop_name, Some(id));
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(_) => {
            return crate::refuse(
                b"the issue could not be read.",
                Some(b"check the issue number and registry, then run this command again"),
            );
        }
    };
    let (issue, registry) = match issue::load_for_acceptance(id, &here) {
        Ok(found) => found,
        Err(_) => {
            return crate::refuse(
                b"the issue could not be read.",
                Some(b"check the issue number and registry, then run this command again"),
            );
        }
    };
    let recovered = match billet::store::review_pending(&registry) {
        Ok(true) => match billet::store::recover_acceptance(&registry, &issue.key) {
            Ok(key) => key,
            Err(error) => return Ok(save_failed(&issue.id, &error)),
        },
        Ok(false) => None,
        Err(error) => return Ok(save_failed(&issue.id, &error)),
    };
    if recovered.as_deref() == Some(issue.key.as_str()) {
        let Ok((issue, _)) = issue::load_for_acceptance(id, &here) else {
            return Ok(save_failed(&issue.id, "the issue could not be read"));
        };
        let state = SessionState::new(&issue);
        if crate::engine::read_stop(&state)
            .is_some_and(|stop| crate::engine::stale_changes_needed_stop(&issue, &stop))
        {
            crate::engine::clear_stop(&state);
        }
        return print_already_saved(&issue, &loop_name);
    }
    let state = SessionState::new(&issue);
    if issue.status == "review"
        && crate::engine::read_stop(&state)
            .is_some_and(|stop| crate::engine::stale_changes_needed_stop(&issue, &stop))
    {
        crate::engine::clear_stop(&state);
        return print_already_saved(&issue, &loop_name);
    }
    let loop_cmd = issue::loop_command(&issue, &loop_name);
    let changes_needed = issue.rounds > issue.reopen_rounds && {
        let decision = issue.path(&format!(
            "review/{}/decision.md",
            status::round_name(issue.rounds)
        ));
        decision.is_file() && issue::verdict(&decision) == "changes needed"
    };
    if issue.status != "review" && !(issue.status == "claimed" && changes_needed) {
        let message = format!(
            "{} is {}: there is no review round to accept.",
            issue.id, issue.status
        );
        return crate::refuse(message.as_bytes(), Some(&next_step(&issue, &loop_name)));
    }
    if let Some(rel) = status::gate_accepted(&issue, issue.rounds) {
        let (message, next) = status::gate_accepted_refusal(&issue, &rel, &loop_name);
        return crate::refuse(&message, Some(&next));
    }
    if audit_running(&issue) {
        return crate::refuse(
            format!("an audit session of {} is still running.", issue.id).as_bytes(),
            Some(b"wait for the audit to end, then run this command again"),
        );
    }
    let _issue_lock = if state.dir.is_dir() {
        crate::engine::lock_issue(&state).ok()
    } else {
        None
    };
    if changes_needed && crate::engine::in_active_run(&issue, &state) {
        let answer_next = || {
            let loop_cmd = issue::loop_command(&issue, &loop_name);
            if state.run_kind() == "cruise" {
                let mut next = b"run ".to_vec();
                next.extend_from_slice(&loop_cmd);
                next.extend_from_slice(b" navigate cruise again");
                next
            } else {
                let mut next = loop_cmd;
                next.extend_from_slice(b" session wait ");
                next.extend_from_slice(issue.id.as_bytes());
                next
            }
        };
        if let Some(answer) = crate::engine::read_answer(&state)
            && crate::engine::answer_for_changes_needed_stop(&issue, &answer)
        {
            let message = format!(
                "the changes needed stop of {} already has a queued answer: {}.",
                issue.id, answer.answer
            );
            return crate::refuse(message.as_bytes(), Some(&answer_next()));
        }
        if crate::engine::changes_needed_rework_taken(&issue, &state) {
            let message = format!(
                "the changes needed stop of {} already has the answer: rework.",
                issue.id
            );
            return crate::refuse(message.as_bytes(), Some(&answer_next()));
        }
        if state.run_kind() != "cruise" || !crate::engine::open_changes_needed_stop(&issue, &state)
        {
            let message = format!(
                "{} is in an active run with no open changes needed stop.",
                issue.id
            );
            return crate::refuse(message.as_bytes(), Some(&answer_next()));
        }
    }
    let round = status::round_name(issue.rounds);
    let rel = format!("review/{round}");
    let handoff = issue.path(&format!("{rel}/handoff.md"));
    if !handoff.is_file() {
        return crate::refuse(
            format!("the {round} handoff of {} is missing.", issue.id).as_bytes(),
            Some(&rework_next(&issue)),
        );
    }
    let handoff_bytes = match fs::read(&handoff) {
        Ok(bytes) => bytes,
        Err(_) => {
            return crate::refuse(
                format!("the {round} handoff of {} could not be read.", issue.id).as_bytes(),
                Some(b"run this command again"),
            );
        }
    };
    let handoff_ok = issue::last_value(&handoff_bytes, b"Worktree: ", b"")
        .is_some_and(|v| !v.is_empty())
        && issue::last_value(&handoff_bytes, b"Branch: ", b"").is_some_and(|v| !v.is_empty())
        && issue::last_value(&handoff_bytes, b"Fingerprint: ", b"HEAD ").is_some();
    if !handoff_ok {
        return crate::refuse(
            format!("the {round} handoff of {} is missing.", issue.id).as_bytes(),
            Some(&rework_next(&issue)),
        );
    }
    let files = RoundFiles {
        handoff,
        handoff_bytes,
        decision: issue.path(&format!("{rel}/decision.md")),
    };
    let plan = match preflight(
        &issue, &loop_name, &reason, no_audit, caller, &round, &files,
    ) {
        Ok(plan) => plan,
        Err(code) => return Ok(code),
    };
    let lock = match billet::store::lock_for_acceptance(&registry) {
        Ok(lock) => lock,
        Err(message) => return Ok(save_failed(&issue.id, &message)),
    };
    let loaded = match billet::store::find(&registry, &issue.key) {
        Ok(Some(loaded)) => loaded,
        Ok(None) => {
            return crate::refuse(
                format!("the registry has no issue file of {}.", issue.id).as_bytes(),
                Some(b"run this command again"),
            );
        }
        Err(message) => return crate::refuse(message.as_bytes(), Some(b"run this command again")),
    };
    let unchanged = loaded.issue.status.as_str() == issue.status
        && loaded.issue.history == issue.history
        && !audit_running(&issue)
        && fs::read(&files.handoff).is_ok_and(|bytes| bytes == files.handoff_bytes);
    let docs_unchanged = if let Some(dir) = &plan.dir {
        missing(dir) && fs::read(&files.decision).is_ok_and(|bytes| bytes == plan.decision_bytes)
    } else if plan.decision_missing {
        missing(&files.decision)
    } else {
        fs::read(&files.decision).is_ok_and(|bytes| bytes == plan.decision_bytes)
    };
    if !unchanged || !docs_unchanged {
        return crate::refuse(
            format!("{} changed while it was checked.", issue.id).as_bytes(),
            Some(b"run this command again"),
        );
    }
    if let Some(code) = &plan.code {
        let dir_bytes = path_bytes(&code.dir);
        let shown = String::from_utf8_lossy(&dir_bytes);
        if let Err(rc) = check_git_state(&code.dir, &shown) {
            return Ok(rc);
        }
        let now = match fingerprint::checked_at(&code.dir) {
            fingerprint::FingerprintAt::Found(now) => now,
            _ => Vec::new(),
        };
        if now != code.fingerprint {
            return crate::refuse(
                format!("{} changed while it was checked.", issue.id).as_bytes(),
                Some(b"run this command again"),
            );
        }
    }
    let stamp = billet::clock::now_stamp();
    let next = format!("{:02}", issue.rounds + 1);
    let note = if plan.changes_needed {
        format!(
            "accepted round {:02} with changes not done: {reason}",
            issue.rounds
        )
    } else if plan.dir.is_some() {
        format!(
            "accepted change after round {:02}: {reason} (round {next})",
            issue.rounds
        )
    } else {
        format!("accepted round {:02} with no audit: {reason}", issue.rounds)
    };
    let mut saved = loaded.issue.clone();
    if plan.changes_needed {
        saved.status = billet::issue::Status::Review;
    }
    if !saved.notes.is_empty() {
        saved.notes.push('\n');
    }
    saved
        .notes
        .push_str(&format!("- {stamp} {}: {note}", caller.label()));
    if plan.dir.is_some() {
        if !saved.history.is_empty() {
            saved.history.push('\n');
        }
        saved.history.push_str(&format!(
            "- {stamp} submitted for review after acceptance of round {:02}",
            issue.rounds
        ));
    }
    saved.updated_at = Some(billet::clock::now_iso());
    let tx_round = u64::try_from(issue.rounds + i64::from(plan.dir.is_some())).unwrap_or(0);
    if let Err(error) = billet::store::write_acceptance(
        &lock,
        &loaded,
        &saved,
        tx_round,
        plan.handoff.as_deref(),
        plan.decision.as_deref(),
        plan.old_decision.as_deref(),
    ) {
        return Ok(save_failed(&issue.id, &error));
    }
    drop(lock);
    if plan.changes_needed {
        let state = SessionState::new(&issue);
        if crate::engine::read_stop(&state)
            .is_some_and(|stop| crate::engine::stale_changes_needed_stop(&issue, &stop))
        {
            crate::engine::clear_stop(&state);
        }
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{note}")?;
    out.write_all(b"Next: ")?;
    out.write_all(&loop_cmd)?;
    if plan.dir.is_some() && !no_audit {
        out.write_all(b" audit ")?;
    } else {
        out.write_all(b" close ")?;
    }
    out.write_all(issue.id.as_bytes())?;
    out.write_all(b"\n")?;
    Ok(0)
}

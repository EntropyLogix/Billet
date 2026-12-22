use crate::issue::{
    self, Issue, command, git_run, items, loop_command, loop_name, made_by, note_fields,
    role_command, role_note, section, summary, verdict,
};
use crate::session_state::{self, SessionState};
use crate::{fingerprint, os_from_bytes, path_bytes};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

fn refuse(message: &[u8]) -> io::Result<u8> {
    crate::refuse(message, None)
}

pub(crate) fn round_name(n: i64) -> String {
    format!("round-{n:02}")
}

pub(crate) fn sorted_dir(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map(|list| {
            list.filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default();
    entries.sort_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
    entries
}

pub(crate) fn audit_reports(dir: &Path) -> Vec<(String, PathBuf)> {
    sorted_dir(dir)
        .into_iter()
        .filter(|path| path.is_file())
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?.strip_suffix(".md")?;
            let name = name.strip_prefix("audit-")?;
            Some((name.to_string(), path))
        })
        .collect()
}

fn extra_reports(dir: &Path) -> String {
    audit_reports(dir)
        .into_iter()
        .filter(|(name, _)| name != "lead")
        .map(|(name, _)| name)
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn recorded(path: &Path, key: &str) -> Option<Vec<u8>> {
    let text = fs::read(path).ok()?;
    let prefix = format!("{key}: ");
    issue::last_value(&text, prefix.as_bytes(), b"").filter(|value| !value.is_empty())
}

pub(crate) fn pending_first(notes: &str) -> &str {
    let mut role = "";
    for line in notes.split_terminator('\n') {
        let Some((_, who, text)) = note_fields(line) else {
            continue;
        };
        if text.starts_with("designer first:") {
            role = "designer";
        } else if text.starts_with("architect first:") {
            role = "architect";
        } else if (who == "designer" && role == "designer" && text.starts_with("design ready:"))
            || (who == "architect" && role == "architect" && text.starts_with("contract ready:"))
        {
            role = "";
        }
    }
    role
}

fn last_step(notes: &str) -> &str {
    let mut step = "";
    for line in notes.split_terminator('\n') {
        if let Some((_, who, _)) = note_fields(line)
            && matches!(who, "designer" | "architect" | "contract-auditor")
        {
            step = who;
        }
    }
    step
}

pub(crate) fn preparation_choices(prepared: &str) -> &str {
    let rest = prepared
        .split_once("preparation: ")
        .map(|(_, rest)| rest)
        .unwrap_or(prepared);
    rest.split_once(": ")
        .map(|(choices, _)| choices)
        .unwrap_or(rest)
}

pub(crate) fn prepared_audit(prepared: &str) -> &str {
    let choices = preparation_choices(prepared);
    if choices.contains("contract audit not needed") {
        "not needed"
    } else if choices.contains("contract audit done by hand") {
        "done by hand"
    } else if choices.contains("contract audit needed") {
        "needed"
    } else {
        "not decided"
    }
}

const PREPARATION_VALUES: &[&str] = &["needed", "not needed", "done by hand", "not asked"];

fn has_preparation_choice(choices: &str, role: &str, value: &str) -> bool {
    choices.contains(&format!("{role} {value}"))
}

pub(crate) fn preparation_choice(prepared: &str, role: &str) -> &'static str {
    let choices = preparation_choices(prepared);
    for &value in PREPARATION_VALUES {
        if has_preparation_choice(choices, role, value) {
            return match value {
                "needed" => "needed",
                "not needed" => "not needed",
                "done by hand" => "done by hand",
                _ => "not asked",
            };
        }
    }
    "none"
}

pub(crate) fn preparation_is_full(prepared: &str) -> bool {
    let choices = preparation_choices(prepared);
    ["designer", "architect", "contract audit"]
        .iter()
        .all(|role| {
            PREPARATION_VALUES
                .iter()
                .any(|value| has_preparation_choice(choices, role, value))
        })
}

pub(crate) fn prepared_auditors(prepared: &str) -> Option<&'static str> {
    let choices = preparation_choices(prepared);
    if choices.contains("auditors lead") {
        Some("lead")
    } else if choices.contains("auditors extra") {
        Some("extra")
    } else {
        None
    }
}

pub(crate) fn preparation_note(notes: &str) -> Option<String> {
    notes.split_terminator('\n').rev().find_map(|line| {
        let (stamp, who, text) = note_fields(line)?;
        (matches!(who, "supervisor" | "navigator") && text.starts_with("preparation: "))
            .then(|| format!("{stamp}: {text}"))
    })
}

pub(crate) fn preparation_signer(notes: &str) -> Option<&'static str> {
    notes.split_terminator('\n').rev().find_map(|line| {
        let (_, who, text) = note_fields(line)?;
        if !text.starts_with("preparation: ") {
            return None;
        }
        match who {
            "supervisor" => Some("supervisor"),
            "navigator" => Some("navigator"),
            _ => None,
        }
    })
}

pub(crate) fn contract_holder(issue: &Issue) -> &str {
    if issue.status != "claimed" {
        return "";
    }
    match issue.assignee.as_str() {
        "designer" | "architect" | "contract-auditor" => issue.assignee.as_str(),
        _ => "",
    }
}

pub(crate) fn contract_authors(issue: &Issue) -> &'static str {
    let designer = role_note("designer", &issue.notes).is_some();
    let architect = role_note("architect", &issue.notes).is_some();
    match (designer, architect) {
        (true, true) => "designer architect",
        (true, false) => "designer",
        (false, true) => "architect",
        (false, false) => "",
    }
}

pub(crate) fn finding_owners(issue: &Issue) -> &'static str {
    let section = section(&issue.path("contract-audit.md"), "Findings");
    let mut designer = false;
    let mut architect = false;
    for line in crate::text::lines(&section) {
        if let Some(owner) = line.strip_prefix(b"- Owner:") {
            let start = owner
                .iter()
                .position(|b| !matches!(b, b' ' | b'\t'))
                .unwrap_or(owner.len());
            let end = owner
                .iter()
                .rposition(|b| !matches!(b, b' ' | b'\t'))
                .map_or(start, |i| i + 1);
            let owner = &owner[start..end];
            designer |= owner == b"designer";
            architect |= owner == b"architect";
        }
    }
    match (designer, architect) {
        (true, true) => "designer architect",
        (true, false) => "designer",
        (false, true) => "architect",
        (false, false) => "",
    }
}

fn archive_last_note(issue: &Issue) -> String {
    issue
        .notes
        .split_terminator('\n')
        .rev()
        .find_map(|line| {
            let (_, who, text) = note_fields(line)?;
            matches!(who, "archivist" | "archive-auditor").then(|| format!("{who}: {text}"))
        })
        .unwrap_or_default()
}

pub(crate) struct Archive {
    pub(crate) top: PathBuf,
    pub(crate) prefix: String,
    head: Option<Vec<u8>>,
}

impl Archive {
    pub(crate) fn head(&mut self, root: &Path) -> bool {
        if self.head.is_none() {
            let out = git_run(
                root,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    OsStr::new("HEAD"),
                ],
            );
            self.head = out
                .filter(|out| out.status.success())
                .map(|out| issue::strip_git_terminator(&out.stdout).to_vec());
        }
        self.head.is_some()
    }

    pub(crate) fn head_id(&self) -> &[u8] {
        self.head.as_deref().unwrap_or_default()
    }
}

pub(crate) fn archive_top(root: &Path) -> Option<Archive> {
    let top = command("git", root)
        .ok()?
        .args(["rev-parse", "--show-toplevel"])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    let top =
        crate::paths::canonical(os_from_bytes(issue::strip_git_terminator(&top.stdout))).ok()?;
    let prefix = root
        .strip_prefix(&top)
        .ok()
        .filter(|rel| !rel.as_os_str().is_empty())
        .map(|rel| format!("{}/", String::from_utf8_lossy(&path_bytes(rel))))
        .unwrap_or_default();
    Some(Archive {
        top,
        prefix,
        head: None,
    })
}

fn archive_setup(root: &Path) -> Option<Archive> {
    let mut archive = archive_top(root)?;
    archive.head(root).then_some(archive)
}

pub(crate) fn archive_safe_paths(root: &Path, docs: &str) -> bool {
    let parent = match docs.rsplit_once('/') {
        Some((parent, _)) => parent,
        None => "",
    };
    for directory in [root.join(".blt"), root.join(parent), root.join(docs)] {
        if directory.is_symlink() || (directory.exists() && !directory.is_dir()) {
            return false;
        }
    }
    let output = root.join(docs).join("summary.md");
    !output.is_symlink() && (!output.exists() || output.is_file())
}

pub(crate) fn archive_is_archived(root: &Path, docs: &str) -> bool {
    if !archive_safe_paths(root, docs) {
        return false;
    }
    if !root.join(docs).join("summary.md").is_file() {
        return false;
    }
    fs::read_dir(root.join(docs)).is_ok_and(|mut entries| {
        entries.all(|item| item.is_ok_and(|entry| entry.file_name() == "summary.md"))
    })
}

pub(crate) fn archive_status(root: &Path, docs: &str, skip_summary: bool) -> Option<Vec<u8>> {
    let mut args: Vec<OsString> = vec![
        OsStr::new("--no-optional-locks").into(),
        OsStr::new("status").into(),
        OsStr::new("--porcelain").into(),
        OsStr::new("--ignored").into(),
        OsStr::new("--untracked-files=all").into(),
        OsStr::new("--").into(),
        OsStr::new(docs).into(),
    ];
    if skip_summary {
        args.push(OsString::from(format!(":(exclude){docs}/summary.md")));
    }
    let out = git_run(root, &args)?;
    out.status.success().then_some(out.stdout)
}

pub(crate) fn archive_others(root: &Path, docs: &str) -> bool {
    let summary = root.join(docs).join("summary.md");
    let mut stack = vec![root.join(docs)];
    while let Some(dir) = stack.pop() {
        let Ok(list) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in list.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() && !meta.is_symlink() {
                stack.push(path);
            } else if path != summary {
                return true;
            }
        }
    }
    false
}

fn archive_git<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Option<Output> {
    command("git", dir)
        .ok()?
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .ok()
}

pub(crate) fn archive_head_summary_only(archive: &Archive, docs: &str) -> bool {
    let path = format!("{}{}", archive.prefix, docs);
    let listed = archive_git(
        &archive.top,
        &[
            OsStr::new("--literal-pathspecs"),
            OsStr::new("ls-tree"),
            OsStr::new("-r"),
            OsStr::new("-z"),
            OsStr::new("--name-only"),
            os_from_bytes(archive.head_id()).as_os_str(),
            OsStr::new("--"),
            OsStr::new(&path),
        ],
    )
    .map(|out| out.stdout)
    .unwrap_or_default();
    if listed.iter().filter(|b| **b == 0).count() != 1 {
        return false;
    }
    let object = format!(
        "{}:{path}/summary.md",
        String::from_utf8_lossy(archive.head_id())
    );
    git_run(
        &archive.top,
        &[
            OsStr::new("cat-file"),
            OsStr::new("-t"),
            OsStr::new(&object),
        ],
    )
    .is_some_and(|out| out.status.success() && out.stdout == b"blob\n")
}

fn tree_list(archive: &Archive, path: &[u8]) -> Option<Vec<Vec<u8>>> {
    let out = archive_git(
        &archive.top,
        &[
            OsStr::new("--literal-pathspecs"),
            OsStr::new("ls-tree"),
            os_from_bytes(archive.head_id()).as_os_str(),
            OsStr::new("--"),
            os_from_bytes(path).as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| out.stdout)?;
    Some(
        out.split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| line.to_vec())
            .collect(),
    )
}

pub(crate) fn archive_old_files(archive: &Archive, docs: &str) -> Vec<u8> {
    let path = format!("{}{}", archive.prefix, docs);
    archive_git(
        &archive.top,
        &[
            OsStr::new("--literal-pathspecs"),
            OsStr::new("ls-tree"),
            OsStr::new("-r"),
            OsStr::new("-z"),
            os_from_bytes(archive.head_id()).as_os_str(),
            OsStr::new("--"),
            OsStr::new(&path),
        ],
    )
    .map(|out| out.stdout)
    .unwrap_or_default()
}

pub(crate) fn hash_file(top: &Path, file: &Path) -> Option<Vec<u8>> {
    let file = crate::paths::plain(file);
    let out = command("git", top)
        .ok()?
        .args([
            OsStr::new("hash-object"),
            OsStr::new("--no-filters"),
            OsStr::new("--"),
            file.as_os_str(),
        ])
        .stderr(Stdio::inherit())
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

fn executable(file: &Path) -> bool {
    #[cfg(unix)]
    {
        crate::unix::can_execute(file)
    }
    #[cfg(windows)]
    {
        let _ = file;
        false
    }
}

pub(crate) fn archive_documents_match(
    archive: &Archive,
    directory: &Path,
    docs: &str,
    skip_summary: bool,
) -> bool {
    if directory.is_symlink() {
        return false;
    }
    let tree = format!("{}^{{tree}}", String::from_utf8_lossy(archive.head_id()));
    let verified = archive_git(&archive.top, &["rev-parse", "-q", "--verify", &tree])
        .is_some_and(|out| out.status.success());
    if !verified {
        return false;
    }
    let mut saved = {
        let path = format!("{}{}", archive.prefix, docs);
        let out = archive_git(
            &archive.top,
            &[
                OsStr::new("--literal-pathspecs"),
                OsStr::new("ls-tree"),
                OsStr::new("-r"),
                OsStr::new("-z"),
                OsStr::new("--name-only"),
                os_from_bytes(archive.head_id()).as_os_str(),
                OsStr::new("--"),
                OsStr::new(&path),
            ],
        )
        .map(|out| out.stdout)
        .unwrap_or_default();
        out.iter().filter(|b| **b == 0).count()
    };
    if skip_summary {
        let object = format!(
            "{}:{}{}/summary.md",
            String::from_utf8_lossy(archive.head_id()),
            archive.prefix,
            docs
        );
        let saved_summary = git_run(
            &archive.top,
            &[
                OsStr::new("cat-file"),
                OsStr::new("-t"),
                OsStr::new(&object),
            ],
        )
        .is_some_and(|out| out.status.success() && out.stdout == b"blob\n");
        if saved_summary {
            let Some(without_summary) = saved.checked_sub(1) else {
                return false;
            };
            saved = without_summary;
        }
    }
    let mut disk = 0usize;
    if directory.is_dir() {
        let mut stack = vec![directory.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(list) = fs::read_dir(&dir) else {
                return false;
            };
            for entry in list {
                let Ok(entry) = entry else {
                    return false;
                };
                let file = entry.path();
                let meta = match fs::symlink_metadata(&file) {
                    Ok(meta) => meta,
                    Err(_) => return false,
                };
                if meta.is_dir() && !meta.is_symlink() {
                    stack.push(file);
                    continue;
                }
                if !meta.is_file() || meta.is_symlink() {
                    return false;
                }
                if file.as_os_str().as_encoded_bytes().contains(&b'\n') {
                    return false;
                }
                let Ok(rel) = file.strip_prefix(directory) else {
                    return false;
                };
                if skip_summary && rel == Path::new("summary.md") {
                    continue;
                }
                let mut wanted = format!("{}{}/", archive.prefix, docs).into_bytes();
                wanted.extend_from_slice(&path_bytes(rel));
                let Some(entries) = tree_list(archive, &wanted) else {
                    return false;
                };
                let mode = if executable(&file) {
                    "100755"
                } else {
                    "100644"
                };
                let Some(hash) = hash_file(&archive.top, &file) else {
                    return false;
                };
                let expected = format!("{mode} blob {}", String::from_utf8_lossy(&hash));
                let matched = entries.iter().any(|line| {
                    line.split(|b| *b == b'\t')
                        .next()
                        .is_some_and(|head| head == expected.as_bytes())
                });
                if !matched {
                    return false;
                }
                disk += 1;
            }
        }
    } else if directory.symlink_metadata().is_ok() {
        return false;
    }
    saved == disk
}

pub(crate) fn archive_clean(archive: &Archive, root: &Path, docs: &str) -> bool {
    let Some(dirty) = archive_status(root, docs, false) else {
        return false;
    };
    dirty.is_empty() && archive_documents_match(archive, &root.join(docs), docs, false)
}

pub(crate) fn archive_state(issue: &Issue) -> &'static str {
    if archive_is_archived(&issue.root, &issue.docs) {
        match archive_setup(&issue.root) {
            Some(archive)
                if !archive_clean(&archive, &issue.root, &issue.docs)
                    && !archive_head_summary_only(&archive, &issue.docs) =>
            {
                "uncommitted"
            }
            _ => "committed",
        }
    } else {
        let dir = issue.docs_path();
        let summary = dir.join("summary.md");
        let mut stack = vec![dir];
        let mut others = false;
        while let Some(dir) = stack.pop() {
            let Ok(list) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in list.flatten() {
                let path = entry.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.is_dir() {
                    stack.push(path);
                } else if path != summary {
                    others = true;
                }
            }
        }
        if others { "full" } else { "none" }
    }
}

pub(crate) fn issue_files(issue: &Issue) -> Vec<Vec<u8>> {
    let pattern = format!(":(glob).blt/*/{}.md", issue.key);
    let out = git_run(
        &issue.root,
        &[
            OsStr::new("--no-optional-locks"),
            OsStr::new("status"),
            OsStr::new("--porcelain"),
            OsStr::new("-z"),
            OsStr::new("--untracked-files=all"),
            OsStr::new("--no-renames"),
            OsStr::new("--"),
            OsStr::new(&pattern),
            os_from_bytes(issue.docs.as_bytes()).as_os_str(),
        ],
    )
    .map(|out| out.stdout)
    .unwrap_or_default();
    out.split(|b| *b == 0)
        .filter(|line| line.len() > 3)
        .map(|line| line[3..].to_vec())
        .collect()
}

pub(crate) fn issue_prefix(issue: &Issue) -> Option<(PathBuf, String)> {
    issue_top_and_prefix(&issue.root)
}

pub(crate) fn issue_top_and_prefix(root: &Path) -> Option<(PathBuf, String)> {
    let top =
        git_run(root, &["rev-parse", "--show-toplevel"]).filter(|out| out.status.success())?;
    let top =
        crate::paths::canonical(os_from_bytes(issue::strip_git_terminator(&top.stdout))).ok()?;
    let rel = root.strip_prefix(&top).unwrap_or(root);
    if rel.as_os_str().is_empty() {
        return Some((top, String::new()));
    }
    let mut text = String::from_utf8_lossy(&path_bytes(rel)).into_owned();
    text.push('/');
    Some((top, text))
}

pub(crate) fn new_case(issue: &Issue) -> bool {
    if issue.status != "closed" {
        return false;
    }
    if !matches!(archive_state(issue), "full" | "none") {
        return false;
    }
    let summary = format!("{}/summary.md", issue.docs);
    let dirty = git_run(
        &issue.root,
        &[
            OsStr::new("--no-optional-locks"),
            OsStr::new("status"),
            OsStr::new("--porcelain"),
            OsStr::new("--untracked-files=all"),
            OsStr::new("--"),
            OsStr::new(&summary),
        ],
    )
    .map(|out| out.stdout)
    .unwrap_or_default();
    dirty.is_empty() && !issue_files(issue).is_empty()
}

fn uncommitted_line(issue: &Issue) -> Vec<u8> {
    let Some((_, prefix)) = issue_prefix(issue) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for file in issue_files(issue) {
        out.push(b' ');
        if let Some(rest) = file.strip_prefix(prefix.as_bytes()) {
            out.extend_from_slice(rest);
        } else {
            out.extend_from_slice(&file);
        }
    }
    out
}

struct Status<'a> {
    issue: &'a Issue,
    state: Option<SessionState>,
    loop_name: Vec<u8>,
    handoff: String,
}

pub(crate) fn next_step(issue: &Issue, loop_name: &[u8]) -> Vec<u8> {
    Status {
        issue,
        loop_name: loop_name.to_vec(),
        state: None,
        handoff: String::new(),
    }
    .next_step()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NextStep {
    Dev,
    Lead,
    Close,
    Finish,
    Closed,
    Design,
    Arch,
    ContractAudit,
    Other,
}

pub(crate) fn close_finish_pending(issue: &Issue, loop_name: &[u8]) -> bool {
    next_step_kind(issue, loop_name) == NextStep::Finish
}

pub(crate) fn next_step_kind(issue: &Issue, loop_name: &[u8]) -> NextStep {
    let step = next_step(issue, loop_name);
    if issue.status == "closed" {
        let mut prefix = issue::loop_command(issue, loop_name);
        prefix.extend_from_slice(b" close ");
        prefix.extend_from_slice(issue.id.as_bytes());
        prefix.extend_from_slice(b" --finish");
        return if step.starts_with(&prefix) {
            NextStep::Finish
        } else {
            NextStep::Closed
        };
    }
    let mut prefix = issue::loop_command(issue, loop_name);
    prefix.push(b' ');
    let Some(rest) = step.strip_prefix(prefix.as_slice()) else {
        return NextStep::Other;
    };
    let role = rest
        .split(|b| *b == b' ' || *b == b',')
        .next()
        .unwrap_or_default();
    match role {
        b"dev" => NextStep::Dev,
        b"design" => NextStep::Design,
        b"arch" => NextStep::Arch,
        b"audit" if issue.status == "review" => NextStep::Lead,
        b"audit" => NextStep::ContractAudit,
        b"close" if issue.status == "review" => NextStep::Close,
        _ => NextStep::Other,
    }
}

pub(crate) fn contract_verdict(issue: &Issue) -> String {
    let file = issue.path("contract-audit.md");
    if file.is_file() {
        verdict(&file)
    } else {
        "none".to_string()
    }
}

pub(crate) fn gate_report_rel(issue: &Issue, round: i64) -> String {
    format!("{}/review/{}/audit-gate.md", issue.docs, round_name(round))
}

pub(crate) fn gate_verdict_of(issue: &Issue, round: i64) -> Option<String> {
    let path = issue.root.join(gate_report_rel(issue, round));
    path.is_file().then(|| verdict(&path))
}

pub(crate) fn gate_accepted(issue: &Issue, round: i64) -> Option<String> {
    let rel = gate_report_rel(issue, round);
    let path = issue.root.join(&rel);
    let refused =
        path.is_file() && matches!(verdict(&path).as_str(), "accepted" | "accepted with notes");
    refused.then_some(rel)
}

pub(crate) fn gate_accepted_refusal(
    issue: &Issue,
    rel: &str,
    loop_name: &[u8],
) -> (Vec<u8>, Vec<u8>) {
    let verdict_text = verdict(&issue.root.join(rel));
    let message = format!(
        "the gate report {rel} has the verdict \"{verdict_text}\"; the gate auditor cannot accept."
    )
    .into_bytes();
    let mut next = loop_command(issue, loop_name);
    next.extend_from_slice(
        format!(
            " audit {} --gate (the gate auditor repairs {rel})",
            issue.id
        )
        .as_bytes(),
    );
    (message, next)
}

pub(crate) fn code_place(issue: &Issue, handoff: &str, out: &mut Vec<u8>) {
    let path = issue.root.join(handoff);
    if !path.is_file() {
        return;
    }
    if let Some(worktree) = recorded(&path, "Worktree") {
        let branch = recorded(&path, "Branch").unwrap_or_default();
        out.extend_from_slice(b"Worktree: ");
        out.extend_from_slice(&worktree);
        out.extend_from_slice(b" (branch ");
        out.extend_from_slice(&branch);
        out.extend_from_slice(b")\n");
    } else {
        out.extend_from_slice(b"Worktree: not recorded in the handoff; the code is read in Root\n");
    }
}

pub(crate) fn code_state(issue: &Issue, handoff: &str) -> Vec<u8> {
    let path = issue.root.join(handoff);
    if !path.is_file() {
        return format!(
            "WARNING: {handoff} is missing; the developer did not hand over this round."
        )
        .into_bytes();
    }
    let Some(recorded_fp) = issue::recorded_fingerprint(&path) else {
        return b"WARNING: the handoff has no fingerprint; the audited code state is unknown."
            .to_vec();
    };
    let code_dir =
        recorded(&path, "Worktree").unwrap_or_else(|| path_bytes(&issue.root).into_owned());
    let code_path = issue.root.join(os_from_bytes(&code_dir));
    if !code_path.is_dir() {
        let mut out = b"WARNING: the recorded worktree ".to_vec();
        out.extend_from_slice(&code_dir);
        out.extend_from_slice(b" does not exist.");
        return out;
    }
    let current = match fingerprint::at(&code_path) {
        fingerprint::FingerprintAt::Found(current) => current,
        fingerprint::FingerprintAt::GitFailed => {
            let _ = io::stderr().write_all(b"blt-loop: not inside a git repository\n");
            Vec::new()
        }
        fingerprint::FingerprintAt::Unavailable => Vec::new(),
    };
    if recorded_fp == current {
        let mut out = b"matches the handoff (".to_vec();
        out.extend_from_slice(&recorded_fp);
        out.push(b')');
        out
    } else {
        let mut out = b"WARNING: CHANGED since the handoff.\n  handoff: ".to_vec();
        out.extend_from_slice(&recorded_fp);
        out.extend_from_slice(b"\n  now:     ");
        out.extend_from_slice(&current);
        out
    }
}

impl<'a> Status<'a> {
    fn state(&mut self) -> &SessionState {
        self.state
            .get_or_insert_with(|| SessionState::new(self.issue))
    }

    fn loop_command(&self) -> Vec<u8> {
        loop_command(self.issue, &self.loop_name)
    }

    fn step(&self, text: &str) -> Vec<u8> {
        let mut out = self.loop_name.clone();
        out.push(b' ');
        out.extend_from_slice(text.as_bytes());
        out.push(b' ');
        out.extend_from_slice(self.issue.id.as_bytes());
        out
    }

    fn contract_verdict(&self) -> String {
        contract_verdict(self.issue)
    }

    fn contract_audit_decision(&mut self) -> String {
        let issue = self.issue;
        self.state().contract_audit_decision(issue)
    }

    fn contract_changes_next(&mut self) -> Vec<u8> {
        let id = self.issue.id.clone();
        match contract_authors(self.issue) {
            "designer" => {
                let mut out = self.step("design");
                out.extend_from_slice(b" (the designer wrote the contract)");
                out
            }
            "architect" => {
                let mut out = self.step("arch");
                out.extend_from_slice(b" (the architect wrote the contract)");
                out
            }
            "designer architect" => {
                let owners = finding_owners(self.issue);
                let mut out = Vec::new();
                match owners {
                    "designer" | "architect" => {
                        out.extend_from_slice(&self.step(role_command(owners)));
                        out.extend_from_slice(b" (the owner of the findings)");
                    }
                    "designer architect" => {
                        out.extend_from_slice(&self.step("design"));
                        out.extend_from_slice(b", then ");
                        out.extend_from_slice(&self.step("arch"));
                        out.extend_from_slice(b" (the owners of the findings)");
                    }
                    _ => {
                        out.extend_from_slice(&self.step("design"));
                        out.extend_from_slice(b", then ");
                        out.extend_from_slice(&self.step("arch"));
                        out.extend_from_slice(b" (no finding names an owner)");
                    }
                }
                let _ = id;
                out
            }
            _ => format!("change the contract by hand and run blt unclaim {id}").into_bytes(),
        }
    }

    fn open_optional_next(&mut self, roles: &[&str]) -> Vec<u8> {
        let mut kept = Vec::new();
        let issue = self.issue;
        let sup = self.state().active_supervisor_run();
        for role in roles {
            if sup && !self.state().session_open_role_allowed(issue, role) {
                continue;
            }
            kept.push(*role);
        }
        if kept.is_empty() {
            return self.step("dev");
        }
        let mut out = self.step("dev");
        out.extend_from_slice(b", optionally after ");
        for (index, role) in kept.iter().enumerate() {
            if index == 0 {
            } else if index == kept.len() - 1 {
                out.extend_from_slice(b" and ");
            } else {
                out.extend_from_slice(b", ");
            }
            out.extend_from_slice(&self.step(role_command(role)));
        }
        out
    }

    fn open_next(&mut self) -> Vec<u8> {
        let issue = self.issue;
        let first = pending_first(&issue.notes).to_string();
        let holder = contract_holder(issue).to_string();
        if !issue.deferred.is_empty() && (issue.status == "open" || !holder.is_empty()) {
            return format!("a person clears the defer (blt defer {} --clear)", issue.id)
                .into_bytes();
        }
        if !first.is_empty() {
            let mut out = self.step(role_command(&first));
            out.extend_from_slice(format!(" (the {first} goes first)").as_bytes());
            return out;
        }
        if self.contract_verdict() == "missing Verdict section" {
            let mut out = self.step("audit");
            out.extend_from_slice(
                format!(
                    " (the contract auditor repairs {}/contract-audit.md: no ## Verdict heading)",
                    issue.docs
                )
                .as_bytes(),
            );
            return out;
        }
        if holder == "contract-auditor" {
            if self.contract_verdict() == "changes needed" {
                if self.contract_audit_decision() == "go to dev" {
                    let mut out = self.step("dev");
                    out.extend_from_slice(b" (open contract findings as notes)");
                    return out;
                }
                return self.contract_changes_next();
            }
            let mut out = self.step("audit");
            out.extend_from_slice(b" (the contract auditor continues)");
            return out;
        }
        if !holder.is_empty() {
            let mut out = self.step(role_command(&holder));
            out.extend_from_slice(format!(" (the {holder} continues)").as_bytes());
            return out;
        }
        if issue.status == "claimed" {
            return self.step("dev");
        }
        match last_step(&issue.notes) {
            "designer" => self.open_optional_next(&["architect", "audit"]),
            "architect" => self.open_optional_next(&["audit"]),
            "contract-auditor" => match self.contract_verdict().as_str() {
                "no findings" => self.step("dev"),
                "accepted with notes" => {
                    let mut out = self.step("dev");
                    out.extend_from_slice(b" (contract accepted with notes)");
                    out
                }
                "changes needed" => {
                    if self.contract_audit_decision() == "go to dev" {
                        let mut out = self.step("dev");
                        out.extend_from_slice(b" (open contract findings as notes)");
                        out
                    } else {
                        self.open_optional_next(&["audit"])
                    }
                }
                _ => self.open_optional_next(&["audit"]),
            },
            _ => self.open_optional_next(&["designer", "architect", "audit"]),
        }
    }

    fn archive_next(&mut self) -> Vec<u8> {
        let ac = self.loop_command();
        let id = self.issue.id.as_bytes();
        match archive_state(self.issue) {
            "full" => {
                let mut out = b"optional: ".to_vec();
                out.extend_from_slice(&ac);
                out.extend_from_slice(b" archive ");
                out.extend_from_slice(id);
                out
            }
            "uncommitted" => {
                let mut out = ac.clone();
                match archive_last_note(self.issue).as_str() {
                    "archive-auditor: archive audit: changes needed" => {
                        out.extend_from_slice(b" archive ");
                        out.extend_from_slice(id);
                        out.extend_from_slice(b" (or change summary.md by hand), then ");
                        out.extend_from_slice(&ac);
                        out.extend_from_slice(b" close ");
                        out.extend_from_slice(id);
                    }
                    "archive-auditor: archive audit: no findings" => {
                        out.extend_from_slice(b" close ");
                        out.extend_from_slice(id);
                    }
                    _ => {
                        out.extend_from_slice(b" close ");
                        out.extend_from_slice(id);
                        out.extend_from_slice(b", optionally after ");
                        out.extend_from_slice(&ac);
                        out.extend_from_slice(b" audit ");
                        out.extend_from_slice(id);
                    }
                }
                out
            }
            _ => b"none".to_vec(),
        }
    }

    fn pending_text(&self) -> Vec<u8> {
        format!(
            "none: blt-loop commits the files of {} when this session ends",
            self.issue.id
        )
        .into_bytes()
    }

    fn next_step(&mut self) -> Vec<u8> {
        let issue = self.issue;
        match issue.status.as_str() {
            "review" => {
                let round = round_name(issue.rounds);
                let dir_rel = format!("{}/review/{round}", issue.docs);
                let dir = issue.path(&format!("review/{round}"));
                let decision = dir.join("decision.md");
                let decided = decision.is_file().then(|| verdict(&decision));
                let gate_path = dir.join("audit-gate.md");
                let gate = gate_path.is_file().then(|| verdict(&gate_path));
                let gate_rel = format!("{dir_rel}/audit-gate.md");
                if matches!(gate.as_deref(), Some("accepted" | "accepted with notes")) {
                    let mut out = self.step("audit");
                    out.extend_from_slice(
                        format!(" --gate (the gate auditor repairs {gate_rel}: the gate auditor cannot accept)")
                            .as_bytes(),
                    );
                    return out;
                }
                if decided.as_deref() == Some("missing Verdict section") {
                    let mut out = self.step("audit");
                    if gate.as_deref() == Some("changes needed") {
                        out.extend_from_slice(b" --gate");
                        out.extend_from_slice(
                            format!(
                                " (the gate auditor repairs {dir_rel}/decision.md: no ## Verdict heading)"
                            )
                            .as_bytes(),
                        );
                    } else {
                        out.extend_from_slice(
                            format!(
                                " (the lead repairs {dir_rel}/decision.md: no ## Verdict heading)"
                            )
                            .as_bytes(),
                        );
                    }
                    return out;
                }
                for (name, path) in audit_reports(&dir) {
                    if verdict(&path) != "missing Verdict section" {
                        continue;
                    }
                    let rel = format!("{dir_rel}/audit-{name}.md");
                    let mut out = self.step("audit");
                    if name == "gate" {
                        out.extend_from_slice(b" --gate");
                        out.extend_from_slice(
                            format!(" (the gate auditor repairs {rel}: no ## Verdict heading)")
                                .as_bytes(),
                        );
                    } else if name == "lead" {
                        out.extend_from_slice(
                            format!(" (the lead repairs {rel}: no ## Verdict heading)").as_bytes(),
                        );
                    } else {
                        out.extend_from_slice(format!(" --extra {name}").as_bytes());
                        out.extend_from_slice(
                            format!(" (auditor {name} repairs {rel}: no ## Verdict heading)")
                                .as_bytes(),
                        );
                    }
                    return out;
                }
                match gate.as_deref() {
                    Some("in progress") => {
                        let mut out = self.step("audit");
                        out.extend_from_slice(b" --gate (the gate auditor continues the round)");
                        return out;
                    }
                    Some("unrecognized verdict") => {
                        let mut out = self.step("audit");
                        out.extend_from_slice(
                            format!(" --gate (the gate auditor repairs {gate_rel}: unrecognized verdict)")
                                .as_bytes(),
                        );
                        return out;
                    }
                    _ => {}
                }
                if gate.as_deref() == Some("changes needed")
                    && decided.as_deref() == Some("changes needed")
                {
                    let mut out = self.step("audit");
                    out.extend_from_slice(b" --gate (the gate auditor returns it with blt rework)");
                    return out;
                }
                if let Some(decided) = decided {
                    let (role, text) = match decided.as_str() {
                        "in progress" | "unrecognized verdict" => {
                            ("audit", " (the lead continues the round)")
                        }
                        "accepted" => ("close", " (the closer integrates and closes it)"),
                        _ => ("audit", " (the lead returns it with blt rework)"),
                    };
                    let mut out = self.step(role);
                    out.extend_from_slice(text.as_bytes());
                    return out;
                }
                let reports = extra_reports(&dir);
                if !reports.is_empty() {
                    let mut out = self.step("audit");
                    out.extend_from_slice(format!(" (the lead; reports: {reports})").as_bytes());
                    return out;
                }
                let roles_hint =
                    self.state().active_supervisor_run() && self.state().no_extra_auditor_roles();
                if roles_hint {
                    let mut out = self.step("audit");
                    out.extend_from_slice(b" (the lead)");
                    return out;
                }
                let mut out = self.step("audit");
                out.extend_from_slice(b" (the lead; extra auditors in parallel: ");
                out.extend_from_slice(&self.step("audit"));
                out.extend_from_slice(b" --extra)");
                out
            }
            "claimed" | "open" => self.open_next(),
            "proposed" => format!("a person approves it (blt approve {})", issue.id).into_bytes(),
            "closed" => {
                if new_case(issue) {
                    if self.state().closer_session_running() {
                        self.pending_text()
                    } else {
                        let mut out = self.loop_command();
                        out.extend_from_slice(b" close ");
                        out.extend_from_slice(issue.id.as_bytes());
                        out.extend_from_slice(b" --finish (commits the files of ");
                        out.extend_from_slice(issue.id.as_bytes());
                        out.push(b')');
                        out
                    }
                } else {
                    self.archive_next()
                }
            }
            _ => b"none".to_vec(),
        }
    }

    fn next_line(&mut self) -> Vec<u8> {
        let step = self.next_step();
        if step == b"none" {
            Vec::new()
        } else {
            let mut out = b"Next: ".to_vec();
            out.extend_from_slice(&step);
            out
        }
    }

    fn status_next(&mut self, out: &mut Vec<u8>) {
        let issue = self.issue;
        if let Some(stop) = crate::engine::active_stop(issue, self.state()) {
            out.push(b'\n');
            out.extend_from_slice(&crate::engine::render_stop_block(&issue.id, &stop));
            out.extend_from_slice(&crate::engine::stop_next_line(&stop));
            return;
        }
        let line = self.next_line();
        if !line.is_empty() {
            out.push(b'\n');
            out.extend_from_slice(&line);
            out.push(b'\n');
        }
    }

    fn code_place(&self, out: &mut Vec<u8>) {
        code_place(self.issue, &self.handoff, out)
    }

    fn code_state(&self) -> Vec<u8> {
        code_state(self.issue, &self.handoff)
    }
}

fn detail(out: &mut Vec<u8>, label: &str, rel: &str, path: &Path, name: &str) {
    out.extend_from_slice(format!("\n  {label}: {rel}\n").as_bytes());
    let found = verdict(path);
    if found == "in progress" || found == "missing Verdict section" {
        out.extend_from_slice(format!("    {found}\n").as_bytes());
        return;
    }
    let text = section(path, "Verdict");
    let lines: Vec<&[u8]> = crate::text::lines(&text).collect();
    let first = lines.iter().position(|line| issue::awk_has_field(line));
    if let Some(first) = first {
        let last = lines
            .iter()
            .rposition(|line| issue::awk_has_field(line))
            .unwrap_or(first);
        for line in &lines[first..=last] {
            out.extend_from_slice(b"    ");
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    for item in items(path, name) {
        out.extend_from_slice(b"    - ");
        out.extend_from_slice(&item);
        out.push(b'\n');
    }
}

fn round_detail(out: &mut Vec<u8>, issue: &Issue, wanted: i64) {
    let dir = format!("{}/review/{}", issue.docs, round_name(wanted));
    out.extend_from_slice(format!("Round {wanted:02}: {dir}\n").as_bytes());
    let handoff_rel = format!("{dir}/handoff.md");
    if issue.root.join(&handoff_rel).is_file() {
        out.extend_from_slice(format!("  handoff: {handoff_rel}\n").as_bytes());
    } else {
        out.extend_from_slice(b"  handoff: missing\n");
    }
    let reports = audit_reports(&issue.root.join(&dir));
    if reports.is_empty() {
        out.extend_from_slice(b"\n  reports: none\n");
    } else {
        for (name, path) in reports {
            let rel = format!("{dir}/audit-{name}.md");
            detail(out, &format!("report {name}"), &rel, &path, "Findings");
        }
    }
    let decision_rel = format!("{dir}/decision.md");
    let decision = issue.root.join(&decision_rel);
    if decision.is_file() {
        detail(out, "decision", &decision_rel, &decision, "Changes");
    } else {
        out.extend_from_slice(b"\n  decision: none\n");
    }
}

fn list_waiting(here: &Path) -> io::Result<u8> {
    let root = match issue::locate(here) {
        Ok((root, _)) => root,
        Err(code) => return Ok(code),
    };
    let waiting = session_state::waiting_questions(&root);
    let mut out = io::stdout().lock();
    if waiting.is_empty() {
        writeln!(out, "No loop waits for the person.")?;
    } else {
        for item in waiting {
            writeln!(
                out,
                "{}: question for the person in {}",
                item.id, item.question
            )?;
        }
    }
    out.flush()?;
    Ok(0)
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(path) => path,
        Err(code) => return Ok(code),
    };
    if args.is_empty() {
        return list_waiting(&here);
    }
    if !(args.len() == 1 || args.len() == 2) {
        return refuse(b"usage: blt-loop status [ID [ROUND]]");
    }
    if args.len() == 2 {
        let round = args[1].as_encoded_bytes();
        if round.is_empty() || !round.iter().all(|b| b.is_ascii_digit()) {
            return refuse(b"usage: blt-loop status [ID [ROUND]]");
        }
    }
    if !issue::valid_id(args[0].as_os_str()) {
        return crate::refuse(
            b"usage: blt-loop status [ID [ROUND]]",
            Some(b"blt-loop status ID"),
        );
    }
    let issue = match issue::load(args[0].as_os_str(), &here) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    let loop_name = loop_name(self_path);
    if args.len() == 2 {
        let raw = args[1].as_encoded_bytes();
        let wanted = raw
            .iter()
            .skip_while(|b| **b == b'0')
            .copied()
            .collect::<Vec<u8>>();
        let numeric = String::from_utf8_lossy(&wanted)
            .parse::<i64>()
            .unwrap_or(i64::MAX);
        if wanted.is_empty() || wanted.len() > 4 || numeric > issue.rounds {
            let mut msg = issue.id.as_bytes().to_vec();
            msg.extend_from_slice(b" has no round ");
            msg.extend_from_slice(raw);
            msg.extend_from_slice(format!(" (review rounds: {}).", issue.rounds).as_bytes());
            return refuse(&msg);
        }
        if issue.status == "review"
            && let Some(rel) = gate_accepted(&issue, numeric)
        {
            let (message, next) = gate_accepted_refusal(&issue, &rel, &loop_name);
            return crate::refuse(&message, Some(&next));
        }
        let mut out = Vec::new();
        round_detail(&mut out, &issue, numeric);
        return io::stdout().write_all(&out).map(|_| 0);
    }
    if issue.status == "review"
        && let Some(rel) = gate_accepted(&issue, issue.rounds)
    {
        let (message, next) = gate_accepted_refusal(&issue, &rel, &loop_name);
        return crate::refuse(&message, Some(&next));
    }
    let mut out = Vec::new();
    out.extend_from_slice(format!("Issue: {} ({}", issue.id, issue.status).as_bytes());
    if !issue.assignee.is_empty() {
        out.extend_from_slice(format!(", {}", issue.assignee).as_bytes());
    }
    out.extend_from_slice(b")\n");
    if let Some(prepared) = preparation_note(&issue.notes) {
        let signer = preparation_signer(&issue.notes).unwrap_or("supervisor");
        out.extend_from_slice(format!("Preparation: {signer} {prepared}\n").as_bytes());
        out.extend_from_slice(
            format!("Contract audit decision: {}\n", prepared_audit(&prepared)).as_bytes(),
        );
    }
    let mut handoff = format!(
        "{}/review/{}/handoff.md",
        issue.docs,
        round_name(issue.rounds)
    );
    if issue.status == "claimed"
        && issue
            .root
            .join(format!(
                "{}/review/{}/handoff.md",
                issue.docs,
                round_name(issue.rounds + 1)
            ))
            .is_file()
    {
        handoff = format!(
            "{}/review/{}/handoff.md",
            issue.docs,
            round_name(issue.rounds + 1)
        );
    }
    let mut status = Status {
        issue: &issue,
        state: None,
        loop_name,
        handoff,
    };
    status.code_place(&mut out);
    if issue.status == "closed" {
        match archive_state(&issue) {
            "committed" => {
                out.extend_from_slice(b"Archived: yes\n");
                out.extend_from_slice(
                    format!("Read:  {}/summary.md (archive summary)\n", issue.docs).as_bytes(),
                );
                out.extend_from_slice(b"\nNext: none\n");
                return io::stdout().write_all(&out).map(|_| 0);
            }
            "uncommitted" => {
                out.extend_from_slice(b"Archived: summary written, not committed\n");
                out.extend_from_slice(
                    format!("Read:  {}/summary.md (archive summary)\n", issue.docs).as_bytes(),
                );
                let step = status.next_step();
                out.extend_from_slice(b"\nNext: ");
                out.extend_from_slice(&step);
                out.push(b'\n');
                return io::stdout().write_all(&out).map(|_| 0);
            }
            _ => {}
        }
        if new_case(&issue) {
            out.extend_from_slice(b"Uncommitted:");
            out.extend_from_slice(&uncommitted_line(&issue));
            out.push(b'\n');
        }
    }
    if issue.status == "review" {
        out.extend_from_slice(b"Code:  ");
        out.extend_from_slice(&status.code_state());
        out.push(b'\n');
    }
    if issue.rounds == 0 {
        let contract = issue.path("contract-audit.md");
        if contract.is_file() {
            out.extend_from_slice(
                format!(
                    "\nContract audit: {}/contract-audit.md{}\n",
                    issue.docs,
                    made_by(&issue, "contract-audit", "")
                )
                .as_bytes(),
            );
            out.extend_from_slice(
                format!("  verdict: {}\n", summary(&contract, "Findings", "finding")).as_bytes(),
            );
            let count = status.state().contract_audit_count(&issue);
            if count > 0 {
                let limit = status.state().contract_audit_limit(&issue);
                out.extend_from_slice(format!("  audits: {count} of {limit}\n").as_bytes());
            }
        }
        out.extend_from_slice(b"No review rounds yet.\n");
        status.status_next(&mut out);
        return io::stdout().write_all(&out).map(|_| 0);
    }
    for n in 1..=issue.rounds {
        let dir = format!("{}/review/{}", issue.docs, round_name(n));
        out.extend_from_slice(format!("\nRound {n:02}: {dir}\n").as_bytes());
        let label = format!("{n:02}");
        if issue.root.join(format!("{dir}/handoff.md")).is_file() {
            out.extend_from_slice(
                format!("  handoff: present{}\n", made_by(&issue, "dev", &label)).as_bytes(),
            );
        } else {
            out.extend_from_slice(b"  handoff: missing\n");
        }
        let reports = audit_reports(&issue.root.join(&dir));
        if reports.is_empty() {
            out.extend_from_slice(b"  reports: none\n");
        } else {
            for (name, path) in reports {
                let maker = match name.as_str() {
                    "lead" => "lead".to_string(),
                    "gate" => "gate".to_string(),
                    _ => format!("audit-{name}"),
                };
                out.extend_from_slice(
                    format!(
                        "  report {}: {}{}\n",
                        name,
                        summary(&path, "Findings", "finding"),
                        made_by(&issue, &maker, &label)
                    )
                    .as_bytes(),
                );
            }
        }
        let decision = issue.root.join(format!("{dir}/decision.md"));
        if decision.is_file() {
            let decision_maker = if gate_verdict_of(&issue, n).as_deref() == Some("changes needed")
                && !issue.root.join(format!("{dir}/audit-lead.md")).is_file()
            {
                "gate"
            } else {
                "lead"
            };
            out.extend_from_slice(
                format!(
                    "  decision: {}{}\n",
                    summary(&decision, "Changes", "change"),
                    made_by(&issue, decision_maker, &label)
                )
                .as_bytes(),
            );
        } else {
            out.extend_from_slice(b"  decision: none\n");
        }
    }
    status.status_next(&mut out);
    io::stdout().write_all(&out).map(|_| 0)
}

#[cfg(test)]
mod tests {
    use super::{
        preparation_choice, preparation_choices, preparation_is_full, preparation_note,
        prepared_audit, prepared_auditors, recorded,
    };
    use crate::issue::TestDir;
    use crate::review_role::prepared_for;
    use std::fs;

    #[test]
    fn preparation_choices_read_only_the_text_before_the_reason() {
        let note =
            "preparation: designer needed, contract audit needed: architect not needed later";
        assert_eq!(
            preparation_choices(note),
            "designer needed, contract audit needed"
        );
        assert_eq!(prepared_for("designer", note), "needed, not reviewed");
        assert_eq!(prepared_for("architect", note), "not reviewed, not asked");
        assert_eq!(prepared_audit(note), "needed");
        assert!(!preparation_is_full(note));
        assert_eq!(preparation_choice(note, "designer"), "needed");
        assert_eq!(preparation_choice(note, "architect"), "none");
        assert_eq!(prepared_auditors(note), None);
        let full = "preparation: designer done by hand, architect not asked, contract audit not needed, auditors extra: reason: with colon";
        assert!(preparation_is_full(full));
        assert_eq!(prepared_for("designer", full), "done by hand");
        assert_eq!(prepared_for("architect", full), "not reviewed, not asked");
        assert_eq!(prepared_audit(full), "not needed");
        assert_eq!(preparation_choice(full, "architect"), "not asked");
        assert_eq!(prepared_auditors(full), Some("extra"));
        let stamped = "2026-01-01 00:00:00: preparation: designer needed, architect not needed, contract audit needed, auditors lead: reason";
        assert!(preparation_is_full(stamped));
        assert_eq!(prepared_auditors(stamped), Some("lead"));
        let notes = format!(
            "- 2026-01-01 00:00:00 UTC supervisor: {note}\n- 2026-01-02 00:00:00 UTC navigator: {full}\n"
        );
        assert_eq!(
            preparation_note(&notes).as_deref(),
            Some(
                "2026-01-02 00:00:00: preparation: designer done by hand, architect not asked, contract audit not needed, auditors extra: reason: with colon"
            )
        );
    }

    #[test]
    fn recorded_treats_an_empty_value_like_a_missing_key() {
        let sand = TestDir::new("recorded");
        let handoff = sand.0.join("handoff.md");
        fs::write(&handoff, "Worktree: \nBranch: main\n").unwrap();
        assert_eq!(recorded(&handoff, "Worktree"), None);
        fs::write(&handoff, "Worktree: elsewhere\nWorktree: \n").unwrap();
        assert_eq!(recorded(&handoff, "Worktree"), None);
        fs::write(&handoff, "Worktree: \nWorktree: elsewhere\n").unwrap();
        assert_eq!(recorded(&handoff, "Worktree"), Some(b"elsewhere".to_vec()));
    }
}

use crate::issue::{self, Issue};
use crate::{os_from_bytes, path_bytes, quote, refuse, status, text};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Design,
    Arch,
    Audit,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Design => "designer",
            Self::Arch => "architect",
            Self::Audit => "contract-auditor",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Audit => "contract auditor",
            _ => self.name(),
        }
    }

    fn file(self) -> &'static str {
        match self {
            Self::Design => "design.md",
            Self::Arch => "architecture.md",
            Self::Audit => "contract-audit.md",
        }
    }

    fn template(self) -> &'static str {
        match self {
            Self::Design => include_str!("../../loop/templates/design.md"),
            Self::Arch => include_str!("../../loop/templates/architecture.md"),
            Self::Audit => include_str!("../../loop/templates/contract-audit.md"),
        }
    }

    fn instructions(self) -> &'static str {
        match self {
            Self::Design => include_str!("../../loop/roles/designer.md"),
            Self::Arch => include_str!("../../loop/roles/architect.md"),
            Self::Audit => include_str!("../../loop/roles/contract-audit.md"),
        }
    }
}

fn routes_to_contract_audit(issue: &Issue) -> bool {
    matches!(issue.status.as_str(), "proposed" | "open")
        || (issue.status == "claimed"
            && matches!(
                issue.assignee.as_str(),
                "designer" | "architect" | "contract-auditor"
            ))
}

fn reload(issue: &Issue, id: &OsStr) -> Result<Issue, u8> {
    issue::load_at(id, issue.root.clone(), issue.blt_dir.clone())
}

pub(crate) fn run(role: Role, args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let dispatched = role == Role::Audit
        && env::var_os("BLT_LOOP_SCRIPT").is_some()
        && env::var_os("BLT_LOOP_CONTRACT_DISPATCH").as_deref() == Some(OsStr::new("1"));
    let here = if dispatched {
        match env::var_os("BLT_LOOP_CONTRACT_ROOT") {
            Some(root) => PathBuf::from(root),
            None => return Ok(2),
        }
    } else {
        match issue::working_dir_and_tools() {
            Ok(here) => here,
            Err(code) => return Ok(code),
        }
    };
    if role == Role::Audit {
        if args.is_empty() {
            return refuse(
                b"usage: blt-loop audit ID... or blt-loop audit ID [--extra [N]]",
                None,
            );
        }
        if args.len() != 1 || args[0].as_encoded_bytes().starts_with(b"-") {
            return crate::unknown(OsStr::new("audit"));
        }
    } else if args.len() != 1 {
        return refuse(
            format!("usage: blt-loop {} ID", issue::role_command(role.name())).as_bytes(),
            None,
        );
    }
    let id = args[0].as_os_str();
    let loop_name = if dispatched {
        env::var_os("BLT_LOOP_CONTRACT_NAME")
            .map(|name| name.into_encoded_bytes())
            .unwrap_or_else(|| issue::loop_name(self_path))
    } else {
        issue::loop_name(self_path)
    };
    let loaded = if dispatched {
        let registry = env::var_os("BLT_DIR")
            .filter(|value| !value.is_empty())
            .map(OsString::into_encoded_bytes);
        issue::load_at(id, here, registry)
    } else {
        let first = match issue::load(id, &here) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if role == Role::Audit {
            if !routes_to_contract_audit(&first) {
                return crate::unknown(OsStr::new("audit"));
            }
            reload(&first, id)
        } else {
            Ok(first)
        }
    };
    let issue = match loaded {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    if let Some((message, next)) = gate(&issue, role, &loop_name) {
        return refuse(&message, next.as_deref());
    }
    let Some((issue, claim)) = take_claim(issue, role)? else {
        return Ok(2);
    };
    show_role(&issue, role, &claim, &loop_name, self_path)
}

fn gate(issue: &Issue, role: Role, loop_name: &[u8]) -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    let id = &issue.id;
    let label = role.label();
    if matches!(issue.status.as_str(), "open" | "claimed") && !issue.deferred.is_empty() {
        return Some((
            format!(
                "{id} is deferred until {}: the {label} works on issues that are not deferred.",
                issue.deferred
            )
            .into_bytes(),
            Some(format!("a person clears the defer (blt defer {id} --clear)").into_bytes()),
        ));
    }
    let (message, next) = match issue.status.as_str() {
        "proposed" => (
            format!("{id} is proposed: the {label} works on open issues.").into_bytes(),
            Some(format!("a person approves it (blt approve {id})").into_bytes()),
        ),
        "open" => return None,
        "claimed"
            if matches!(
                issue.assignee.as_str(),
                "dev" | "designer" | "architect" | "contract-auditor"
            ) =>
        {
            return None;
        }
        "claimed" => {
            let holder = if issue.assignee.is_empty() {
                "(no name)"
            } else {
                issue.assignee.as_str()
            };
            let mut message =
                format!("{id} is claimed by {holder}, not by a role of ").into_bytes();
            message.extend_from_slice(loop_name);
            message.push(b'.');
            (
                message,
                Some(
                    format!(
                        "the holder of the claim ends the work, or a person runs blt unclaim {id}"
                    )
                    .into_bytes(),
                ),
            )
        }
        "review" => (
            format!("{id} is in review: the {label} works on open issues, before review.")
                .into_bytes(),
            Some(status::next_step(issue, loop_name)),
        ),
        "closed" => (
            format!("{id} is closed: the {label} works on open issues.").into_bytes(),
            Some(status::next_step(issue, loop_name)),
        ),
        state => (
            format!("{id} is {state}: the {label} works on open issues.").into_bytes(),
            None,
        ),
    };
    Some((message, next))
}

fn blt(issue: &Issue, args: &[&str], capture: bool) -> Option<Output> {
    let mut cmd = issue::command("blt", &issue.root).ok()?;
    cmd.args(args)
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit());
    if let Some(dir) = &issue.blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    if !capture {
        cmd.stdout(Stdio::null());
    }
    cmd.output().ok().filter(|out| out.status.success())
}

fn take_claim(issue: Issue, role: Role) -> io::Result<Option<(Issue, Vec<u8>)>> {
    let who = role.name();
    let takeover = issue.status != "open";
    if takeover && issue.assignee == who {
        return Ok(Some((
            issue,
            format!("kept: claimed by {who}").into_bytes(),
        )));
    }
    let id = issue.id.as_str();
    let previous = issue.assignee.as_str();
    if takeover && blt(&issue, &["unclaim", id], false).is_none() {
        return Ok(None);
    }
    let Some(taken) = blt(&issue, &["claim", id, "--by", who, "--force"], true) else {
        if takeover {
            refuse(
                format!(
                    "blt could not claim {id} for the {who}; the claim of {previous} is released."
                )
                .as_bytes(),
                Some(format!("a person checks {id} with blt show {id}").as_bytes()),
            )?;
        }
        return Ok(None);
    };
    let mut claim = taken.stdout;
    claim.truncate(claim.iter().rposition(|b| *b != b'\n').map_or(0, |i| i + 1));
    if takeover {
        claim.extend_from_slice(format!(" (taken over from {previous})").as_bytes());
    }
    Ok(reload(&issue, OsStr::new(id))
        .ok()
        .map(|issue| (issue, claim)))
}

const COMMON: &str = include_str!("../../loop/roles/common.md");
const PREVIOUS: &str = "contract-audit-prev.md";
const DOCS: &[(&str, &str)] = &[
    ("summary.md", "archive summary"),
    ("design.md", "design"),
    ("architecture.md", "architecture"),
    ("contract-audit.md", "contract audit"),
];

fn write_template(path: &Path, role: Role, id: &str) -> io::Result<()> {
    text::write_rendered(
        &mut fs::File::create(path)?,
        role.template(),
        &[(b"ID", id.as_bytes())],
    )
}

fn create_document(path: &Path, role: Role, id: &str) -> bool {
    if path.exists() {
        return true;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = write_template(path, role, id);
    false
}

fn audit_document(issue: &Issue, path: &Path) -> io::Result<bool> {
    let prev = issue.path(PREVIOUS);
    if path.is_file() {
        match issue::verdict(path).as_str() {
            "changes needed" => copy_report(path, &prev)?,
            "no findings" | "accepted with notes" => {
                let _ = fs::remove_file(prev);
            }
            _ => {}
        }
        let _ = write_template(path, Role::Audit, &issue.id);
        Ok(true)
    } else {
        let _ = fs::remove_file(prev);
        Ok(create_document(path, Role::Audit, &issue.id))
    }
}

fn copy_report(path: &Path, previous: &Path) -> io::Result<()> {
    let target = if previous.is_dir() {
        previous.join("contract-audit.md")
    } else {
        previous.to_owned()
    };
    copy_report_file(path, &target)
}

#[cfg(unix)]
fn copy_report_file(path: &Path, target: &Path) -> io::Result<()> {
    if cfg!(target_os = "linux")
        && !target.exists()
        && fs::symlink_metadata(target).is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return Err(io::Error::other("dangling report link"));
    }
    let mut source = fs::File::open(path)?;
    if let Ok(meta) = fs::metadata(target) {
        let same = fs::canonicalize(path)
            .ok()
            .zip(fs::canonicalize(target).ok())
            .is_some_and(|(a, b)| a == b);
        let same = same || {
            use std::os::unix::fs::MetadataExt;
            let src = source.metadata()?;
            (src.dev(), src.ino()) == (meta.dev(), meta.ino())
        };
        if same {
            return Err(io::Error::other("same report file"));
        }
    }
    let mut opts = fs::OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        opts.mode(source.metadata()?.permissions().mode() & 0o777);
    }
    io::copy(&mut source, &mut opts.open(target)?)?;
    Ok(())
}

#[cfg(windows)]
fn copy_report_file(path: &Path, target: &Path) -> io::Result<()> {
    fs::copy(path, target).map(|_| ())
}

fn line(out: &mut impl Write, parts: &[&[u8]]) -> io::Result<()> {
    for part in parts {
        out.write_all(part)?;
    }
    out.write_all(b"\n")
}

fn show_role(
    issue: &Issue,
    role: Role,
    claim: &[u8],
    loop_name: &[u8],
    self_path: &Path,
) -> io::Result<u8> {
    let file = role.file();
    let document = format!("{}/{file}", issue.docs);
    let path = issue.path(file);
    let id = &issue.id;
    let existing = if role == Role::Audit {
        match audit_document(issue, &path) {
            Ok(existing) => existing,
            Err(_) => return Ok(2),
        }
    } else {
        create_document(&path, role, id)
    };
    let root = path_bytes(&issue.root);
    let mut blt = b"cd ".to_vec();
    blt.extend_from_slice(&quote(&root, false));
    blt.extend_from_slice(b" && ");
    if let Some(dir) = &issue.blt_dir {
        blt.extend_from_slice(b"BLT_DIR=");
        blt.extend_from_slice(&quote(dir, false));
        blt.push(b' ');
    }
    blt.extend_from_slice(b"blt");
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Role:  {}\nIssue: {id} ({})",
        role.label(),
        issue.status
    )?;
    line(
        &mut out,
        &[b"Root:  ", &root, b" (paths below are relative to it)"],
    )?;
    line(&mut out, &[b"Claim: ", claim])?;
    if role == Role::Audit {
        let authors = match status::contract_authors(issue) {
            "" => "the person",
            "designer architect" => "designer, architect",
            one => one,
        };
        writeln!(out, "Contract by: {authors}")?;
    } else if let Some(note) = issue::role_note(role.name(), &issue.notes) {
        let label = if role == Role::Design {
            "Designer"
        } else {
            "Architect"
        };
        writeln!(out, "{label}: earlier note ({id} {note})")?;
    }
    line(
        &mut out,
        &[
            b"Read:  ",
            &blt,
            b" show ",
            id.as_bytes(),
            b" (the contract)",
        ],
    )?;
    for &(other, kind) in DOCS {
        if other != file && issue.path(other).is_file() {
            writeln!(out, "       {}/{other} ({kind})", issue.docs)?;
        }
    }
    let state = if existing { "existing" } else { "created" };
    if role == Role::Audit {
        if issue.path(PREVIOUS).is_file() {
            writeln!(
                out,
                "       {}/{PREVIOUS} (previous contract audit)",
                issue.docs
            )?;
        }
        out.write_all(
            b"       AGENTS.md and the repository guidelines\n       the code and issues named by the contract\n",
        )?;
        if existing {
            writeln!(
                out,
                "Write: {document} (existing, verdict: {})",
                issue::verdict(&path)
            )?;
        } else {
            writeln!(out, "Write: {document} ({state})")?;
        }
    } else {
        writeln!(out, "Write: {document} ({state})")?;
        line(
            &mut out,
            &[
                b"       the description of ",
                id.as_bytes(),
                b" (",
                &blt,
                b" update ",
                id.as_bytes(),
                b" --body - --if-hash H)",
            ],
        )?;
        line(
            &mut out,
            &[
                b"       proposals outside the scope of ",
                id.as_bytes(),
                b" (",
                &blt,
                b" add TITLE --body TEXT --proposed) and blockers (",
                &blt,
                b" dep add)",
            ],
        )?;
    }
    let render_loop = text::render_loop_name(self_path, loop_name, issue.blt_dir.as_deref());
    text::role_instructions(
        &mut out,
        &[COMMON, role.instructions()],
        &[
            (b"ID", id.as_bytes()),
            (b"DOCUMENT", document.as_bytes()),
            (b"BLT", &blt),
            (b"LOOP", &render_loop),
        ],
    )?;
    Ok(0)
}

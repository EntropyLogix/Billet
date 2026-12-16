use crate::issue::{self, Issue};
use crate::report::epoch;
use crate::session_state::SessionState;
use crate::status;
use std::fs;
use std::path::Path;

pub(crate) struct Proposal {
    pub id: String,
    pub path: Vec<u8>,
    number: u64,
}

fn git_repo_above(root: &Path) -> bool {
    for dir in root.ancestors() {
        let dot = dir.join(".git");
        let Ok(meta) = fs::symlink_metadata(&dot) else {
            continue;
        };
        if meta.is_dir() {
            return dot.join("HEAD").is_file();
        }
        if meta.is_file() {
            let Ok(text) = fs::read_to_string(&dot) else {
                return false;
            };
            let Some(rest) = text.trim().strip_prefix("gitdir:") else {
                return false;
            };
            let rest = rest.trim();
            let target = if Path::new(rest).is_absolute() {
                std::path::PathBuf::from(rest)
            } else {
                dir.join(rest)
            };
            return target.is_dir();
        }
        return false;
    }
    false
}

fn proposal_info(bytes: &[u8]) -> Option<(u64, Option<String>)> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut number = None;
    let mut status = None;
    let mut created_at = None;
    for line in lines {
        if line == "---" {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "number" => number = value.parse::<u64>().ok(),
            "status" => status = Some(value.trim_matches('"').to_string()),
            "created_at" => created_at = Some(value.trim_matches('"').to_string()),
            _ => {}
        }
    }
    (status.as_deref() == Some("proposed")).then_some((number?, created_at))
}

fn prefix(issue: &Issue) -> String {
    crate::config::read_project(&issue.root, issue.blt_dir.as_deref())
        .prefix()
        .unwrap_or_else(|| "B".to_string())
}

fn loop_started(issue: &Issue) -> String {
    let state = SessionState::new(issue);
    let started = issue::value(&state.run_file, "started").unwrap_or_default();
    if !started.is_empty() {
        return started;
    }
    issue.created_at.clone().unwrap_or_default()
}

pub(crate) fn added(issue: &Issue) -> Vec<Proposal> {
    if !git_repo_above(&issue.root) {
        return Vec::new();
    }
    let started = loop_started(issue);
    let Some(started_epoch) = epoch(&started) else {
        return Vec::new();
    };
    let path_prefix = status::issue_prefix(issue)
        .map(|(_, prefix)| prefix)
        .unwrap_or_default();
    let open = issue.root.join(".blt/open");
    let Ok(entries) = fs::read_dir(&open) else {
        return Vec::new();
    };
    let handle_prefix = prefix(issue);
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_bytes = crate::path_bytes(Path::new(&name));
        if !name_bytes.ends_with(b".md") {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path()) else {
            continue;
        };
        let Some((number, created_at)) = proposal_info(&bytes) else {
            continue;
        };
        let Some(created) = created_at.as_deref().and_then(epoch) else {
            continue;
        };
        if created < started_epoch {
            continue;
        }
        let mut path = path_prefix.as_bytes().to_vec();
        path.extend_from_slice(b".blt/open/");
        path.extend_from_slice(&name_bytes);
        found.push(Proposal {
            id: billet::issue::handle(&handle_prefix, number),
            path,
            number,
        });
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found.sort_by(|a, b| a.number.cmp(&b.number).then(a.path.cmp(&b.path)));
    found
}

pub(crate) fn line(list: &[Proposal]) -> Vec<u8> {
    let mut out = b"Proposals added: ".to_vec();
    if list.is_empty() {
        out.extend_from_slice(b"none");
        return out;
    }
    for (index, proposal) in list.iter().enumerate() {
        if index > 0 {
            out.extend_from_slice(b", ");
        }
        out.extend_from_slice(proposal.id.as_bytes());
    }
    out
}

pub(crate) fn files(list: &[Proposal]) -> Vec<Vec<u8>> {
    list.iter().map(|proposal| proposal.path.clone()).collect()
}

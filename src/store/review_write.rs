use super::{
    Place, atomic_write, diagnostic_path, ensure_consistent, metadata_of, path_text, read_opt,
    sync_dir,
};
use crate::issue::{self, Status};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) const JOURNAL: &str = ".accept.tmp-transaction";

fn journal_path(billet: &Path) -> PathBuf {
    billet.join(JOURNAL)
}

fn shown(path: &Path) -> String {
    path_text(diagnostic_path(path))
}

pub(super) fn pending(billet: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(journal_path(billet)) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("inspect {}: {e}", shown(&journal_path(billet)))),
    }
}

struct Plan {
    key: String,
    old: String,
    new: String,
    round: u64,
    handoff: Option<Vec<u8>>,
    decision: Option<Vec<u8>>,
    old_decision: Option<Vec<u8>>,
}

fn bytes_field(record: &Value, name: &str) -> Result<Option<Vec<u8>>, String> {
    match record.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => serde_json::from_value::<Vec<u8>>(value.clone())
            .map(Some)
            .map_err(|_| format!("acceptance journal: bad {name}")),
    }
}

fn plan(billet: &Path, raw: &[u8]) -> Result<Plan, String> {
    let record: Value =
        serde_json::from_slice(raw).map_err(|_| "acceptance journal: not JSON".to_string())?;
    let old = record
        .get("old")
        .and_then(Value::as_str)
        .ok_or("acceptance journal: missing old")?
        .to_string();
    let new = record
        .get("new")
        .and_then(Value::as_str)
        .ok_or("acceptance journal: missing new")?
        .to_string();
    let round = record
        .get("round")
        .and_then(Value::as_u64)
        .filter(|round| *round > 0)
        .ok_or("acceptance journal: bad round")?;
    let handoff = bytes_field(&record, "handoff")?;
    let decision = bytes_field(&record, "decision")?;
    let old_decision = bytes_field(&record, "old_decision")?;
    if handoff.is_none() && decision.is_none() {
        return Err("acceptance journal: no documents".to_string());
    }
    if old_decision.is_some() && decision.is_none() {
        return Err("acceptance journal: missing decision".to_string());
    }
    let old_issue = issue::decode(&old).map_err(|e| format!("acceptance journal old: {e}"))?;
    let new_issue = issue::decode(&new).map_err(|e| format!("acceptance journal new: {e}"))?;
    if old_issue.id != new_issue.id || !issue::valid_key(&old_issue.id) {
        return Err("acceptance journal: issue key mismatch".to_string());
    }
    let allowed = old_issue.status == Status::Review && new_issue.status == Status::Review
        || old_issue.status == Status::Claimed && new_issue.status == Status::Review;
    if !allowed {
        return Err("acceptance journal: status is not review".to_string());
    }
    metadata_of(&billet.join(Place::Open.dir()), true)?;
    Ok(Plan {
        key: old_issue.id,
        old,
        new,
        round,
        handoff,
        decision,
        old_decision,
    })
}

fn write_doc(round_dir: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    let doc = round_dir.join(name);
    match read_opt(&doc)? {
        None => atomic_write(&doc, bytes),
        Some(existing) if existing == bytes => sync_dir(round_dir),
        Some(_) => Err(format!(
            "acceptance journal: {} exists with different content; a person fixes it, then runs a write command",
            shown(&doc)
        )),
    }
}

fn replace_doc(round_dir: &Path, name: &str, old: &[u8], bytes: &[u8]) -> Result<(), String> {
    let doc = round_dir.join(name);
    match read_opt(&doc)? {
        Some(existing) if existing == bytes => sync_dir(round_dir),
        Some(existing) if existing == old => atomic_write(&doc, bytes),
        Some(_) => Err(format!(
            "acceptance journal: {} has text that is not the original decision; a person fixes it, then runs a write command",
            shown(&doc)
        )),
        None => Err(format!(
            "acceptance journal: {} is missing; a person fixes it, then runs a write command",
            shown(&doc)
        )),
    }
}

fn review_dir(billet: &Path, key: &str) -> Result<PathBuf, String> {
    let docs = billet.join("docs");
    let issue_docs = docs.join(key);
    let review = issue_docs.join("review");
    for path in [&docs, &issue_docs, &review] {
        if metadata_of(path, true)?.is_none() {
            return Err(format!("{} is missing", shown(path)));
        }
    }
    Ok(review)
}

pub(super) fn recover(billet: &Path) -> Result<Option<String>, String> {
    recover_for(billet, None)
}

pub(super) fn recover_for(billet: &Path, only_key: Option<&str>) -> Result<Option<String>, String> {
    let journal = journal_path(billet);
    let Some(raw) = read_opt(&journal)? else {
        return Ok(None);
    };
    let plan = plan(billet, &raw)?;
    if only_key.is_some_and(|key| key != plan.key) {
        return Ok(None);
    }
    sync_dir(billet)?;
    let issue_path = billet
        .join(Place::Open.dir())
        .join(format!("{}.md", plan.key));
    let live = read_opt(&issue_path)?;
    let live_old = live.as_deref() == Some(plan.old.as_bytes());
    let live_new = live.as_deref() == Some(plan.new.as_bytes());
    if !live_old && !live_new {
        return Err(format!(
            "acceptance journal for {} does not match the issue file",
            plan.key
        ));
    }
    let review_dir = review_dir(billet, &plan.key)?;
    let round_dir = review_dir.join(format!("round-{:02}", plan.round));
    if plan.handoff.is_some() {
        if metadata_of(&round_dir, true)?.is_none() {
            fs::create_dir(&round_dir).map_err(|e| format!("create {}: {e}", shown(&round_dir)))?;
        }
        sync_dir(&review_dir)?;
    } else if metadata_of(&round_dir, true)?.is_none() {
        return Err(format!(
            "acceptance journal: {} is missing",
            shown(&round_dir)
        ));
    }
    if let Some(handoff) = &plan.handoff {
        write_doc(&round_dir, "handoff.md", handoff)?;
    }
    if let Some(decision) = &plan.decision {
        if let Some(old_decision) = &plan.old_decision {
            replace_doc(&round_dir, "decision.md", old_decision, decision)?;
        } else {
            write_doc(&round_dir, "decision.md", decision)?;
        }
    }
    if live_old {
        atomic_write(&issue_path, plan.new.as_bytes())?;
    } else if let Some(parent) = issue_path.parent() {
        sync_dir(parent)?;
    }
    fs::remove_file(&journal).map_err(|e| format!("remove acceptance journal: {e}"))?;
    sync_dir(billet)?;
    Ok(Some(plan.key))
}

pub(super) fn write(
    billet: &Path,
    loaded: &super::Loaded,
    saved: &issue::Issue,
    round: u64,
    handoff: Option<&[u8]>,
    decision: Option<&[u8]>,
    old_decision: Option<&[u8]>,
) -> Result<(), String> {
    ensure_consistent(loaded)?;
    review_dir(billet, &loaded.issue.id)?;
    let new = issue::encode(saved)?;
    let record = json!({
        "old": loaded.text,
        "new": new,
        "round": round,
        "handoff": handoff,
        "decision": decision,
        "old_decision": old_decision,
    });
    let bytes =
        serde_json::to_vec(&record).map_err(|e| format!("encode acceptance journal: {e}"))?;
    atomic_write(&journal_path(billet), &bytes)?;
    recover(billet).map(|_| ())
}

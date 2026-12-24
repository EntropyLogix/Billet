use crate::config;
use crate::issue::{self, Issue, note_fields};
use crate::{os_from_bytes, refuse, text};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const USAGE: &[u8] = b"usage: blt-loop stats [--by agent|role|issue] [--json]";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Record {
    issue: String,
    round: i64,
    role: String,
    agent: String,
    model: String,
    started: String,
    ended: String,
    verdict: String,
    findings: BTreeMap<String, i64>,
    changes: BTreeMap<String, i64>,
}

pub(crate) fn registry_dir(root: &Path, blt_dir: Option<&[u8]>) -> PathBuf {
    match blt_dir {
        Some(dir) if !dir.is_empty() => PathBuf::from(os_from_bytes(dir)),
        _ => root.join(".blt"),
    }
}

fn stats_file(registry: &Path) -> PathBuf {
    registry.join("stats.jsonl")
}

pub(crate) fn stats_on(root: &Path) -> bool {
    config::read_loop_file(root, "").stats_on()
}

pub(crate) fn registry_prefix(registry: &Path) -> String {
    let Ok(bytes) = fs::read(registry.join("config.json")) else {
        return "B".to_string();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return "B".to_string();
    };
    value
        .get("prefix")
        .and_then(Value::as_str)
        .filter(|prefix| billet::issue::valid_prefix(prefix))
        .unwrap_or("B")
        .to_string()
}

fn history_iso(stamp: &str) -> Option<String> {
    let bytes = stamp.as_bytes();
    if bytes.len() == 19
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b' '
        && bytes[13] == b':'
        && bytes[16] == b':'
    {
        Some(format!("{}T{}Z", &stamp[..10], &stamp[11..]))
    } else {
        None
    }
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn iso_from_secs(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn mtime_iso(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    let dur = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(iso_from_secs(dur.as_secs() as i64))
}

fn doc_time(path: &Path) -> String {
    mtime_iso(path).unwrap_or_else(billet::clock::now_iso)
}

struct Event {
    kind: &'static str,
    iso: String,
}

fn history_events(history: &str) -> Vec<Event> {
    let mut out = Vec::new();
    for line in history.lines() {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let Some((stamp, body)) = rest.split_once(" UTC ") else {
            continue;
        };
        let Some(iso) = history_iso(stamp) else {
            continue;
        };
        let kind = if body.starts_with("submitted for review") {
            "submitted"
        } else if body.starts_with("rework requested") {
            "rework"
        } else if body.starts_with("reopened:") {
            "reopen"
        } else if body.starts_with("approved") {
            "approved"
        } else if body.starts_with("closed:") {
            "closed"
        } else {
            continue;
        };
        out.push(Event { kind, iso });
    }
    out
}

fn round_times(
    role: &str,
    round: i64,
    primary: &Path,
    history: &str,
    notes: &str,
    created_at: Option<&str>,
) -> (String, String) {
    let fallback = doc_time(primary);
    if round == 0 {
        let who = if role == "contract-audit" {
            "contract-auditor"
        } else {
            role
        };
        let ended = notes
            .lines()
            .rev()
            .find_map(|line| {
                let (stamp, seen, _) = note_fields(line)?;
                (seen == who).then(|| history_iso(stamp)).flatten()
            })
            .unwrap_or_else(|| fallback.clone());
        let started = created_at
            .filter(|start| *start <= ended.as_str())
            .map(String::from)
            .unwrap_or_else(|| ended.clone());
        return (started, ended);
    }
    let events = history_events(history);
    let submitted: Vec<&Event> = events.iter().filter(|e| e.kind == "submitted").collect();
    if role == "dev" {
        let end = submitted
            .get((round - 1) as usize)
            .map(|event| event.iso.clone())
            .unwrap_or_else(|| fallback.clone());
        let start = events
            .iter()
            .rfind(|event| {
                matches!(event.kind, "rework" | "reopen" | "approved") && event.iso <= end
            })
            .map(|event| event.iso.clone())
            .or_else(|| {
                created_at
                    .filter(|start| *start <= end.as_str())
                    .map(String::from)
            })
            .unwrap_or_else(|| end.clone());
        return (start, end);
    }
    let start = submitted
        .get((round - 1) as usize)
        .map(|event| event.iso.clone())
        .or_else(|| created_at.map(String::from))
        .unwrap_or_else(|| fallback.clone());
    let end = events
        .iter()
        .find(|event| matches!(event.kind, "rework" | "closed") && event.iso >= start)
        .map(|event| event.iso.clone())
        .unwrap_or(fallback);
    (start, end)
}

struct SessionAgg {
    agent: String,
    model: String,
    started: Option<String>,
    ended: Option<String>,
}

fn session_map(docs_dir: &Path) -> BTreeMap<(String, String), SessionAgg> {
    let mut map: BTreeMap<(String, String), SessionAgg> = BTreeMap::new();
    let Ok(bytes) = fs::read(docs_dir.join("sessions.jsonl")) else {
        return map;
    };
    for line in text::lines(&bytes) {
        let Ok(value) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        let get = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or("");
        let role = get("role");
        if role.is_empty() || role == "supervisor" {
            continue;
        }
        let round = get("round");
        if round.is_empty() {
            continue;
        }
        let entry = map
            .entry((role.to_string(), round.to_string()))
            .or_insert_with(|| SessionAgg {
                agent: String::new(),
                model: String::new(),
                started: None,
                ended: None,
            });
        let agent = get("agent");
        if !agent.is_empty() {
            entry.agent = agent.to_string();
            entry.model = get("model").to_string();
        }
        let started = get("started");
        if !started.is_empty()
            && entry
                .started
                .as_ref()
                .is_none_or(|old| started < old.as_str())
        {
            entry.started = Some(started.to_string());
        }
        let ended = get("ended");
        if !ended.is_empty() && entry.ended.as_ref().is_none_or(|old| ended > old.as_str()) {
            entry.ended = Some(ended.to_string());
        }
    }
    map
}

fn priority_map(path: &Path, section: &str) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    for (priority, count) in issue::priority_counts(path, section) {
        if count > 0 {
            out.insert(format!("P{priority}"), count);
        }
    }
    out
}

fn priority_value(map: &BTreeMap<String, i64>) -> Value {
    let mut out = Map::new();
    for priority in 0..5 {
        let key = format!("P{priority}");
        out.insert(key.clone(), json!(map.get(&key).copied().unwrap_or(0)));
    }
    for (key, count) in map {
        if !out.contains_key(key) {
            out.insert(key.clone(), json!(count));
        }
    }
    Value::Object(out)
}

fn priority_from_value(value: Option<&Value>) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    if let Some(Value::Object(map)) = value {
        for (key, count) in map {
            let count = match count {
                Value::Number(n) => n.as_i64(),
                Value::String(s) => s.parse::<i64>().ok(),
                _ => None,
            };
            if let Some(count) = count
                && count > 0
            {
                out.insert(key.clone(), count);
            }
        }
    }
    out
}

fn record_value(record: &Record) -> Value {
    let mut out = Map::new();
    out.insert("issue".into(), json!(record.issue));
    out.insert("round".into(), json!(record.round));
    out.insert("role".into(), json!(record.role));
    out.insert("agent".into(), json!(record.agent));
    out.insert("model".into(), json!(record.model));
    out.insert("started".into(), json!(record.started));
    out.insert("ended".into(), json!(record.ended));
    out.insert("verdict".into(), json!(record.verdict));
    out.insert("findings".into(), priority_value(&record.findings));
    out.insert("changes".into(), priority_value(&record.changes));
    Value::Object(out)
}

fn record_from_value(value: &Value) -> Option<Record> {
    if !value.is_object() {
        return None;
    }
    let get = |key: &str| {
        value
            .get(key)
            .map(|field| match field {
                Value::String(text) => text.clone(),
                Value::Null => String::new(),
                other => other.to_string(),
            })
            .unwrap_or_default()
    };
    let issue = get("issue");
    if issue.is_empty() {
        return None;
    }
    let round = match value.get("round") {
        Some(Value::Number(n)) => n.as_i64()?,
        Some(Value::String(s)) => s.parse().ok()?,
        _ => return None,
    };
    Some(Record {
        issue,
        round,
        role: get("role"),
        agent: get("agent"),
        model: get("model"),
        started: get("started"),
        ended: get("ended"),
        verdict: get("verdict"),
        findings: priority_from_value(value.get("findings")),
        changes: priority_from_value(value.get("changes")),
    })
}

enum Entry {
    Record {
        line: Vec<u8>,
        value: Value,
        record: Box<Record>,
    },
    Raw(Vec<u8>),
}

fn parse_entry(line: &[u8]) -> Entry {
    if let Ok(value) = serde_json::from_slice::<Value>(line)
        && let Some(record) = record_from_value(&value)
    {
        return Entry::Record {
            line: line.to_vec(),
            value,
            record: Box::new(record),
        };
    }
    Entry::Raw(line.to_vec())
}

fn parse_entries(bytes: &[u8]) -> Vec<Entry> {
    text::lines(bytes).map(parse_entry).collect()
}

fn read_records(path: &Path) -> Vec<Record> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    parse_entries(&bytes)
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Record { record, .. } => Some(*record),
            Entry::Raw(_) => None,
        })
        .collect()
}

fn set_record_value(value: &mut Value, record: &Record) {
    let Value::Object(map) = value else {
        return;
    };
    if let Value::Object(fields) = record_value(record) {
        for (key, field) in fields {
            map.insert(key, field);
        }
    }
}

fn serialize_entries(entries: &[Entry]) -> Vec<u8> {
    let mut out = Vec::new();
    for entry in entries {
        let line = match entry {
            Entry::Record { line, .. } => line,
            Entry::Raw(line) => line,
        };
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

fn write_records(path: &Path, entries: &[Entry], existing: Option<&[u8]>) -> bool {
    let bytes = serialize_entries(entries);
    if existing.is_some_and(|old| old == bytes.as_slice()) {
        return false;
    }
    if existing.is_none() && entries.is_empty() {
        return false;
    }
    billet::store::atomic_write(path, &bytes).is_ok()
}

fn merge_records(entries: &mut Vec<Entry>, new: Vec<Record>) -> bool {
    let mut changed = false;
    for record in new {
        let position = entries.iter().position(|entry| match entry {
            Entry::Record { record: old, .. } => {
                old.issue == record.issue && old.round == record.round && old.role == record.role
            }
            Entry::Raw(_) => false,
        });
        if let Some(position) = position {
            if let Entry::Record {
                line,
                value,
                record: old,
            } = &mut entries[position]
                && **old != record
            {
                set_record_value(value, &record);
                if let Ok(bytes) = serde_json::to_vec(value) {
                    *line = bytes;
                }
                **old = record;
                changed = true;
            }
        } else {
            let value = record_value(&record);
            if let Ok(line) = serde_json::to_vec(&value) {
                entries.push(Entry::Record {
                    line,
                    value,
                    record: Box::new(record),
                });
                changed = true;
            }
        }
    }
    changed
}

struct Context<'a> {
    issue_id: &'a str,
    history: &'a str,
    notes: &'a str,
    created_at: Option<&'a str>,
}

struct RecordSpec<'a> {
    role: &'a str,
    round: i64,
    primary: &'a Path,
    verdict: String,
    findings: BTreeMap<String, i64>,
    changes: BTreeMap<String, i64>,
}

fn collect_record(
    out: &mut Vec<Record>,
    ctx: &Context<'_>,
    sessions: &BTreeMap<(String, String), SessionAgg>,
    spec: RecordSpec<'_>,
) {
    let role = spec.role;
    let round = spec.round;
    let primary = spec.primary;
    let round_key = format!("{round:02}");
    let session = sessions.get(&(role.to_string(), round_key));
    let has_session = matches!(session, Some(session) if !session.agent.is_empty());
    if has_session
        && matches!(
            spec.verdict.as_str(),
            "in progress" | "missing Verdict section" | "unrecognized verdict"
        )
    {
        return;
    }
    let (agent, model, started, ended) = match session {
        Some(session) if !session.agent.is_empty() => {
            let (fallback_start, fallback_end) =
                round_times(role, round, primary, ctx.history, ctx.notes, ctx.created_at);
            (
                session.agent.clone(),
                session.model.clone(),
                session.started.clone().unwrap_or(fallback_start),
                session.ended.clone().unwrap_or(fallback_end),
            )
        }
        _ => {
            let (started, ended) =
                round_times(role, round, primary, ctx.history, ctx.notes, ctx.created_at);
            ("by hand".to_string(), "by hand".to_string(), started, ended)
        }
    };
    out.push(Record {
        issue: ctx.issue_id.to_string(),
        round,
        role: role.to_string(),
        agent,
        model,
        started,
        ended,
        verdict: spec.verdict,
        findings: spec.findings,
        changes: spec.changes,
    });
}

fn collect_records(docs_dir: &Path, ctx: &Context<'_>) -> Vec<Record> {
    let sessions = session_map(docs_dir);
    let mut out = Vec::new();
    let prep = [
        ("design.md", "designer"),
        ("architecture.md", "architect"),
        ("contract-audit.md", "contract-audit"),
    ];
    for (file, role) in prep {
        let path = docs_dir.join(file);
        if !path.is_file() {
            continue;
        }
        let verdict = if role == "contract-audit" {
            issue::verdict(&path)
        } else {
            String::new()
        };
        let findings = if role == "contract-audit" {
            priority_map(&path, "Findings")
        } else {
            BTreeMap::new()
        };
        collect_record(
            &mut out,
            ctx,
            &sessions,
            RecordSpec {
                role,
                round: 0,
                primary: &path,
                verdict,
                findings,
                changes: BTreeMap::new(),
            },
        );
    }
    let review = docs_dir.join("review");
    let mut rounds: Vec<i64> = fs::read_dir(&review)
        .map(|list| {
            list.filter_map(|entry| entry.ok())
                .filter_map(|entry| {
                    let name = entry.file_name();
                    let name = name.to_str()?;
                    let number = name.strip_prefix("round-")?.parse::<i64>().ok()?;
                    entry.path().is_dir().then_some(number)
                })
                .collect()
        })
        .unwrap_or_default();
    rounds.sort_unstable();
    rounds.dedup();
    for round in rounds {
        let dir = review.join(format!("round-{round:02}"));
        let handoff = dir.join("handoff.md");
        if handoff.is_file() {
            collect_record(
                &mut out,
                ctx,
                &sessions,
                RecordSpec {
                    role: "dev",
                    round,
                    primary: &handoff,
                    verdict: String::new(),
                    findings: BTreeMap::new(),
                    changes: BTreeMap::new(),
                },
            );
        }
        let report_lead = dir.join("audit-lead.md");
        let report_gate = dir.join("audit-gate.md");
        let gate_changes = report_gate.is_file()
            && issue::verdict(&report_gate) == "changes needed"
            && !report_lead.is_file();
        for (name, path) in status_audit_reports(&dir) {
            if name == "lead" {
                continue;
            }
            let role = if name == "gate" {
                "gate".to_string()
            } else {
                format!("audit-{name}")
            };
            let changes = if name == "gate" && gate_changes {
                priority_map(&dir.join("decision.md"), "Changes")
            } else {
                BTreeMap::new()
            };
            collect_record(
                &mut out,
                ctx,
                &sessions,
                RecordSpec {
                    role: &role,
                    round,
                    primary: &path,
                    verdict: issue::verdict(&path),
                    findings: priority_map(&path, "Findings"),
                    changes,
                },
            );
        }
        let decision = dir.join("decision.md");
        if report_lead.is_file() || (decision.is_file() && !gate_changes) {
            let primary = if decision.is_file() {
                &decision
            } else {
                &report_lead
            };
            let decision_verdict = if decision.is_file() {
                issue::verdict(&decision)
            } else {
                String::new()
            };
            let report_verdict = if report_lead.is_file() {
                issue::verdict(&report_lead)
            } else {
                String::new()
            };
            let verdict = if matches!(
                decision_verdict.as_str(),
                "accepted" | "accepted with notes" | "changes needed"
            ) {
                decision_verdict
            } else if !matches!(
                report_verdict.as_str(),
                "" | "in progress" | "missing Verdict section" | "unrecognized verdict"
            ) {
                report_verdict
            } else {
                decision_verdict
            };
            let findings = if report_lead.is_file() {
                priority_map(&report_lead, "Findings")
            } else {
                BTreeMap::new()
            };
            let changes = if decision.is_file() {
                priority_map(&decision, "Changes")
            } else {
                BTreeMap::new()
            };
            collect_record(
                &mut out,
                ctx,
                &sessions,
                RecordSpec {
                    role: "lead",
                    round,
                    primary,
                    verdict,
                    findings,
                    changes,
                },
            );
        }
    }
    out
}

fn status_audit_reports(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = fs::read_dir(dir)
        .map(|list| {
            list.filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|path| path.is_file())
                .filter_map(|path| {
                    let name = path.file_name()?.to_str()?.strip_suffix(".md")?;
                    let name = name.strip_prefix("audit-")?;
                    Some((name.to_string(), path))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn sync_loaded(
    root: &Path,
    registry: &Path,
    key: &str,
    docs: &str,
    fallback_id: &str,
    filter: Option<(&str, &str)>,
) -> bool {
    if !stats_on(root) {
        return false;
    }
    let path = stats_file(registry);
    let loaded = billet::store::find(registry, key).ok().flatten();
    let prefix = registry_prefix(registry);
    let (issue_id, history, notes, created_at) = match &loaded {
        Some(item) => (
            billet::issue::handle(&prefix, item.issue.number),
            item.issue.history.clone(),
            item.issue.notes.clone(),
            item.issue.created_at.clone(),
        ),
        None => (fallback_id.to_string(), String::new(), String::new(), None),
    };
    let docs_dir = root.join(docs);
    let ctx = Context {
        issue_id: &issue_id,
        history: &history,
        notes: &notes,
        created_at: created_at.as_deref(),
    };
    let mut new = collect_records(&docs_dir, &ctx);
    if let Some((role, round)) = filter {
        let round = round.parse::<i64>().ok();
        new.retain(|record| record.role == role && Some(record.round) == round);
    }
    if new.is_empty() {
        return false;
    }
    let _guard = billet::store::lock(registry).ok();
    let existing = fs::read(&path).ok();
    let mut entries = existing.as_deref().map(parse_entries).unwrap_or_default();
    if !merge_records(&mut entries, new) {
        return false;
    }
    write_records(&path, &entries, existing.as_deref())
}

pub(crate) fn sync_issue(issue: &Issue) {
    let registry = registry_dir(&issue.root, issue.blt_dir.as_deref());
    let _ = sync_loaded(
        &issue.root,
        &registry,
        &issue.key,
        &issue.docs,
        &issue.id,
        None,
    );
}

pub(crate) fn sync_issue_role(issue: &Issue, role: &str, round: &str) {
    let registry = registry_dir(&issue.root, issue.blt_dir.as_deref());
    let _ = sync_loaded(
        &issue.root,
        &registry,
        &issue.key,
        &issue.docs,
        &issue.id,
        Some((role, round)),
    );
}

pub(crate) fn sync_in_worker(root: &Path, docs: &str, fallback_id: &str, role: &str, round: &str) {
    let registry = env::var_os("BLT_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() || path.exists())
        .unwrap_or_else(|| root.join(".blt"));
    let key = Path::new(docs)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if key.is_empty() {
        return;
    }
    let _ = sync_loaded(root, &registry, key, docs, fallback_id, Some((role, round)));
}

fn collect_live(root: &Path, registry: &Path) -> Vec<Record> {
    let Ok(loaded) = billet::store::load_all(registry) else {
        return Vec::new();
    };
    let prefix = registry_prefix(registry);
    let mut records = Vec::new();
    for item in loaded {
        let docs = format!(".blt/docs/{}", item.issue.id);
        let docs_dir = root.join(&docs);
        let issue_id = billet::issue::handle(&prefix, item.issue.number);
        let ctx = Context {
            issue_id: &issue_id,
            history: &item.issue.history,
            notes: &item.issue.notes,
            created_at: item.issue.created_at.as_deref(),
        };
        records.extend(collect_records(&docs_dir, &ctx));
    }
    records
}

fn seconds(started: &str, ended: &str) -> i64 {
    match (crate::report::epoch(started), crate::report::epoch(ended)) {
        (Some(start), Some(end)) if end > start => end - start,
        _ => 0,
    }
}

fn clock(secs: i64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m{:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h{:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

#[derive(Default)]
struct Agg {
    rounds: BTreeSet<(String, i64)>,
    accepted: BTreeSet<(String, i64)>,
    findings: BTreeMap<String, i64>,
    changes: BTreeMap<String, i64>,
    seconds: i64,
}

impl Agg {
    fn add(&mut self, record: &Record, accepted_round: Option<i64>) {
        self.rounds.insert((record.issue.clone(), record.round));
        if accepted_round == Some(record.round) && record.round > 0 {
            self.accepted.insert((record.issue.clone(), record.round));
        }
        for (key, count) in &record.findings {
            *self.findings.entry(key.clone()).or_insert(0) += count;
        }
        for (key, count) in &record.changes {
            *self.changes.entry(key.clone()).or_insert(0) += count;
        }
        self.seconds += seconds(&record.started, &record.ended);
    }

    fn rounds_to_acceptance(&self) -> i64 {
        self.accepted.iter().map(|(_, round)| *round).sum()
    }
}

fn accepted_rounds(records: &[Record]) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for record in records {
        if record.role == "lead"
            && matches!(record.verdict.as_str(), "accepted" | "accepted with notes")
            && record.round > 0
        {
            out.entry(record.issue.clone())
                .and_modify(|round| *round = (*round).max(record.round))
                .or_insert(record.round);
        }
    }
    out
}

fn priority_list(map: &BTreeMap<String, i64>) -> String {
    (0..5)
        .map(|priority| {
            map.get(&format!("P{priority}"))
                .copied()
                .unwrap_or(0)
                .to_string()
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn print_off(root: &Path, json: bool) {
    let file = config::read_loop_file(root, "");
    let path = String::from_utf8_lossy(&file.path).into_owned();
    if json {
        let value = json!({
            "collection": "off",
            "message": "stats collection is off",
            "loop_file": path,
            "rows": [],
        });
        println!("{value}");
    } else {
        println!("Stats collection: off (loop file {path}).");
    }
}

fn print_rows(by: &str, records: &[Record]) -> io::Result<()> {
    let accepted = accepted_rounds(records);
    let mut rows: BTreeMap<(String, String, String), Agg> = BTreeMap::new();
    for record in records {
        let key = match by {
            "agent" => (record.agent.clone(), record.role.clone(), String::new()),
            "role" => (record.role.clone(), record.agent.clone(), String::new()),
            _ => (
                record.issue.clone(),
                record.role.clone(),
                record.agent.clone(),
            ),
        };
        rows.entry(key)
            .or_default()
            .add(record, accepted.get(&record.issue).copied());
    }
    let mut out = io::stdout().lock();
    if by == "issue" {
        writeln!(
            out,
            "Issue  Role  Agent  Rounds  To accept  Time  Findings P0,P1,P2,P3,P4  Changes P0,P1,P2,P3,P4"
        )?;
    } else if by == "role" {
        writeln!(
            out,
            "Role  Agent  Rounds  To accept  Time  Findings P0,P1,P2,P3,P4  Changes P0,P1,P2,P3,P4"
        )?;
    } else {
        writeln!(
            out,
            "Agent  Role  Rounds  To accept  Time  Findings P0,P1,P2,P3,P4  Changes P0,P1,P2,P3,P4"
        )?;
    }
    let mut total_findings = BTreeMap::new();
    let mut total_changes = BTreeMap::new();
    for ((first, second, third), agg) in &rows {
        let rounds = agg.rounds.len();
        let to_accept = agg.rounds_to_acceptance();
        let time = clock(agg.seconds);
        let findings = priority_list(&agg.findings);
        let changes = priority_list(&agg.changes);
        if by == "issue" {
            writeln!(
                out,
                "{first}  {second}  {third}  {rounds}  {to_accept}  {time}  {findings}  {changes}"
            )?;
        } else {
            writeln!(
                out,
                "{first}  {second}  {rounds}  {to_accept}  {time}  {findings}  {changes}"
            )?;
        }
        for (key, count) in &agg.findings {
            *total_findings.entry(key.clone()).or_insert(0) += count;
        }
        for (key, count) in &agg.changes {
            *total_changes.entry(key.clone()).or_insert(0) += count;
        }
    }
    let rounds = rows.values().map(|agg| agg.rounds.len()).sum::<usize>();
    let to_accept: i64 = rows.values().map(Agg::rounds_to_acceptance).sum();
    let total_seconds: i64 = rows.values().map(|agg| agg.seconds).sum();
    let total_findings = priority_list(&total_findings);
    let total_changes = priority_list(&total_changes);
    if by == "issue" {
        writeln!(
            out,
            "Total  -  -  {rounds}  {to_accept}  {}  {total_findings}  {total_changes}",
            clock(total_seconds)
        )?;
    } else {
        writeln!(
            out,
            "Total  -  {rounds}  {to_accept}  {}  {total_findings}  {total_changes}",
            clock(total_seconds)
        )?;
    }
    out.flush()
}

fn print_json(by: &str, records: &[Record]) -> io::Result<()> {
    let accepted = accepted_rounds(records);
    let mut rows: BTreeMap<(String, String, String), Agg> = BTreeMap::new();
    for record in records {
        let key = match by {
            "agent" => (record.agent.clone(), record.role.clone(), String::new()),
            "role" => (record.role.clone(), record.agent.clone(), String::new()),
            _ => (
                record.issue.clone(),
                record.role.clone(),
                record.agent.clone(),
            ),
        };
        rows.entry(key)
            .or_default()
            .add(record, accepted.get(&record.issue).copied());
    }
    let mut list = Vec::new();
    for ((first, second, third), agg) in &rows {
        let rounds = agg.rounds.len() as i64;
        let to_accept = agg.rounds_to_acceptance();
        let mut row = Map::new();
        match by {
            "issue" => {
                row.insert("issue".into(), json!(first));
                row.insert("role".into(), json!(second));
                row.insert("agent".into(), json!(third));
            }
            "role" => {
                row.insert("role".into(), json!(first));
                row.insert("agent".into(), json!(second));
            }
            _ => {
                row.insert("agent".into(), json!(first));
                row.insert("role".into(), json!(second));
            }
        }
        row.insert("rounds".into(), json!(rounds));
        row.insert("rounds_to_acceptance".into(), json!(to_accept));
        row.insert("findings".into(), priority_value(&agg.findings));
        row.insert("changes".into(), priority_value(&agg.changes));
        row.insert("time_seconds".into(), json!(agg.seconds));
        row.insert("time".into(), json!(clock(agg.seconds)));
        list.push(Value::Object(row));
    }
    let root = Value::Object({
        let mut map = Map::new();
        map.insert("collection".into(), json!("on"));
        map.insert("by".into(), json!(by));
        map.insert("rows".into(), Value::Array(list));
        map
    });
    println!("{root}");
    Ok(())
}

pub(crate) fn run(args: &[std::ffi::OsString], self_path: &Path) -> io::Result<u8> {
    let _ = self_path;
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let mut by = "agent".to_string();
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_encoded_bytes();
        if arg == b"--json" {
            if json {
                return refuse(USAGE, None);
            }
            json = true;
        } else if arg == b"--by" {
            let Some(value) = args.get(index + 1) else {
                return refuse(USAGE, None);
            };
            let value = value.as_encoded_bytes();
            if !matches!(value, b"agent" | b"role" | b"issue") {
                return refuse(USAGE, None);
            }
            by = String::from_utf8_lossy(value).into_owned();
            index += 1;
        } else {
            return refuse(USAGE, None);
        }
        index += 1;
    }
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let registry = registry_dir(&root, blt_dir.as_deref());
    if !stats_on(&root) {
        print_off(&root, json);
        return Ok(0);
    }
    let mut records = read_records(&stats_file(&registry));
    for record in collect_live(&root, &registry) {
        let known = records.iter().any(|old| {
            old.issue == record.issue && old.round == record.round && old.role == record.role
        });
        if !known {
            records.push(record);
        }
    }
    if json {
        print_json(&by, &records)?;
    } else {
        print_rows(&by, &records)?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::{Agg, Record, priority_value, seconds};
    use std::collections::BTreeMap;

    #[test]
    fn priority_value_keeps_zero_counts_and_extra_priorities() {
        let mut map = BTreeMap::new();
        map.insert("P1".to_string(), 2);
        map.insert("P5".to_string(), 1);
        let value = priority_value(&map);
        assert_eq!(value["P0"], 0);
        assert_eq!(value["P1"], 2);
        assert_eq!(value["P4"], 0);
        assert_eq!(value["P5"], 1);
        assert_eq!(seconds("2026-01-01T00:00:00Z", "2026-01-01T00:01:30Z"), 90);
        assert_eq!(seconds("bad", "2026-01-01T00:01:30Z"), 0);
    }

    #[test]
    fn agg_counts_distinct_rounds_and_acceptance() {
        let mut agg = Agg::default();
        let record = Record {
            issue: "B1".to_string(),
            round: 2,
            role: "dev".to_string(),
            agent: "claude".to_string(),
            model: "m".to_string(),
            started: "2026-01-01T00:00:00Z".to_string(),
            ended: "2026-01-01T00:01:00Z".to_string(),
            verdict: String::new(),
            findings: BTreeMap::new(),
            changes: BTreeMap::new(),
        };
        agg.add(&record, Some(2));
        assert_eq!(agg.rounds.len(), 1);
        assert_eq!(agg.rounds_to_acceptance(), 2);
        assert_eq!(agg.seconds, 60);
    }
}

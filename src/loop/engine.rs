mod driver;

use crate::issue::{self, Issue};
use crate::session::{self, Run, Setting};
use crate::session_state::{self, SessionState};
use crate::signal::{self, SignalMode};
use crate::{os_from_bytes, status, text};
use serde_json::{Value, json};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT: u64 = 540;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Work,
    Cruise,
}

impl Mode {
    pub(crate) fn signer(self) -> &'static str {
        match self {
            Mode::Work => "supervisor",
            Mode::Cruise => "navigator",
        }
    }
}

#[derive(Clone)]
pub(crate) struct CruisePaths {
    pub(crate) dir: PathBuf,
    pub(crate) settings: PathBuf,
    pub(crate) queue: PathBuf,
    pub(crate) roster: PathBuf,
    pub(crate) roles: PathBuf,
    pub(crate) events: PathBuf,
    pub(crate) offset: PathBuf,
    pub(crate) end: PathBuf,
    pub(crate) pid: PathBuf,
    pub(crate) lock: PathBuf,
    pub(crate) queue_guard: PathBuf,
    pub(crate) events_guard: PathBuf,
    pub(crate) read_guard: PathBuf,
    pub(crate) stop_shown_guard: PathBuf,
    pub(crate) run_id: PathBuf,
}

impl CruisePaths {
    pub(crate) fn new(root: &Path) -> CruisePaths {
        let hash_dir = session_state::state_root()
            .join("blt-loop")
            .join(session_state::root_hash(root).unwrap_or_default());
        Self::from_hash_dir(&hash_dir)
    }

    pub(crate) fn from_hash_dir(hash_dir: &Path) -> CruisePaths {
        Self::from_dir(hash_dir.join("cruise"))
    }

    pub(crate) fn from_dir(dir: PathBuf) -> CruisePaths {
        let name = dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "cruise".to_string());
        let parent = dir.parent().map(Path::to_path_buf).unwrap_or_default();
        let sibling = |suffix: &str| parent.join(format!("{name}.{suffix}"));
        CruisePaths {
            settings: dir.join("settings"),
            queue: dir.join("queue"),
            roster: dir.join("roster"),
            roles: dir.join("roles"),
            events: dir.join("events"),
            offset: dir.join("events.offset"),
            end: dir.join("end"),
            pid: dir.join("driver.pid"),
            lock: sibling("driver.lock"),
            queue_guard: sibling("queue.guard"),
            events_guard: sibling("events.guard"),
            read_guard: sibling("read.guard"),
            stop_shown_guard: sibling("stop-shown.guard"),
            run_id: dir.join("run-id"),
            dir,
        }
    }
}

fn cruise_file_name(paths: &CruisePaths) -> String {
    paths
        .dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "cruise".to_string())
}

pub(crate) fn hold_cruise_run(root: &Path, run_id: &str) -> io::Result<Option<File>> {
    lock_run(&CruisePaths::new(root), Some(run_id))
}

pub(crate) fn lock_cruise_end(paths: &CruisePaths) -> io::Result<File> {
    let Some(parent) = paths.dir.parent() else {
        return Err(io::Error::other("cruise path has no parent"));
    };
    fs::create_dir_all(parent)?;
    let lock_path = parent.join(format!("{}.end.lock", cruise_file_name(paths)));
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;
    guard.lock()?;
    Ok(guard)
}

fn lock_run(paths: &CruisePaths, run_id: Option<&str>) -> io::Result<Option<File>> {
    let guard = lock_cruise_end(paths)?;
    let same = paths.dir.is_dir() && read_run_id(paths).as_deref() == run_id;
    Ok(same.then_some(guard))
}

pub(crate) fn in_run<T>(
    paths: &CruisePaths,
    run_id: Option<&str>,
    held: Option<&CruiseEnd>,
    f: impl FnOnce() -> io::Result<T>,
) -> io::Result<Option<T>> {
    let _guard = match held {
        Some(end) if end.end_guard.is_some() => {
            if end.run_id.as_deref() != run_id {
                return Ok(None);
            }
            None
        }
        _ => match lock_run(paths, run_id)? {
            Some(guard) => Some(guard),
            None => return Ok(None),
        },
    };
    f().map(Some)
}

pub(crate) fn peek_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    offset_path: &Path,
) -> io::Result<Option<Vec<u8>>> {
    in_run(paths, run_id, None, || {
        peek_new_events_at(&paths.events, offset_path, &paths.events_guard).map(|(new, _)| new)
    })
}

pub(crate) struct ConsumedInRun {
    pub(crate) batch: NewEvents,
    pub(crate) ended: bool,
}

pub(crate) fn consume_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    offset_path: &Path,
) -> io::Result<Option<ConsumedInRun>> {
    pause_before_end_lock();
    let _read = open_file_guard(&paths.read_guard)?;
    in_run(paths, run_id, None, || {
        let ended = paths.end.is_file();
        let batch = consume_events_at(
            &paths.events,
            offset_path,
            &paths.events_guard,
            true,
            !ended,
        )?;
        Ok(ConsumedInRun { batch, ended })
    })
}

pub(crate) struct Peeked {
    pub(crate) batch: NewEvents,
    start: (u64, Option<u64>),
    len: u64,
    hash: u64,
}

pub(crate) fn peek_batch_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    offset_path: &Path,
) -> io::Result<Option<Peeked>> {
    in_run(paths, run_id, None, || {
        let _guard = open_file_guard(&paths.events_guard)?;
        let start = read_offset(offset_path);
        let bytes = read_events_file(&paths.events, true)?;
        let raw = new_slice(&bytes, start.0, start.1);
        Ok(Peeked {
            batch: NewEvents {
                text: strip_stop_marks(raw),
                stops: stop_marks(raw),
            },
            start,
            len: bytes.len() as u64,
            hash: bytes_hash(&bytes),
        })
    })
}

pub(crate) enum Printed {
    Gone,
    Moved,
    Done(Option<String>),
}

pub(crate) fn print_peeked_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    offset_path: &Path,
    peeked: &Peeked,
    shown: &[StopRef],
    output: &[u8],
) -> io::Result<Printed> {
    let _read = open_file_guard(&paths.read_guard)?;
    let still = in_run(paths, run_id, None, || {
        let _events_guard = open_file_guard(&paths.events_guard)?;
        Ok(
            if paths.end.is_file() || read_offset(offset_path) != peeked.start {
                Some(Printed::Moved)
            } else {
                None
            },
        )
    })?;
    match still {
        None => return Ok(Printed::Gone),
        Some(Some(moved)) => return Ok(moved),
        Some(None) => {}
    }
    pause_at_gate("BLT_LOOP_TEST_WAIT_WRITE_GATE");
    write_cruise_end_output(output)?;
    let done = in_run(paths, run_id, None, || {
        let _events_guard = open_file_guard(&paths.events_guard)?;
        write_offset(offset_path, peeked.len, peeked.hash)?;
        Ok(record_shown(&paths.events, shown))
    })?;
    Ok(Printed::Done(done.flatten()))
}

pub(crate) fn driver_alive_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
) -> io::Result<Option<bool>> {
    in_run(paths, run_id, None, || {
        Ok(paths.end.is_file() || running_pid(&paths.pid).is_some())
    })
}

pub(crate) fn record_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    stops: &[StopRef],
) -> Option<String> {
    in_run(paths, run_id, None, || {
        Ok(record_shown(&paths.events, stops))
    })
    .ok()
    .flatten()
    .flatten()
}

pub(crate) fn queue_in_run(
    paths: &CruisePaths,
    run_id: Option<&str>,
    held: Option<&CruiseEnd>,
) -> io::Result<Option<Vec<String>>> {
    in_run(paths, run_id, held, || {
        with_queue_lock(paths, || read_queue(paths))
    })
}

pub(crate) fn print_run_gone(prefix: &[u8], seen: &[u8]) -> io::Result<u8> {
    let mut out = prefix.to_vec();
    out.extend_from_slice(seen);
    out.extend_from_slice(b"Next: none\n");
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    Ok(0)
}

pub(crate) fn read_run_id(paths: &CruisePaths) -> Option<String> {
    let bytes = fs::read(&paths.run_id).ok()?;
    let id = String::from_utf8_lossy(&bytes).trim().to_string();
    (!id.is_empty()).then_some(id)
}

pub(crate) fn new_run_id() -> String {
    new_stop_occurrence()
}

pub(crate) fn stop_path(state: &SessionState) -> PathBuf {
    state.dir.join("stop")
}

pub(crate) fn answer_path(state: &SessionState) -> PathBuf {
    state.dir.join("answer")
}

pub(crate) fn stop_event_path(state: &SessionState) -> PathBuf {
    state.dir.join("stop-event")
}

pub(crate) fn work_events_path(state: &SessionState) -> PathBuf {
    state.dir.join("events")
}

pub(crate) fn work_offset_path(state: &SessionState) -> PathBuf {
    state.dir.join("events.offset")
}

pub(crate) fn work_end_path(state: &SessionState) -> PathBuf {
    state.dir.join("end")
}

pub(crate) fn work_pid_path(state: &SessionState) -> PathBuf {
    state.dir.join("driver.pid")
}

pub(crate) fn work_lock_path(state: &SessionState) -> PathBuf {
    state.dir.join("driver.lock")
}

fn issue_lock_path(state: &SessionState) -> PathBuf {
    state.dir.join("issue.lock")
}

pub(crate) fn lock_issue(state: &SessionState) -> io::Result<File> {
    fs::create_dir_all(&state.dir)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(issue_lock_path(state))?;
    file.lock()?;
    Ok(file)
}

pub(crate) struct IssueLock(Option<File>);

impl IssueLock {
    pub(crate) fn new(state: &SessionState) -> io::Result<IssueLock> {
        let mut lock = IssueLock(None);
        lock.acquire(state)?;
        Ok(lock)
    }

    pub(crate) fn acquire(&mut self, state: &SessionState) -> io::Result<()> {
        if self.0.is_none() {
            self.0 = Some(lock_issue(state)?);
        }
        Ok(())
    }

    pub(crate) fn release(&mut self) {
        self.0 = None;
    }
}

fn progress_path(state: &SessionState) -> PathBuf {
    state.dir.join("engine")
}

pub(crate) const TOLD_AGENT_WAIT_PREFIX: &str = "told-agent-wait-";

pub(crate) fn told_agent_wait_key(waiting_key: &str) -> Option<String> {
    waiting_key
        .strip_prefix("waiting-agent-")
        .map(|suffix| format!("{TOLD_AGENT_WAIT_PREFIX}{suffix}"))
}

pub(crate) fn clear_progress_value(state: &SessionState, key: &str) -> io::Result<()> {
    if progress_get(state, key).is_some_and(|value| !value.is_empty()) {
        return progress_set(state, key, "");
    }
    Ok(())
}

pub(crate) fn progress_get(state: &SessionState, key: &str) -> Option<String> {
    let bytes = fs::read(progress_path(state)).ok()?;
    let prefix = format!("{key}=");
    let mut found = None;
    for line in text::lines(&bytes) {
        if let Some(value) = line.strip_prefix(prefix.as_bytes()) {
            found = Some(String::from_utf8_lossy(value).into_owned());
        }
    }
    found
}

pub(crate) fn progress_prefix(state: &SessionState, prefix: &str) -> Vec<(String, String)> {
    let Ok(bytes) = fs::read(progress_path(state)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text::lines(&bytes) {
        let Some(pos) = line.iter().position(|b| *b == b'=') else {
            continue;
        };
        let key = String::from_utf8_lossy(&line[..pos]);
        if !key.starts_with(prefix) {
            continue;
        }
        let value = String::from_utf8_lossy(&line[pos + 1..]).into_owned();
        if !value.is_empty() {
            out.push((key.into_owned(), value));
        }
    }
    out
}

pub(crate) fn progress_clear_prefix(state: &SessionState, prefix: &str) -> io::Result<()> {
    let path = progress_path(state);
    if !state.dir.is_dir() {
        return Ok(());
    }
    let _lock = session_state::lock_write_path(&path)?;
    let Ok(bytes) = fs::read(&path) else {
        return Ok(());
    };
    let mut out = Vec::new();
    let mut changed = false;
    for line in text::lines(&bytes) {
        let remove = line
            .iter()
            .position(|b| *b == b'=')
            .is_some_and(|pos| String::from_utf8_lossy(&line[..pos]).starts_with(prefix));
        if remove {
            changed = true;
            continue;
        }
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    if !changed {
        return Ok(());
    }
    let tmp = state.dir.join("engine.loop-tmp");
    fs::write(&tmp, out)?;
    fs::rename(&tmp, &path)
}

pub(crate) fn waiting_agent(state: &SessionState) -> Option<String> {
    progress_prefix(state, "waiting-agent-")
        .into_iter()
        .next()
        .map(|(_, agent)| agent)
}

#[derive(Clone, Debug)]
pub(crate) struct ExternalWait {
    pub(crate) role: String,
    pub(crate) round: String,
}

pub(crate) fn parse_external_wait_key(key: &str) -> Option<ExternalWait> {
    let rest = key.strip_prefix("waiting-external-")?;
    let (role, round) = rest.rsplit_once('-')?;
    if role.is_empty() || round.is_empty() {
        return None;
    }
    Some(ExternalWait {
        role: role.to_string(),
        round: round.to_string(),
    })
}

pub(crate) fn waiting_external(state: &SessionState) -> Option<ExternalWait> {
    progress_prefix(state, "waiting-external-")
        .into_iter()
        .find_map(|(key, _)| parse_external_wait_key(&key))
}

pub(crate) fn session_belongs_to_run(state: &SessionState, dir: &Path) -> bool {
    let info = dir.join("info");
    let info_run_id = issue::value(&info, "run_id").filter(|id| !id.is_empty());
    if let Some(run_id) = state.run_value("run-id").filter(|id| !id.is_empty()) {
        return info_run_id.as_deref() == Some(run_id.as_str());
    }
    if info_run_id.is_some() {
        return false;
    }
    let current_run = state.run_value("started").unwrap_or_default();
    let info_run = issue::value(&info, "run").unwrap_or_default();
    !current_run.is_empty() && info_run == current_run
}

pub(crate) fn session_is_foreign(state: &SessionState, dir: &Path) -> bool {
    let info = dir.join("info");
    if issue::value(&info, "run").unwrap_or_default().is_empty() {
        return true;
    }
    if let Some(info_run_id) = issue::value(&info, "run_id").filter(|id| !id.is_empty())
        && state.run_value("run-id").as_deref() != Some(info_run_id.as_str())
    {
        return true;
    }
    if let Some(name) = dir.file_name().and_then(OsStr::to_str)
        && progress_get(state, "external-sessions")
            .unwrap_or_default()
            .split(',')
            .any(|item| item == name)
    {
        return true;
    }
    false
}

pub(crate) fn record_external_session(state: &SessionState, name: &str) -> io::Result<()> {
    if name.is_empty() {
        return Ok(());
    }
    let mut items: Vec<String> = progress_get(state, "external-sessions")
        .unwrap_or_default()
        .split(',')
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect();
    if !items.iter().any(|item| item == name) {
        items.push(name.to_string());
        progress_set(state, "external-sessions", &items.join(","))?;
    }
    Ok(())
}

fn live_session_source(dir: &Path) -> String {
    let info = dir.join("info");
    let seq = dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let agent = issue::value(&info, "agent").unwrap_or_default();
    let model = issue::value(&info, "model").unwrap_or_default();
    let effort = issue::value(&info, "effort").unwrap_or_default();
    let run_started = issue::value(&info, "run").unwrap_or_default();
    let origin = if run_started.is_empty() {
        "by hand".to_string()
    } else {
        format!("run {run_started}")
    };
    if agent.is_empty() {
        format!("live session {seq} [{origin}]")
    } else {
        let model = if model.is_empty() {
            "default model"
        } else {
            &model
        };
        let effort = if effort.is_empty() {
            "default effort"
        } else {
            &effort
        };
        format!("live session {seq} [{origin}, {agent}, {model}, {effort}]")
    }
}

fn role_verdict_files(issue: &Issue, role_key: &str, round: &str) -> Vec<(String, String)> {
    match role_key {
        "contract-audit" => vec![(
            "contract audit".to_string(),
            format!("{}/contract-audit.md", issue.docs),
        )],
        "lead" => vec![
            (
                "report lead".to_string(),
                format!("{}/review/round-{round}/audit-lead.md", issue.docs),
            ),
            (
                "decision".to_string(),
                format!("{}/review/round-{round}/decision.md", issue.docs),
            ),
        ],
        "gate" => vec![(
            "report gate".to_string(),
            format!("{}/review/round-{round}/audit-gate.md", issue.docs),
        )],
        key if key.starts_with("audit-") => {
            let n = key.strip_prefix("audit-").unwrap_or_default();
            vec![(
                format!("report {n}"),
                format!("{}/review/round-{round}/audit-{n}.md", issue.docs),
            )]
        }
        _ => Vec::new(),
    }
}

pub(crate) fn role_verdict_paths(issue: &Issue, role_key: &str, round: &str) -> Vec<PathBuf> {
    role_verdict_files(issue, role_key, round)
        .into_iter()
        .map(|(_, rel)| issue.root.join(rel))
        .collect()
}

fn this_run_owns_role(state: &SessionState, role_key: &str, round: &str) -> bool {
    match progress_get(state, &format!("in-run-{role_key}-{round}")).as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => state.session_dirs().iter().any(|dir| {
            let info = dir.join("info");
            issue::value(&info, "role").as_deref() == Some(role_key)
                && issue::value(&info, "round").as_deref() == Some(round)
                && session_belongs_to_run(state, dir)
        }),
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ExternalProgress {
    pub(crate) role: String,
    pub(crate) round: String,
    pub(crate) sources: Vec<String>,
    pub(crate) summary: String,
}

pub(crate) fn external_role_in_progress(
    issue: &Issue,
    state: &SessionState,
    role_key: &str,
    round: &str,
    own_run: bool,
) -> Option<ExternalProgress> {
    let mut sources = Vec::new();
    for dir in state.session_dirs() {
        if !state.session_running(&dir) {
            continue;
        }
        let info = dir.join("info");
        if issue::value(&info, "role").as_deref() != Some(role_key)
            || issue::value(&info, "round").as_deref() != Some(round)
        {
            continue;
        }
        if own_run && session_belongs_to_run(state, &dir) {
            continue;
        }
        sources.push(live_session_source(&dir));
    }
    if !(own_run && this_run_owns_role(state, role_key, round)) {
        let made_round = if role_key == "contract-audit" {
            ""
        } else {
            round
        };
        for (label, rel) in role_verdict_files(issue, role_key, round) {
            let path = issue.root.join(&rel);
            if path.is_file() && issue::verdict(&path) == "in progress" {
                let maker = issue::made_by(issue, role_key, made_round);
                sources.push(format!("{label}: {rel}{maker}"));
            }
        }
    }
    if sources.is_empty() {
        return None;
    }
    let summary = sources.join("; ").replace(['\r', '\n'], " ");
    Some(ExternalProgress {
        role: role_key.to_string(),
        round: round.to_string(),
        sources,
        summary,
    })
}

pub(crate) fn external_next_role_in_progress(
    issue: &Issue,
    state: &SessionState,
    table: &[u8],
    loop_name: &[u8],
) -> Option<ExternalProgress> {
    let kind = status::next_step_kind(issue, loop_name);
    let mut checks: Vec<(String, String)> = Vec::new();
    match kind {
        status::NextStep::Design => checks.push(("designer".to_string(), "00".to_string())),
        status::NextStep::Arch => checks.push(("architect".to_string(), "00".to_string())),
        status::NextStep::ContractAudit => {
            checks.push(("contract-audit".to_string(), "00".to_string()))
        }
        status::NextStep::Dev => {
            if let Some(prepared) = status::preparation_note(&issue.notes) {
                if status::preparation_choice(&prepared, "designer") == "needed"
                    && issue::role_note("designer", &issue.notes).is_none()
                {
                    checks.push(("designer".to_string(), "00".to_string()));
                } else if status::preparation_choice(&prepared, "architect") == "needed"
                    && issue::role_note("architect", &issue.notes).is_none()
                {
                    checks.push(("architect".to_string(), "00".to_string()));
                } else if driver::contract_audit_is_next(issue, state) {
                    checks.push(("contract-audit".to_string(), "00".to_string()));
                }
            }
            if checks.is_empty() {
                checks.push(("dev".to_string(), role_round(issue, "dev")));
            }
        }
        status::NextStep::Lead => {
            let round = role_round(issue, "lead");
            let decision_path = issue.path(&format!("review/round-{round}/decision.md"));
            if decision_path.is_file() && issue::verdict(&decision_path) == "changes needed" {
                return None;
            }
            if !table_settings(table, "gate").is_empty()
                && !matches!(
                    status::gate_verdict_of(issue, issue.rounds).as_deref(),
                    Some("no findings") | Some("changes needed")
                )
            {
                checks.push(("gate".to_string(), round.clone()));
            }
            if status::preparation_note(&issue.notes)
                .as_deref()
                .and_then(status::prepared_auditors)
                == Some("extra")
            {
                for key in extra_role_keys(table) {
                    if !extra_report_valid(issue, &key) {
                        checks.push((key, round.clone()));
                    }
                }
            }
            checks.push(("lead".to_string(), round));
        }
        status::NextStep::Close | status::NextStep::Finish => {
            checks.push(("closer".to_string(), role_round(issue, "closer")));
        }
        status::NextStep::Closed | status::NextStep::Other => return None,
    }
    for (role, round) in checks {
        if let Some(found) = external_role_in_progress(issue, state, &role, &round, false) {
            return Some(found);
        }
    }
    None
}

pub(crate) fn progress_file(state: &SessionState) -> PathBuf {
    progress_path(state)
}

fn progress_value(bytes: &[u8], key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    let mut found = None;
    for line in text::lines(bytes) {
        if let Some(value) = line.strip_prefix(prefix.as_bytes()) {
            found = Some(String::from_utf8_lossy(value).into_owned());
        }
    }
    found
}

fn progress_remove_prefixes(bytes: &[u8], prefixes: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in text::lines(bytes) {
        let key = line
            .iter()
            .position(|byte| *byte == b'=')
            .map(|pos| &line[..pos]);
        let remove = key.is_some_and(|key| {
            prefixes
                .iter()
                .any(|prefix| key.starts_with(prefix.as_bytes()))
        });
        if !remove {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

fn progress_set_in(bytes: &[u8], key: &str, value: &str) -> Vec<u8> {
    let prefix = format!("{key}=");
    let mut out = Vec::new();
    for line in text::lines(bytes) {
        if !line.starts_with(prefix.as_bytes()) {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out.extend_from_slice(prefix.as_bytes());
    out.extend_from_slice(value.as_bytes());
    out.push(b'\n');
    out
}

pub(crate) fn cleared_waits(state: &SessionState, all: bool, keys: &[String]) -> (Vec<u8>, bool) {
    let old = fs::read(progress_path(state)).unwrap_or_default();
    if all {
        let prefixes = vec![
            "waiting-agent-".to_string(),
            TOLD_AGENT_WAIT_PREFIX.to_string(),
        ];
        let bytes = progress_remove_prefixes(&old, &prefixes);
        let bytes = progress_set_in(&bytes, "waiting-peak", "");
        return (bytes, true);
    }
    let prefixes: Vec<String> = keys
        .iter()
        .flat_map(|key| {
            [
                format!("waiting-agent-{key}-"),
                format!("{TOLD_AGENT_WAIT_PREFIX}{key}-"),
            ]
        })
        .collect();
    let mut bytes = progress_remove_prefixes(&old, &prefixes);
    let mut changed = bytes != old;
    if let Some(raw) = progress_value(&bytes, "waiting-peak") {
        let markers: Vec<&str> = raw.split(';').filter(|marker| !marker.is_empty()).collect();
        let kept: Vec<&str> = markers
            .iter()
            .copied()
            .filter(|marker| {
                let role = marker.split('|').next().unwrap_or_default();
                !keys.iter().any(|key| key == role)
            })
            .collect();
        if kept.len() != markers.len() {
            bytes = progress_set_in(&bytes, "waiting-peak", &kept.join(";"));
            changed = true;
        }
    }
    (bytes, changed)
}

pub(crate) fn progress_set(state: &SessionState, key: &str, value: &str) -> io::Result<()> {
    fs::create_dir_all(&state.dir)?;
    let path = progress_path(state);
    let _lock = session_state::lock_write_path(&path)?;
    let bytes = fs::read(&path).unwrap_or_default();
    let out = progress_set_in(&bytes, key, value);
    let tmp = state.dir.join("engine.loop-tmp");
    fs::write(&tmp, out)?;
    fs::rename(&tmp, &path)
}

pub(crate) fn role_round(issue: &Issue, role_key: &str) -> String {
    match role_key {
        "dev" => format!("{:02}", issue.rounds + 1),
        _ => format!("{:02}", issue.rounds),
    }
}

fn peak_wait_markers(state: &SessionState) -> Vec<String> {
    progress_get(state, "waiting-peak")
        .unwrap_or_default()
        .split(';')
        .filter(|marker| !marker.is_empty())
        .map(str::to_string)
        .collect()
}

pub(crate) struct PeakWait {
    pub(crate) agent: String,
    pub(crate) time: String,
}

fn extra_report_valid(issue: &Issue, key: &str) -> bool {
    let n = key.strip_prefix("audit-").unwrap_or_default();
    let path = issue.path(&format!(
        "review/{}/audit-{n}.md",
        status::round_name(issue.rounds)
    ));
    path.is_file()
        && !matches!(
            issue::verdict(&path).as_str(),
            "in progress" | "missing Verdict section" | "unrecognized verdict"
        )
}

pub(crate) fn pending_extra_roles(issue: &Issue, state: &SessionState) -> Vec<String> {
    let table = state.table_bytes();
    extra_role_keys(&table)
        .into_iter()
        .filter(|key| !extra_report_valid(issue, key))
        .collect()
}

fn preparation_role_needed(issue: &Issue, state: &SessionState, role_key: &str) -> bool {
    let Some(prepared) = status::preparation_note(&issue.notes) else {
        return false;
    };
    let designer_next = status::preparation_choice(&prepared, "designer") == "needed"
        && issue::role_note("designer", &issue.notes).is_none();
    match role_key {
        "designer" => designer_next,
        "architect" => {
            !designer_next
                && status::preparation_choice(&prepared, "architect") == "needed"
                && issue::role_note("architect", &issue.notes).is_none()
        }
        "contract-audit" => !designer_next && driver::contract_audit_is_next(issue, state),
        _ => false,
    }
}

fn peak_wait_role_needed(
    issue: &Issue,
    state: &SessionState,
    loop_name: &[u8],
    role_key: &str,
) -> bool {
    let kind = status::next_step_kind(issue, loop_name);
    let choice = status::preparation_note(&issue.notes);
    let choice = choice.as_deref().and_then(status::prepared_auditors);
    match role_key {
        "dev" => kind == status::NextStep::Dev,
        "designer" => {
            kind == status::NextStep::Design
                || (kind == status::NextStep::Dev
                    && preparation_role_needed(issue, state, role_key))
        }
        "architect" => {
            kind == status::NextStep::Arch
                || (kind == status::NextStep::Dev
                    && preparation_role_needed(issue, state, role_key))
        }
        "contract-audit" => {
            kind == status::NextStep::ContractAudit
                || (kind == status::NextStep::Dev
                    && preparation_role_needed(issue, state, role_key))
        }
        "closer" => matches!(kind, status::NextStep::Close | status::NextStep::Finish),
        "lead" => {
            kind == status::NextStep::Lead
                && (choice != Some("extra") || pending_extra_roles(issue, state).is_empty())
        }
        key if key.starts_with("audit-") => {
            kind == status::NextStep::Lead
                && choice == Some("extra")
                && pending_extra_roles(issue, state)
                    .iter()
                    .any(|item| item == key)
        }
        _ => false,
    }
}

fn peak_wait_needed(
    issue: &Issue,
    state: &SessionState,
    loop_name: &[u8],
    marker: &str,
) -> Option<PeakWait> {
    let mut parts = marker.split('|');
    let role = parts.next()?;
    let round = parts.next()?;
    let agent = parts.next()?.to_string();
    let time = parts.next()?.to_string();
    if parts.next().is_some()
        || round != role_round(issue, role)
        || !peak_wait_role_needed(issue, state, loop_name, role)
    {
        return None;
    }
    Some(PeakWait { agent, time })
}

pub(crate) fn peak_wait_active(
    issue: &Issue,
    state: &SessionState,
    loop_name: &[u8],
) -> Vec<PeakWait> {
    let now = billet::clock::stamp_minute_from_unix(billet::clock::unix_now());
    peak_wait_markers(state)
        .into_iter()
        .filter_map(|marker| peak_wait_needed(issue, state, loop_name, &marker))
        .filter(|wait| wait.time > now)
        .collect()
}

pub(crate) fn peak_wait_pending(issue: &Issue, state: &SessionState, loop_name: &[u8]) -> bool {
    peak_wait_markers(state)
        .into_iter()
        .any(|marker| peak_wait_needed(issue, state, loop_name, &marker).is_some())
}

pub(crate) fn peak_wait_has(state: &SessionState, marker: &str) -> bool {
    peak_wait_markers(state).iter().any(|item| item == marker)
}

pub(crate) fn peak_wait_add(state: &SessionState, marker: &str) -> io::Result<()> {
    let mut markers = peak_wait_markers(state);
    if markers.iter().any(|item| item == marker) {
        return Ok(());
    }
    let mut parts = marker.split('|');
    let prefix = format!(
        "{}|{}|",
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default()
    );
    markers.retain(|item| !item.starts_with(&prefix));
    markers.push(marker.to_string());
    progress_set(state, "waiting-peak", &markers.join(";"))
}

pub(crate) fn peak_wait_clear_role(state: &SessionState, role_key: &str) -> io::Result<()> {
    let mut markers = peak_wait_markers(state);
    let before = markers.len();
    markers.retain(|marker| marker.split('|').next() != Some(role_key));
    if markers.len() == before {
        return Ok(());
    }
    progress_set(state, "waiting-peak", &markers.join(";"))
}

pub(crate) fn peak_wait_clear(state: &SessionState) -> io::Result<()> {
    progress_set(state, "waiting-peak", "")
}

#[derive(Clone, Debug)]
pub(crate) struct Stop {
    pub kind: String,
    pub detail: String,
    pub round: String,
    pub lines: Vec<String>,
    pub answers: Vec<String>,
    pub commands: Vec<String>,
    pub next: String,
    pub question: Option<String>,
    pub role: Option<String>,
    pub occurrence: String,
}

impl Stop {
    pub(crate) fn is_question(&self) -> bool {
        self.kind.starts_with("question of the ")
    }

    pub(crate) fn short_kind(&self) -> String {
        if self.is_question() {
            "question".to_string()
        } else {
            self.kind.clone()
        }
    }

    pub(crate) fn question_role(&self) -> &str {
        self.kind
            .strip_prefix("question of the ")
            .unwrap_or_default()
    }

    fn to_value(&self) -> Value {
        json!({
            "kind": self.kind,
            "detail": self.detail,
            "round": self.round,
            "lines": self.lines,
            "answers": self.answers,
            "commands": self.commands,
            "next": self.next,
            "question": self.question,
            "role": self.role,
            "occurrence": self.occurrence,
        })
    }

    fn from_value(value: &Value) -> Option<Stop> {
        let strings = |key: &str| -> Vec<String> {
            value
                .get(key)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().unwrap_or_default().to_string())
                        .collect()
                })
                .unwrap_or_default()
        };
        let str_field = |key: &str| -> String {
            value
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let kind = str_field("kind");
        if kind.is_empty() {
            return None;
        }
        let mut stop = Stop {
            kind,
            detail: str_field("detail"),
            round: str_field("round"),
            lines: strings("lines"),
            answers: strings("answers"),
            commands: strings("commands"),
            next: str_field("next"),
            question: value
                .get("question")
                .and_then(Value::as_str)
                .map(str::to_string),
            role: value
                .get("role")
                .and_then(Value::as_str)
                .map(str::to_string),
            occurrence: str_field("occurrence"),
        };
        stop.add_changes_needed_accept();
        Some(stop)
    }

    fn add_changes_needed_accept(&mut self) {
        if self.kind != "changes needed" {
            return;
        }
        let expected = self.commands.iter().find_map(|command| {
            let (prefix, rest) = command.rsplit_once(" answer ")?;
            let id = rest
                .strip_suffix(" rework --reason TEXT")
                .or_else(|| rest.strip_suffix(" stop --reason TEXT"))?;
            Some(format!("{prefix} accept {id} --reason TEXT"))
        });
        let accept = match expected {
            Some(accept) if self.commands.iter().any(|item| item == &accept) => accept,
            Some(accept) => {
                self.commands.insert(0, accept.clone());
                accept
            }
            None => return,
        };
        if !self.next.split(", or ").any(|part| part == accept) {
            self.next = self.commands.join(", or ");
        }
    }
}

pub(crate) fn read_stop(state: &SessionState) -> Option<Stop> {
    let bytes = fs::read(stop_path(state)).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    Stop::from_value(&value)
}

fn changes_needed_round_accepted(issue: &Issue) -> bool {
    issue.rounds > issue.reopen_rounds && {
        let decision = issue.path(&format!(
            "review/{}/decision.md",
            status::round_name(issue.rounds)
        ));
        decision.is_file() && issue::verdict(&decision) == "accepted"
    }
}

pub(crate) fn stale_changes_needed_stop(issue: &Issue, stop: &Stop) -> bool {
    stop.kind == "changes needed"
        && stop.round == format!("{:02}", issue.rounds)
        && changes_needed_round_accepted(issue)
}

pub(crate) fn active_stop(issue: &Issue, state: &SessionState) -> Option<Stop> {
    read_stop(state).filter(|stop| !stale_changes_needed_stop(issue, stop))
}

pub(crate) fn open_changes_needed_stop(issue: &Issue, state: &SessionState) -> bool {
    active_stop(issue, state).is_some_and(|stop| {
        stop.kind == "changes needed"
            && stop.round == format!("{:02}", issue.rounds)
            && stop.role.is_none()
    })
}

static STOP_OCCURRENCE: AtomicU64 = AtomicU64::new(0);

fn new_stop_occurrence() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let seq = STOP_OCCURRENCE.fetch_add(1, Ordering::Relaxed);
    format!("{}-{nanos}-{seq}", std::process::id())
}

pub(crate) fn write_stop(state: &SessionState, stop: &mut Stop) -> io::Result<()> {
    fs::create_dir_all(&state.dir)?;
    stop.occurrence = new_stop_occurrence();
    let tmp = state.dir.join("stop.loop-tmp");
    let bytes = serde_json::to_vec(&stop.to_value()).map_err(io::Error::other)?;
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, stop_path(state))?;
    let _ = fs::remove_file(stop_event_path(state));
    Ok(())
}

pub(crate) fn settled_stop(state: &SessionState) -> io::Result<Option<Stop>> {
    if read_stop(state).is_none() {
        return Ok(None);
    }
    let _lock = IssueLock::new(state)?;
    Ok(read_stop(state))
}

pub(crate) fn clear_stop(state: &SessionState) {
    let _ = fs::remove_file(stop_path(state));
    let _ = fs::remove_file(stop_event_path(state));
}

#[derive(Clone, Debug)]
pub(crate) struct StopRef {
    pub(crate) occurrence: String,
    pub(crate) id: String,
}

fn read_shown(path: &Path) -> Vec<String> {
    fs::read(path)
        .map(|bytes| {
            text::lines(&bytes)
                .map(|line| String::from_utf8_lossy(line).into_owned())
                .filter(|line| !line.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn record_shown_at(path: &Path, guard_path: &Path, stops: &[StopRef]) -> Option<String> {
    if stops.is_empty() {
        return None;
    }
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(guard_path)
        .ok();
    if let Some(file) = &guard {
        let _ = file.lock();
    }
    let mut known = read_shown(path);
    let mut first_new = None;
    let mut changed = false;
    for stop in stops {
        if stop.occurrence.is_empty() || known.iter().any(|item| item == &stop.occurrence) {
            continue;
        }
        known.push(stop.occurrence.clone());
        changed = true;
        if first_new.is_none() {
            first_new = Some(if stop.id.is_empty() {
                "blt-loop".to_string()
            } else {
                stop.id.clone()
            });
        }
    }
    if changed {
        let tmp = path.with_extension("loop-tmp");
        let mut content = Vec::new();
        for occurrence in &known {
            content.extend_from_slice(occurrence.as_bytes());
            content.push(b'\n');
        }
        if fs::write(&tmp, &content).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
    first_new
}

pub(crate) fn record_shown(events: &Path, stops: &[StopRef]) -> Option<String> {
    let dir = events.parent().unwrap_or_else(|| Path::new("."));
    let path = dir.join("stop-shown");
    let guard_path = cruise_events_paths(events)
        .map(|paths| paths.stop_shown_guard)
        .unwrap_or_else(|| path.with_extension("guard"));
    record_shown_at(&path, &guard_path, stops)
}

pub(crate) fn record_shown_aside(shown: &Path, guard: &Path, stops: &[StopRef]) -> Option<String> {
    record_shown_at(shown, guard, stops)
}

fn read_stop_marker(state: &SessionState) -> Option<(String, u64, u64)> {
    let bytes = fs::read(stop_event_path(state)).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let occurrence = value.get("occurrence")?.as_str()?.to_string();
    let start = value.get("start")?.as_u64()?;
    let end = value.get("end")?.as_u64()?;
    Some((occurrence, start, end))
}

fn write_stop_marker(state: &SessionState, stop: &Stop, start: u64, end: u64) -> io::Result<()> {
    fs::create_dir_all(&state.dir)?;
    let value = json!({"occurrence": stop.occurrence, "start": start, "end": end});
    let tmp = state.dir.join("stop-event.loop-tmp");
    fs::write(&tmp, serde_json::to_vec(&value).map_err(io::Error::other)?)?;
    fs::rename(&tmp, stop_event_path(state))
}

pub(crate) fn stop_block_announced(
    state: &SessionState,
    stop: &Stop,
    events: &Path,
    block: &[u8],
) -> bool {
    if stop.occurrence.is_empty() || block.is_empty() {
        return false;
    }
    let Some((occurrence, start, end)) = read_stop_marker(state) else {
        return false;
    };
    if occurrence != stop.occurrence || end < start {
        return false;
    }
    let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
        return false;
    };
    if end - start != block.len() {
        return false;
    }
    let Ok(bytes) = fs::read(events) else {
        return false;
    };
    end <= bytes.len() && &bytes[start..end] == block
}

const STOP_MARK_PREFIX: &[u8] = b"# blt-loop stop ";

fn stop_marks(raw: &[u8]) -> Vec<StopRef> {
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in text::lines(raw) {
        if let Some(rest) = line.strip_prefix(STOP_MARK_PREFIX) {
            pending = Some(String::from_utf8_lossy(rest).trim().to_string());
            continue;
        }
        let Some(occurrence) = pending.take() else {
            continue;
        };
        if occurrence.is_empty() {
            continue;
        }
        let Some(rest) = line.strip_prefix(b"Stop: ") else {
            continue;
        };
        let id = rest
            .split(|byte| *byte == b' ')
            .next()
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
            .unwrap_or_default();
        out.push(StopRef { occurrence, id });
    }
    out
}

fn stop_mark_line(stop: &Stop) -> Vec<u8> {
    let mut line = Vec::with_capacity(STOP_MARK_PREFIX.len() + stop.occurrence.len() + 1);
    line.extend_from_slice(STOP_MARK_PREFIX);
    line.extend_from_slice(stop.occurrence.as_bytes());
    line.push(b'\n');
    line
}

fn find_stop_block(events: &Path, stop: &Stop, block: &[u8]) -> Option<u64> {
    if stop.occurrence.is_empty() {
        return None;
    }
    let bytes = fs::read(events).ok()?;
    let mark = stop_mark_line(stop);
    let mut from = 0;
    while from < bytes.len() {
        let rel = bytes[from..]
            .windows(mark.len())
            .position(|window| window == mark.as_slice())?;
        let index = from + rel;
        let line_start = index == 0 || bytes[index - 1] == b'\n';
        let block_start = index + mark.len();
        let block_end = block_start.checked_add(block.len())?;
        if line_start && block_end <= bytes.len() && &bytes[block_start..block_end] == block {
            return Some(block_start as u64);
        }
        from = index + 1;
    }
    None
}

fn strip_stop_marks(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|b| *b == b'\n')
            .map_or(rest.len(), |index| index + 1);
        let line = &rest[..end];
        if !line.starts_with(STOP_MARK_PREFIX) {
            out.extend_from_slice(line);
        }
        rest = &rest[end..];
    }
    out
}

pub(crate) fn append_stop_block(
    state: &SessionState,
    events: &Path,
    id: &str,
    stop: &Stop,
) -> io::Result<()> {
    let block = render_stop_block(id, stop);
    if stop.occurrence.is_empty() || block.is_empty() {
        return Ok(());
    }
    if stop_block_announced(state, stop, events, &block) {
        return Ok(());
    }
    if let Some(start) = find_stop_block(events, stop, &block) {
        write_stop_marker(state, stop, start, start + block.len() as u64)?;
        return Ok(());
    }
    let mark = stop_mark_line(stop);
    let mut record = Vec::with_capacity(mark.len() + block.len());
    record.extend_from_slice(&mark);
    record.extend_from_slice(&block);
    let current = fs::metadata(events).map(|meta| meta.len()).unwrap_or(0);
    let start = current + mark.len() as u64;
    write_stop_marker(state, stop, start, start + block.len() as u64)?;
    append_events(events, &record)
}

#[derive(Clone, Debug)]
pub(crate) struct AnswerFile {
    pub answer: String,
    pub reason: String,
    pub keys: Vec<(String, String)>,
    pub stop_kind: String,
    pub stop_round: String,
    pub stop_role: Option<String>,
}

pub(crate) fn read_answer(state: &SessionState) -> Option<AnswerFile> {
    let bytes = fs::read(answer_path(state)).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let answer = value.get("answer")?.as_str()?.to_string();
    let reason = value
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let str_field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let keys = value
        .get("keys")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                .collect()
        })
        .unwrap_or_default();
    Some(AnswerFile {
        answer,
        reason,
        keys,
        stop_kind: str_field("stop_kind"),
        stop_round: str_field("stop_round"),
        stop_role: value
            .get("stop_role")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

pub(crate) fn write_answer(state: &SessionState, answer: &AnswerFile) -> io::Result<()> {
    fs::create_dir_all(&state.dir)?;
    let keys: serde_json::Map<String, Value> = answer
        .keys
        .iter()
        .map(|(k, v)| (k.clone(), Value::String(v.clone())))
        .collect();
    let value = json!({
        "answer": answer.answer,
        "reason": answer.reason,
        "keys": Value::Object(keys),
        "stop_kind": answer.stop_kind,
        "stop_round": answer.stop_round,
        "stop_role": answer.stop_role,
    });
    let tmp = state.dir.join("answer.loop-tmp");
    fs::write(&tmp, serde_json::to_vec(&value).map_err(io::Error::other)?)?;
    fs::rename(&tmp, answer_path(state))
}

pub(crate) fn clear_answer(state: &SessionState) {
    let _ = fs::remove_file(answer_path(state));
}

pub(crate) fn answer_for_changes_needed_stop(issue: &Issue, answer: &AnswerFile) -> bool {
    matches!(answer.answer.as_str(), "rework" | "stop")
        && answer.stop_kind == "changes needed"
        && answer.stop_round == format!("{:02}", issue.rounds)
        && answer.stop_role.is_none()
}

pub(crate) fn obsolete_changes_needed_answer(issue: &Issue, answer: &AnswerFile) -> bool {
    answer_for_changes_needed_stop(issue, answer) && changes_needed_round_accepted(issue)
}

const CHANGES_NEEDED_REWORK_KEY: &str = "changes-needed-rework";

fn changes_needed_rework_token(state: &SessionState, round: &str) -> String {
    let run_id = state.run_value("run-id").unwrap_or_default();
    format!("{run_id}|{round}")
}

pub(crate) fn record_changes_needed_rework(state: &SessionState, round: &str) -> io::Result<()> {
    progress_set(
        state,
        CHANGES_NEEDED_REWORK_KEY,
        &changes_needed_rework_token(state, round),
    )
}

pub(crate) fn changes_needed_rework_taken(issue: &Issue, state: &SessionState) -> bool {
    if state.run_kind() != "cruise" {
        return false;
    }
    let expected = changes_needed_rework_token(state, &format!("{:02}", issue.rounds));
    progress_get(state, CHANGES_NEEDED_REWORK_KEY).as_deref() == Some(expected.as_str())
}

pub(crate) fn render_stop_block(id: &str, stop: &Stop) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(format!("Stop: {id} round {}: {}", stop.round, stop.kind).as_bytes());
    if !stop.detail.is_empty() {
        out.extend_from_slice(b": ");
        out.extend_from_slice(stop.detail.as_bytes());
    }
    out.push(b'\n');
    for line in &stop.lines {
        out.extend_from_slice(b"  ");
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    for (index, command) in stop.commands.iter().enumerate() {
        if index == 0 {
            out.extend_from_slice(b"  Answer:   ");
        } else {
            out.extend_from_slice(b"            ");
        }
        out.extend_from_slice(command.as_bytes());
        out.push(b'\n');
    }
    out
}

pub(crate) fn stop_next_line(stop: &Stop) -> Vec<u8> {
    let mut out = b"Next: ".to_vec();
    out.extend_from_slice(stop.next.as_bytes());
    out.push(b'\n');
    out
}

pub(crate) fn loop_command_owned(issue: &Issue, loop_name: &[u8]) -> String {
    String::from_utf8_lossy(&issue::loop_command(issue, loop_name)).into_owned()
}

pub(crate) fn answer_stop(
    issue: &Issue,
    loop_name: &[u8],
    kind: &str,
    detail: &str,
    round: &str,
    lines: Vec<String>,
    answers: &[&str],
) -> Stop {
    let loop_cmd = loop_command_owned(issue, loop_name);
    let mut commands: Vec<String> = Vec::new();
    if kind == "changes needed" {
        commands.push(format!("{loop_cmd} accept {} --reason TEXT", issue.id));
    }
    commands.extend(answers.iter().map(|answer| match (kind, *answer) {
        ("preparation", "prepare") => format!(
            "{loop_cmd} answer {} prepare designer=needed|no|done architect=needed|no|done contract-audit=needed|no|done auditors=lead|extra --reason TEXT",
            issue.id
        ),
        ("auditors", "prepare") => format!(
            "{loop_cmd} answer {} prepare auditors=lead|extra --reason TEXT",
            issue.id
        ),
        _ => format!("{loop_cmd} answer {} {answer} --reason TEXT", issue.id),
    }));
    let next = commands.join(", or ");
    Stop {
        kind: kind.to_string(),
        detail: detail.to_string(),
        round: round.to_string(),
        lines,
        answers: answers.iter().map(|a| (*a).to_string()).collect(),
        commands,
        next,
        question: None,
        role: None,
        occurrence: String::new(),
    }
}

pub(crate) fn question_stop(
    issue: &Issue,
    loop_name: &[u8],
    role: &str,
    round: &str,
    question: &str,
) -> Stop {
    let loop_cmd = loop_command_owned(issue, loop_name);
    let command = format!(
        "{loop_cmd} session answer {} {question} (answer text on standard input)",
        issue.id
    );
    Stop {
        kind: format!("question of the {role}"),
        detail: String::new(),
        round: round.to_string(),
        lines: vec![format!("Question: {question}")],
        answers: Vec::new(),
        commands: vec![command.clone()],
        next: command,
        question: Some(question.to_string()),
        role: None,
        occurrence: String::new(),
    }
}

pub(crate) fn bytes_contain(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn cruise_events_paths(path: &Path) -> Option<CruisePaths> {
    if path.file_name() != Some(OsStr::new("events")) {
        return None;
    }
    let dir = path.parent()?;
    if dir.file_name() != Some(OsStr::new("cruise")) {
        return None;
    }
    Some(CruisePaths::from_dir(dir.to_path_buf()))
}

fn events_guard_path(path: &Path) -> PathBuf {
    cruise_events_paths(path)
        .map(|paths| paths.events_guard)
        .unwrap_or_else(|| path.with_extension("guard"))
}

pub(crate) fn append_events(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let _guard = open_file_guard(&events_guard_path(path))?;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(bytes)?;
    file.flush()
}

fn bytes_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn read_offset(path: &Path) -> (u64, Option<u64>) {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = text.lines();
    let offset = lines
        .next()
        .and_then(|line| line.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let hash = lines
        .next()
        .and_then(|line| line.trim().parse::<u64>().ok());
    (offset, hash)
}

fn write_offset(path: &Path, offset: u64, hash: u64) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("loop-tmp");
    fs::write(&tmp, format!("{offset}\n{hash}\n"))?;
    fs::rename(&tmp, path)
}

fn new_slice(bytes: &[u8], offset: u64, hash: Option<u64>) -> &[u8] {
    let start = usize::try_from(offset).unwrap_or(usize::MAX);
    if start > bytes.len()
        || hash.is_some_and(|hash| hash != bytes_hash(&bytes[..start.min(bytes.len())]))
    {
        return bytes;
    }
    if start == bytes.len() {
        return &[];
    }
    &bytes[start..]
}

fn new_events(bytes: &[u8], offset: u64, hash: Option<u64>) -> Vec<u8> {
    strip_stop_marks(new_slice(bytes, offset, hash))
}

fn open_file_guard(guard_path: &Path) -> io::Result<File> {
    if let Some(parent) = guard_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(guard_path)?;
    guard.lock()?;
    Ok(guard)
}

fn read_events_file(path: &Path, missing_empty: bool) -> io::Result<Vec<u8>> {
    match fs::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(error) if missing_empty && error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("cannot read {}: {error}", path.display()),
        )),
    }
}

fn peek_new_events_at(
    path: &Path,
    offset_path: &Path,
    guard_path: &Path,
) -> io::Result<(Vec<u8>, u64)> {
    let _guard = open_file_guard(guard_path)?;
    let (offset, hash) = read_offset(offset_path);
    let bytes = read_events_file(path, true)?;
    let new = new_events(&bytes, offset, hash);
    Ok((new, bytes.len() as u64))
}

pub(crate) fn peek_new_events(path: &Path, offset_path: &Path) -> io::Result<(Vec<u8>, u64)> {
    peek_new_events_at(path, offset_path, &path.with_extension("guard"))
}

#[derive(Default)]
pub(crate) struct NewEvents {
    pub(crate) text: Vec<u8>,
    pub(crate) stops: Vec<StopRef>,
}

fn consume_events_at(
    path: &Path,
    offset_path: &Path,
    guard_path: &Path,
    missing_empty: bool,
    save_offset: bool,
) -> io::Result<NewEvents> {
    let _guard = open_file_guard(guard_path)?;
    let (offset, hash) = read_offset(offset_path);
    let bytes = read_events_file(path, missing_empty)?;
    let raw = new_slice(&bytes, offset, hash);
    let new = NewEvents {
        text: strip_stop_marks(raw),
        stops: stop_marks(raw),
    };
    if save_offset {
        write_offset(offset_path, bytes.len() as u64, bytes_hash(&bytes))?;
    }
    Ok(new)
}

pub(crate) fn consume_events(path: &Path, offset_path: &Path) -> io::Result<NewEvents> {
    consume_events_at(path, offset_path, &path.with_extension("guard"), true, true)
}

fn consume_events_strict(path: &Path, offset_path: &Path) -> io::Result<NewEvents> {
    consume_events_at(
        path,
        offset_path,
        &path.with_extension("guard"),
        false,
        false,
    )
}

pub(crate) struct CruiseEnd {
    read_guard: Option<File>,
    end_guard: Option<File>,
    event_guard: Option<File>,
    paths: CruisePaths,
    offset_path: PathBuf,
    run_id: Option<String>,
    pub(crate) taken: bool,
    pub(crate) batch: NewEvents,
    offset: u64,
    hash: u64,
}

impl CruiseEnd {
    pub(crate) fn take_batch(&mut self) -> NewEvents {
        std::mem::take(&mut self.batch)
    }

    pub(crate) fn run_id(&self) -> Option<&str> {
        self.run_id.as_deref()
    }

    pub(crate) fn release_events(&mut self) {
        drop(self.event_guard.take());
    }
}

pub(crate) fn pause_at_gate(name: &str) {
    let Some(dir) = env::var_os(name).map(PathBuf::from) else {
        return;
    };
    let _ = fs::write(dir.join("ready"), b"1\n");
    let started = std::time::Instant::now();
    while !dir.join("open").is_file() && started.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn pause_before_end_lock() {
    pause_at_gate("BLT_LOOP_TEST_END_GATE");
}

pub(crate) fn pause_before_finish_check() {
    pause_at_gate("BLT_LOOP_TEST_FINISH_GATE");
}

fn cruise_end_locked(
    paths: &CruisePaths,
    offset_path: &Path,
    end_guard: File,
    read_guard: Option<File>,
) -> io::Result<CruiseEnd> {
    let run_id = read_run_id(paths);
    if !paths.end.is_file() {
        return Ok(CruiseEnd {
            read_guard,
            end_guard: Some(end_guard),
            event_guard: None,
            paths: paths.clone(),
            offset_path: offset_path.to_path_buf(),
            run_id,
            taken: false,
            batch: NewEvents::default(),
            offset: 0,
            hash: 0,
        });
    }
    let event_guard = open_file_guard(&paths.events_guard)?;
    let (offset, hash) = read_offset(offset_path);
    let bytes = read_events_file(&paths.events, false)?;
    let raw = new_slice(&bytes, offset, hash);
    let batch = NewEvents {
        text: strip_stop_marks(raw),
        stops: stop_marks(raw),
    };
    let offset = bytes.len() as u64;
    let hash = bytes_hash(&bytes);
    Ok(CruiseEnd {
        read_guard,
        end_guard: Some(end_guard),
        event_guard: Some(event_guard),
        paths: paths.clone(),
        offset_path: offset_path.to_path_buf(),
        run_id,
        taken: true,
        batch,
        offset,
        hash,
    })
}

pub(crate) fn lock_cruise_end_for_replace(paths: &CruisePaths) -> io::Result<(File, File)> {
    pause_before_end_lock();
    let read_guard = open_file_guard(&paths.read_guard)?;
    let end_guard = lock_cruise_end(paths)?;
    Ok((read_guard, end_guard))
}

pub(crate) fn cruise_end_with_lock(
    paths: &CruisePaths,
    offset_path: &Path,
    end_guard: File,
) -> io::Result<CruiseEnd> {
    cruise_end_locked(paths, offset_path, end_guard, None)
}

pub(crate) fn take_cruise_end(
    paths: &CruisePaths,
    run_id: Option<&str>,
    offset_path: &Path,
) -> io::Result<CruiseEnd> {
    pause_before_end_lock();
    let read_guard = open_file_guard(&paths.read_guard)?;
    let Some(end_guard) = lock_run(paths, run_id)?.filter(|_| paths.end.is_file()) else {
        return Ok(CruiseEnd {
            read_guard: None,
            end_guard: None,
            event_guard: None,
            paths: paths.clone(),
            offset_path: offset_path.to_path_buf(),
            run_id: run_id.map(str::to_string),
            taken: false,
            batch: NewEvents::default(),
            offset: 0,
            hash: 0,
        });
    };
    cruise_end_locked(paths, offset_path, end_guard, Some(read_guard))
}

pub(crate) fn write_cruise_end_output(output: &[u8]) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    stdout.write_all(output)?;
    stdout.flush()
}

pub(crate) fn finish_cruise_end(
    end: CruiseEnd,
    output: &[u8],
    shown: &[StopRef],
) -> io::Result<Option<String>> {
    if !end.taken {
        return Ok(None);
    }
    write_cruise_end_output(output)?;
    write_offset(&end.offset_path, end.offset, end.hash)?;
    let new_stop = record_shown(&end.paths.events, shown);
    let _ = fs::remove_dir_all(&end.paths.dir);
    drop(end.event_guard);
    drop(end.end_guard);
    drop(end.read_guard);
    Ok(new_stop)
}

pub(crate) fn write_note(issue: &Issue, by: &str, note: &str) -> io::Result<()> {
    let mut cmd = issue::command("blt", &issue.root)?;
    cmd.args([
        OsStr::new("note"),
        OsStr::new(&issue.id),
        OsStr::new("--by"),
        OsStr::new(by),
        OsStr::new(note),
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::piped());
    if let Some(dir) = &issue.blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    let out = cmd.output()?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let line = stderr
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("blt note failed");
        let cause = line.strip_prefix("blt: ").unwrap_or(line);
        Err(io::Error::other(cause.to_string()))
    }
}

pub(crate) fn role_label(role_key: &str) -> &str {
    match role_key {
        "contract-audit" => "contract-auditor",
        other => other,
    }
}

pub(crate) fn table_settings(table: &[u8], key: &str) -> Vec<Setting> {
    let mut out = Vec::new();
    for line in text::lines(session_state::role_table_part(table)) {
        let mut fields = line.split(|b| *b == b'\t');
        if fields.next() != Some(key.as_bytes()) {
            continue;
        }
        let agent = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
        let model = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
        let effort = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
        let peak = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
        out.push(Setting {
            agent,
            model,
            effort,
            peak: if peak.is_empty() {
                None
            } else {
                crate::peak::Peak::parse(&peak)
            },
        });
    }
    out
}

fn format_agent(setting: &Setting) -> String {
    match (setting.model.is_empty(), setting.effort.is_empty()) {
        (true, true) => setting.agent.clone(),
        (false, true) => format!("{} ({})", setting.agent, setting.model),
        (true, false) => format!("{} ({})", setting.agent, setting.effort),
        (false, false) => format!("{} ({}, {})", setting.agent, setting.model, setting.effort),
    }
}

pub(crate) fn preparation_role_lines(table: &[u8]) -> Vec<String> {
    [
        ("designer", "designer"),
        ("architect", "architect"),
        ("contract audit", "lead"),
        ("dev", "dev"),
        ("gate", "gate"),
        ("lead", "lead"),
        ("closer", "closer"),
    ]
    .into_iter()
    .map(|(role, key)| {
        let agents: Vec<String> = table_settings(table, key)
            .into_iter()
            .map(|setting| format_agent(&setting))
            .collect();
        if agents.is_empty() {
            format!("Agents for {role}: no agent")
        } else {
            format!("Agents for {role}: {}", agents.join(", "))
        }
    })
    .collect()
}

pub(crate) fn refreshed_preparation_stop_bytes(
    state: &SessionState,
    table: &[u8],
) -> io::Result<Option<Vec<u8>>> {
    if answer_path(state).is_file() {
        return Ok(None);
    }
    let Some(mut stop) = read_stop(state) else {
        return Ok(None);
    };
    if stop.kind != "preparation" {
        return Ok(None);
    }
    let mut lines: Vec<String> = stop
        .lines
        .iter()
        .filter(|line| !line.starts_with("Agents for "))
        .cloned()
        .collect();
    lines.extend(preparation_role_lines(table));
    if lines == stop.lines {
        return Ok(None);
    }
    stop.lines = lines;
    stop.occurrence = new_stop_occurrence();
    serde_json::to_vec(&stop.to_value())
        .map(Some)
        .map_err(io::Error::other)
}

pub(crate) fn extra_role_keys(table: &[u8]) -> Vec<String> {
    let mut keys: Vec<(u64, String)> = Vec::new();
    for line in text::lines(session_state::role_table_part(table)) {
        let role = String::from_utf8_lossy(line.split(|b| *b == b'\t').next().unwrap_or_default())
            .into_owned();
        if let Some(rest) = role.strip_prefix("audit-")
            && let Ok(n) = rest.parse::<u64>()
            && !keys.iter().any(|(_, existing)| existing == &role)
        {
            keys.push((n, role));
        }
    }
    keys.sort();
    keys.into_iter().map(|(_, key)| key).collect()
}

const ISSUE_RUN_FILES: [&str; 14] = [
    "stop",
    "stop-event",
    "answer",
    "engine",
    "events",
    "events.offset",
    "events.guard",
    "end",
    "driver.pid",
    "driver.lock",
    "dev-prepare.lock",
    "reported",
    "statsline",
    "stopped",
];

pub(crate) fn issue_run_paths(state: &SessionState) -> Vec<PathBuf> {
    let mut paths = vec![state.dir.join("sessions")];
    paths.extend(ISSUE_RUN_FILES.iter().map(|name| state.dir.join(name)));
    paths
}

pub(crate) fn issue_state_bytes(
    issue: &Issue,
    kind: &str,
    table: &[u8],
    roles: &session::Roles,
    limit: &str,
    started: &str,
    run_id: Option<&str>,
) -> Vec<u8> {
    let mut settings = Vec::new();
    session_state::put_setting(&mut settings, "state", "running");
    session_state::put_setting(&mut settings, "kind", kind);
    session_state::put_setting(&mut settings, "engine", "1");
    session_state::put_setting(&mut settings, "profile", &roles.chosen);
    session_state::put_setting(&mut settings, "why", &roles.why);
    if roles.profile_local {
        session_state::put_setting(&mut settings, "profile_local", "1");
    }
    if let Some(encoded) = roles.sources.encode(roles.profile_local) {
        session_state::put_setting(&mut settings, "sources", &encoded);
    }
    session_state::put_setting(&mut settings, "file", &String::from_utf8_lossy(&roles.file));
    session_state::put_setting(&mut settings, "limit", limit);
    session_state::put_setting(&mut settings, "base", &issue.rounds.to_string());
    session_state::put_setting(&mut settings, "audits", limit);
    session_state::put_setting(&mut settings, "started", started);
    if let Some(run_id) = run_id {
        session_state::put_setting(&mut settings, "run-id", run_id);
    }
    if let Some(sessions) = &roles.sessions {
        session_state::put_setting(&mut settings, "sessions", sessions);
    }
    session_state::build_combined(table, &settings)
}

pub(crate) fn settings_bytes(settings: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (key, value) in settings {
        out.extend_from_slice(key.as_bytes());
        out.push(b'=');
        out.extend_from_slice(value.as_bytes());
        out.push(b'\n');
    }
    out
}

pub(crate) fn pause_before_take(events: &Path) {
    let Some(dir) = env::var_os("BLT_LOOP_TEST_CLOSE_GATE").map(PathBuf::from) else {
        return;
    };
    let open = dir.join("open");
    if !dir.join("ready").is_file() || open.is_file() {
        return;
    }
    let size = || fs::metadata(events).map(|meta| meta.len()).unwrap_or(0);
    let before = size();
    let _ = fs::write(&open, b"1\n");
    let started = std::time::Instant::now();
    while size() <= before && started.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(crate) fn wait_seconds() -> u64 {
    wait_seconds_from(env::var("BLT_LOOP_WAIT").ok().as_deref())
}

fn wait_seconds_from(value: Option<&str>) -> u64 {
    value
        .and_then(|text| text.parse::<u64>().ok())
        .unwrap_or(DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT)
}

pub(crate) fn read_pid(path: &Path) -> Option<u32> {
    fs::read(path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| text.trim().parse::<u32>().ok())
}

pub(crate) fn running_pid(path: &Path) -> Option<u32> {
    let pid = read_pid(path)?;
    session_state::pid_running(pid.to_string().as_bytes()).then_some(pid)
}

fn write_own_pid(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("loop-tmp");
    fs::write(&tmp, format!("{}\n", std::process::id()))?;
    fs::rename(&tmp, path)
}

fn open_driver_lock(lock_file: &Path) -> io::Result<File> {
    if let Some(parent) = lock_file.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_file)
}

fn driver_start_needed(pid_file: &Path, end_file: &Path) -> bool {
    !end_file.is_file() && running_pid(pid_file).is_none()
}

fn start_driver_if_needed(
    args: &[OsString],
    cwd: &Path,
    pid_file: &Path,
    end_file: &Path,
    blt_dir: Option<&[u8]>,
) -> io::Result<()> {
    if !driver_start_needed(pid_file, end_file) {
        return Ok(());
    }
    let _ = fs::remove_file(pid_file);
    session::process::detach(args, cwd, pid_file, blt_dir)?;
    Ok(())
}

fn start_driver_locked(
    args: &[OsString],
    cwd: &Path,
    pid_file: &Path,
    lock_file: &Path,
    end_file: &Path,
    blt_dir: Option<&[u8]>,
) -> io::Result<()> {
    let guard = open_driver_lock(lock_file)?;
    guard.lock()?;
    start_driver_if_needed(args, cwd, pid_file, end_file, blt_dir)
}

fn internal_skip_driver() -> bool {
    env::var_os("BLT_LOOP_INTERNAL").as_deref() == Some(OsStr::new("1"))
}

pub(crate) fn ensure_work_driver(run: &Run) -> io::Result<()> {
    let state = run.state();
    if state.run_state() == "ended" || state.run_kind() == "cruise" || internal_skip_driver() {
        return Ok(());
    }
    let args = vec![
        OsString::from("_engine"),
        OsString::from("work"),
        OsString::from(&run.issue.id),
    ];
    start_driver_locked(
        &args,
        &run.issue.root,
        &work_pid_path(state),
        &work_lock_path(state),
        &work_end_path(state),
        run.issue.blt_dir.as_deref(),
    )
}

pub(crate) fn ensure_cruise_driver(
    root: &Path,
    blt_dir: Option<&[u8]>,
    run_id: Option<&str>,
) -> io::Result<bool> {
    if internal_skip_driver() {
        return Ok(true);
    }
    let paths = CruisePaths::new(root);
    let mut args = vec![OsString::from("_engine"), OsString::from("cruise")];
    args.push(OsString::from(run_id.unwrap_or("")));
    let Some(guard) = in_run(&paths, run_id, None, || open_driver_lock(&paths.lock))? else {
        return Ok(false);
    };
    guard.lock()?;
    let Some(needed) = in_run(&paths, run_id, None, || {
        let needed = driver_start_needed(&paths.pid, &paths.end);
        if needed {
            let _ = fs::remove_file(&paths.pid);
        }
        Ok(needed)
    })?
    else {
        return Ok(false);
    };
    if !needed {
        return Ok(true);
    }
    if let Err(error) = session::process::detach(&args, root, &paths.pid, blt_dir) {
        let ready = in_run(&paths, run_id, None, || {
            Ok(paths.end.is_file() || running_pid(&paths.pid).is_some())
        })?;
        return match ready {
            None => Ok(false),
            Some(true) => Ok(true),
            Some(false) => Err(error),
        };
    }
    Ok(true)
}

pub(crate) fn run_driver(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    driver::run(args, self_path)
}

pub(crate) fn driver_write_pid(path: &Path) -> io::Result<()> {
    write_own_pid(path)
}

pub(crate) fn read_settings(path: &Path) -> Vec<(String, String)> {
    let bytes = fs::read(path).unwrap_or_default();
    let mut out = Vec::new();
    for line in text::lines(&bytes) {
        if let Some(pos) = line.iter().position(|b| *b == b'=') {
            out.push((
                String::from_utf8_lossy(&line[..pos]).into_owned(),
                String::from_utf8_lossy(&line[pos + 1..]).into_owned(),
            ));
        }
    }
    out
}

pub(crate) fn setting_value(settings: &[(String, String)], key: &str) -> String {
    settings
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

fn read_ids(path: &Path) -> Vec<String> {
    let bytes = fs::read(path).unwrap_or_default();
    text::lines(&bytes)
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .filter(|id| !id.is_empty())
        .collect()
}

fn write_ids(path: &Path, ids: &[String]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let _lock = session_state::lock_write_path(path)?;
    let mut out = Vec::new();
    for id in ids {
        out.extend_from_slice(id.as_bytes());
        out.push(b'\n');
    }
    let tmp = path.with_extension("loop-tmp");
    fs::write(&tmp, out)?;
    fs::rename(&tmp, path)
}

pub(crate) fn cruise_issues_remain(
    root: &Path,
    blt_dir: Option<&[u8]>,
    paths: &CruisePaths,
    run_id: Option<&str>,
    done: &[&[u8]],
) -> bool {
    let Ok(Some(ids)) = queue_in_run(paths, run_id, None) else {
        return false;
    };
    ids.iter().any(|id| {
        !done.contains(&id.as_bytes())
            && issue::load_at(
                OsStr::new(id),
                root.to_path_buf(),
                blt_dir.map(<[u8]>::to_vec),
            )
            .ok()
            .is_some_and(|issue| {
                !matches!(
                    SessionState::new(&issue).run_state().as_str(),
                    "closed" | "stopped" | "ended"
                )
            })
    })
}

pub(crate) fn closed_ids(events: &[u8]) -> Vec<&[u8]> {
    text::lines(events)
        .filter(|line| line.ends_with(b", closed"))
        .filter_map(|line| line.strip_prefix(b"Step: closer "))
        .filter_map(|rest| rest.split(|byte| *byte == b',').next())
        .collect()
}

pub(crate) fn run_end_due(
    root: &Path,
    blt_dir: Option<&[u8]>,
    paths: &CruisePaths,
    run_id: Option<&str>,
    events: &[u8],
    own: Option<&[u8]>,
) -> bool {
    let mut done = closed_ids(events);
    done.extend(own);
    !done.is_empty() && !cruise_issues_remain(root, blt_dir, paths, run_id, &done)
}

pub(crate) fn read_queue(paths: &CruisePaths) -> Vec<String> {
    read_ids(&paths.queue)
}

pub(crate) fn read_roster(paths: &CruisePaths) -> Vec<String> {
    read_ids(&paths.roster)
}

pub(crate) fn with_queue_lock<T>(paths: &CruisePaths, f: impl FnOnce() -> T) -> io::Result<T> {
    let _guard = open_file_guard(&paths.queue_guard)?;
    Ok(f())
}

pub(crate) fn write_queue(paths: &CruisePaths, ids: &[String]) -> io::Result<()> {
    write_ids(&paths.queue, ids)
}

pub(crate) fn in_active_run(issue: &Issue, state: &SessionState) -> bool {
    if state.run_state() != "running" || state.run_value("engine").as_deref() != Some("1") {
        return false;
    }
    match state.run_kind().as_str() {
        "work" => true,
        "cruise" => in_live_cruise_run(issue, state),
        _ => false,
    }
}

pub(crate) fn in_live_cruise_run(issue: &Issue, state: &SessionState) -> bool {
    let Some(hash_dir) = state.dir.parent() else {
        return false;
    };
    let paths = CruisePaths::from_hash_dir(hash_dir);
    if !paths.dir.is_dir() {
        return false;
    }
    let run_id = state.run_value("run-id");
    in_run(&paths, run_id.as_deref(), None, || {
        if !paths.settings.is_file() || paths.end.is_file() {
            return Ok(false);
        }
        with_queue_lock(&paths, || read_queue(&paths))
            .map(|ids| ids.iter().any(|id| id == &issue.id))
    })
    .ok()
    .flatten()
    .unwrap_or(false)
}

pub(crate) fn remove_from_cruise_queue(
    root: &Path,
    id: &str,
    run_id: Option<&str>,
) -> io::Result<()> {
    let paths = CruisePaths::new(root);
    if !paths.dir.is_dir() {
        return Ok(());
    }
    in_run(&paths, run_id, None, || {
        if !paths.settings.is_file() || paths.end.is_file() {
            return Ok(());
        }
        with_queue_lock(&paths, || -> io::Result<()> {
            let mut ids = read_queue(&paths);
            if ids.iter().any(|item| item == id) {
                ids.retain(|item| item != id);
                write_queue(&paths, &ids)?;
            }
            Ok(())
        })?
    })?;
    Ok(())
}

pub(crate) struct StoppedInfo {
    pub kind: String,
    pub round: String,
    pub signer: String,
    pub answer: String,
    pub reason: String,
}

pub(crate) fn stopped_path(state: &SessionState) -> PathBuf {
    state.dir.join("stopped")
}

pub(crate) fn write_stopped(state: &SessionState, info: &StoppedInfo) -> io::Result<()> {
    fs::create_dir_all(&state.dir)?;
    let value = json!({
        "kind": info.kind,
        "round": info.round,
        "signer": info.signer,
        "answer": info.answer,
        "reason": info.reason,
    });
    let tmp = state.dir.join("stopped.loop-tmp");
    fs::write(&tmp, serde_json::to_vec(&value).map_err(io::Error::other)?)?;
    fs::rename(&tmp, stopped_path(state))
}

pub(crate) fn read_stopped(state: &SessionState) -> Option<StoppedInfo> {
    let bytes = fs::read(stopped_path(state)).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Some(StoppedInfo {
        kind: field("kind"),
        round: field("round"),
        signer: field("signer"),
        answer: field("answer"),
        reason: field("reason"),
    })
}

pub(crate) fn statsline_path(state: &SessionState) -> PathBuf {
    state.dir.join("statsline")
}

pub(crate) fn reported_path(state: &SessionState) -> PathBuf {
    state.dir.join("reported")
}

pub(crate) fn run_blt(issue: &Issue, args: &[&str]) -> io::Result<()> {
    let mut cmd = issue::command("blt", &issue.root)?;
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    if let Some(dir) = &issue.blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    let out = cmd.output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "blt failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

pub(crate) fn wait_work(
    run: &mut Run,
    timeout_secs: u64,
    signal_mode: SignalMode,
) -> io::Result<u8> {
    if run.state().run_kind() == "cruise" {
        return wait_cruise_issue(run, timeout_secs, signal_mode);
    }
    let state_dir = run.state().dir.clone();
    let state = SessionState {
        dir: state_dir.clone(),
        run_file: state_dir.join("run"),
        roles_file: state_dir.join("roles"),
    };
    let events_path = work_events_path(&state);
    let offset_path = work_offset_path(&state);
    let end_path = work_end_path(&state);
    if state.run_state() == "ended" && !end_path.is_file() {
        let mut out = io::stdout().lock();
        writeln!(
            out,
            "No session of {} is running or waiting to be reported.",
            run.issue.id
        )?;
        return Ok(0);
    }
    let timeout = std::time::Duration::from_secs(timeout_secs);
    let started = std::time::Instant::now();
    let mut ended = false;
    loop {
        if end_path.is_file() {
            ended = true;
            break;
        }
        let (new, _) = peek_new_events(&events_path, &offset_path)?;
        if text::lines(&new).any(|line| line.starts_with(b"Stop: ")) {
            break;
        }
        if active_stop(&run.issue, &state).is_some() {
            break;
        }
        if running_pid(&work_pid_path(&state)).is_none() && !end_path.is_file() {
            ensure_work_driver(run)?;
        }
        if started.elapsed() >= timeout {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if end_path.is_file() {
        ended = true;
    }
    let mut stop =
        settled_stop(&state)?.filter(|stop| !stale_changes_needed_stop(&run.issue, stop));
    let events = if ended {
        consume_events_strict(&events_path, &offset_path)?
    } else {
        consume_events(&events_path, &offset_path)?
    };
    let saw_stop = text::lines(&events.text).any(|line| line.starts_with(b"Stop: "));
    if stop.is_none() && saw_stop {
        stop = active_stop(&run.issue, &state);
    }
    let mut out = Vec::new();
    out.extend_from_slice(&events.text);
    let mut printed_stops = events.stops;
    if ended {
        out.extend_from_slice(b"Next: none\n");
        let mut stdout = io::stdout().lock();
        stdout.write_all(&out)?;
        stdout.flush()?;
        drop(stdout);
        let new_stop = record_shown(&events_path, &printed_stops);
        write_ended_run_file(&state)?;
        for name in [
            "stop",
            "stop-event",
            "stop-shown",
            "stop-shown.guard",
            "answer",
            "engine",
            "events",
            "events.offset",
            "events.guard",
            "end",
            "driver.pid",
            "driver.lock",
            "reported",
            "statsline",
            "stopped",
        ] {
            let _ = fs::remove_file(state_dir.join(name));
        }
        if let Some(id) = new_stop {
            signal::stop(signal_mode, &id);
        }
        return Ok(0);
    }
    let loop_cmd = loop_command_owned(&run.issue, &run.loop_name);
    if let Some(stop) = stop {
        if !saw_stop {
            out.extend_from_slice(&render_stop_block(&run.issue.id, &stop));
            printed_stops.push(StopRef {
                occurrence: stop.occurrence.clone(),
                id: run.issue.id.clone(),
            });
        }
        out.extend_from_slice(&stop_next_line(&stop));
    } else if saw_stop {
        out.extend_from_slice(
            format!("Next: {loop_cmd} session wait {}\n", run.issue.id).as_bytes(),
        );
    } else {
        let live = state
            .session_dirs()
            .iter()
            .any(|dir| !session_is_foreign(&state, dir) && state.session_running(dir));
        if live {
            out.extend_from_slice(b"running\n");
        } else if let Some(waiting) = waiting_external(&state) {
            out.extend_from_slice(
                format!(
                    "waits for {}, round {}\n",
                    role_label(&waiting.role),
                    waiting.round
                )
                .as_bytes(),
            );
        } else {
            out.extend_from_slice(b"waits for the next step\n");
        }
        out.extend_from_slice(
            format!("Next: {loop_cmd} session wait {}\n", run.issue.id).as_bytes(),
        );
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    drop(stdout);
    if let Some(id) = record_shown(&events_path, &printed_stops) {
        signal::stop(signal_mode, &id);
    }
    Ok(0)
}

fn wait_cruise_issue(run: &mut Run, timeout_secs: u64, signal_mode: SignalMode) -> io::Result<u8> {
    let state = SessionState {
        dir: run.state().dir.clone(),
        run_file: run.state().run_file.clone(),
        roles_file: run.state().roles_file.clone(),
    };
    let paths = CruisePaths::new(&run.issue.root);
    let run_id = issue::value(&state.run_file, "run-id")
        .filter(|id| !id.is_empty())
        .or_else(|| read_run_id(&paths));
    let offset_path = work_offset_path(&state);
    let timeout = std::time::Duration::from_secs(timeout_secs);
    let started = std::time::Instant::now();
    let own = run.issue.id.as_bytes();
    let stop_prefix = format!("Stop: {} ", run.issue.id);
    let own_stop =
        |events: &[u8]| text::lines(events).any(|line| line.starts_with(stop_prefix.as_bytes()));
    let own_final = |events: &[u8]| {
        matches!(state.run_state().as_str(), "closed" | "stopped" | "ended")
            || closed_ids(events).contains(&own)
    };
    let root = run.issue.root.clone();
    let blt_dir = run.issue.blt_dir.clone();
    let end_due = |events: &[u8]| {
        run_end_due(
            &root,
            blt_dir.as_deref(),
            &paths,
            run_id.as_deref(),
            events,
            Some(own),
        )
    };
    let mut seen = Vec::new();
    let mut seen_stops: Vec<StopRef> = Vec::new();
    let mut saw_stop = false;
    let mut ended = loop {
        if paths.end.is_file() {
            break true;
        }
        let timed_out = started.elapsed() >= timeout;
        let Some(new) = peek_in_run(&paths, run_id.as_deref(), &offset_path)? else {
            return print_run_gone(b"", &seen);
        };
        let mut all = seen.clone();
        all.extend_from_slice(&new);
        let stopped = active_stop(&run.issue, &state).is_some() || own_stop(&all);
        let other_runs = !stopped && own_final(&all) && !end_due(&all);
        if stopped || other_runs || timed_out {
            if !stopped && !timed_out {
                pause_before_take(&paths.events);
            }
            let Some(consumed) = consume_in_run(&paths, run_id.as_deref(), &offset_path)? else {
                return print_run_gone(b"", &seen);
            };
            if consumed.ended {
                break true;
            }
            let batch = consumed.batch;
            seen.extend(batch.text);
            seen_stops.extend(batch.stops);
            if paths.end.is_file() {
                break true;
            }
            saw_stop = own_stop(&seen);
            if !timed_out
                && !saw_stop
                && active_stop(&run.issue, &state).is_none()
                && own_final(&seen)
                && end_due(&seen)
            {
                continue;
            }
            break false;
        }
        let driver_running = in_run(&paths, run_id.as_deref(), None, || {
            Ok(paths.end.is_file() || running_pid(&paths.pid).is_some())
        })?;
        match driver_running {
            None => return print_run_gone(b"", &seen),
            Some(true) => {}
            Some(false) => {
                if !ensure_cruise_driver(
                    &run.issue.root,
                    run.issue.blt_dir.as_deref(),
                    run_id.as_deref(),
                )? {
                    return print_run_gone(b"", &seen);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    let mut end_hold = None;
    if ended {
        let mut end = take_cruise_end(&paths, run_id.as_deref(), &offset_path)?;
        if !end.taken {
            return print_run_gone(b"", &seen);
        }
        let batch = end.take_batch();
        seen.extend(batch.text);
        seen_stops.extend(batch.stops);
        end_hold = Some(end);
    }
    let mut stop =
        settled_stop(&state)?.filter(|stop| !stale_changes_needed_stop(&run.issue, stop));
    let mut end_seen = false;
    if stop.is_some() {
        if !ended {
            let Some(consumed) = consume_in_run(&paths, run_id.as_deref(), &offset_path)? else {
                return print_run_gone(b"", &seen);
            };
            end_seen = consumed.ended;
            if !consumed.ended {
                let batch = consumed.batch;
                seen.extend(batch.text);
                seen_stops.extend(batch.stops);
            }
        }
        saw_stop = own_stop(&seen);
    } else if saw_stop {
        stop = active_stop(&run.issue, &state);
    }
    if !ended && (end_seen || paths.end.is_file()) {
        let mut end = take_cruise_end(&paths, run_id.as_deref(), &offset_path)?;
        if !end.taken {
            return print_run_gone(b"", &seen);
        }
        let batch = end.take_batch();
        seen.extend(batch.text);
        seen_stops.extend(batch.stops);
        ended = true;
        end_hold = Some(end);
    }
    let loop_cmd = loop_command_owned(&run.issue, &run.loop_name);
    let mut out = seen;
    let out_has_stop = text::lines(&out).any(|line| line.starts_with(b"Stop: "));
    let mut printed_stops = seen_stops;
    if ended {
        out.extend_from_slice(b"Next: none\n");
        let new_stop = finish_cruise_end(end_hold.unwrap(), &out, &printed_stops)?;
        if let Some(id) = new_stop {
            signal::stop(signal_mode, &id);
        }
        return Ok(0);
    }
    if let Some(stop) = stop {
        if !out_has_stop {
            out.extend_from_slice(&render_stop_block(&run.issue.id, &stop));
            printed_stops.push(StopRef {
                occurrence: stop.occurrence.clone(),
                id: run.issue.id.clone(),
            });
        }
        out.extend_from_slice(&stop_next_line(&stop));
    } else if saw_stop || out_has_stop {
        out.extend_from_slice(
            format!("Next: {loop_cmd} session wait {}\n", run.issue.id).as_bytes(),
        );
    } else if matches!(state.run_state().as_str(), "closed" | "stopped" | "ended") {
        out.extend_from_slice(format!("Next: run {loop_cmd} navigate cruise again\n").as_bytes());
    } else {
        let live = state
            .session_dirs()
            .iter()
            .any(|dir| !session_is_foreign(&state, dir) && state.session_running(dir));
        if live {
            out.extend_from_slice(b"running\n");
        } else if let Some(waiting) = waiting_external(&state) {
            out.extend_from_slice(
                format!(
                    "waits for {}, round {}\n",
                    role_label(&waiting.role),
                    waiting.round
                )
                .as_bytes(),
            );
        } else {
            out.extend_from_slice(b"waits for the next step\n");
        }
        out.extend_from_slice(format!("Next: run {loop_cmd} navigate cruise again\n").as_bytes());
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    drop(stdout);
    if let Some(id) = record_in_run(&paths, run_id.as_deref(), &printed_stops) {
        signal::stop(signal_mode, &id);
    }
    Ok(0)
}

fn write_ended_run_file(state: &SessionState) -> io::Result<()> {
    state.set_run_value("state", "ended")
}

#[cfg(test)]
mod tests {
    use super::{new_run_id, preparation_role_lines, wait_seconds_from};

    const EXPECTED_DEFAULT_WAIT_SECONDS: u64 = 9 * 60;

    #[test]
    fn run_ids_are_unique_in_the_same_second() {
        loop {
            let first = new_run_id();
            let second = new_run_id();
            let nanos = |value: &str| {
                value.split('-').nth(1).unwrap().parse::<u128>().unwrap() / 1_000_000_000
            };
            if nanos(&first) != nanos(&second) {
                continue;
            }
            assert_ne!(first, second);
            let first_seq = first.rsplit('-').next().unwrap();
            let second_seq = second.rsplit('-').next().unwrap();
            assert_ne!(first_seq, second_seq);
            return;
        }
    }

    #[test]
    fn wait_seconds_uses_the_named_default_without_an_environment_value() {
        assert_eq!(wait_seconds_from(None), EXPECTED_DEFAULT_WAIT_SECONDS);
    }

    #[test]
    fn preparation_role_lines_show_model_and_effort_when_set() {
        let table = b"\
designer\tclaude\tm-big\thigh\n\
designer\tclaude\tm-small\tlow\n\
architect\tagy\tm-arc\t\n\
dev\tcodex\t\thigh\n\
lead\tclaude\tm-lead\tmedium\n\
closer\tclaude\t\t\n";
        assert_eq!(
            preparation_role_lines(table),
            vec![
                "Agents for designer: claude (m-big, high), claude (m-small, low)",
                "Agents for architect: agy (m-arc)",
                "Agents for contract audit: claude (m-lead, medium)",
                "Agents for dev: codex (high)",
                "Agents for gate: no agent",
                "Agents for lead: claude (m-lead, medium)",
                "Agents for closer: claude",
            ]
        );
    }
}

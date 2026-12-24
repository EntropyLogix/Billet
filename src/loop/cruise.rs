use crate::config;
use crate::issue::{self, Issue};
use crate::session::{self, Form, Run};
use crate::session_state::{self, SessionState};
use crate::signal::{self, SignalMode};
use crate::{close, close_lock, engine, status, text};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const USAGE: &[u8] = b"usage: blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]] | blt-loop navigate cruise stop [ID...]";

fn deny(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    close::refuse_lines(message, lines)
}

struct Options {
    ids: Vec<String>,
    profile: Option<String>,
    roles: Vec<session::RoleOption>,
    parallel: Option<String>,
    rounds: Option<String>,
    allow_peak: bool,
    wait: bool,
    wake: Option<Wake>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wake {
    Minutes(u64),
    Off,
}

const DEFAULT_WAKE_MINUTES: u64 = 50;

struct WaitMode {
    after: Option<Duration>,
    again: String,
}

fn wake_duration(minutes: u64) -> Duration {
    match env::var("BLT_LOOP_TEST_WAKE_SECONDS")
        .ok()
        .and_then(|text| text.parse::<u64>().ok())
    {
        Some(seconds) => Duration::from_secs(seconds),
        None => Duration::from_secs(minutes.saturating_mul(60)),
    }
}

fn wait_mode(options: &Options, loop_name: &[u8]) -> Option<WaitMode> {
    if !options.wait {
        return None;
    }
    let loop_cmd = String::from_utf8_lossy(loop_name).into_owned();
    let (after, flag) = match options.wake.unwrap_or(Wake::Minutes(DEFAULT_WAKE_MINUTES)) {
        Wake::Off => (None, "off".to_string()),
        Wake::Minutes(minutes) => (Some(wake_duration(minutes)), minutes.to_string()),
    };
    Some(WaitMode {
        after,
        again: format!("{loop_cmd} navigate cruise --wait --wake {flag}"),
    })
}

fn parse_options(args: &[OsString]) -> Result<Options, u8> {
    let mut options = Options {
        ids: Vec::new(),
        profile: None,
        roles: Vec::new(),
        parallel: None,
        rounds: None,
        allow_peak: false,
        wait: false,
        wake: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_encoded_bytes();
        match arg {
            b"--allow-peak" => {
                if options.allow_peak {
                    return Err(deny(USAGE, &[]));
                }
                options.allow_peak = true;
                index += 1;
            }
            b"--wait" => {
                if options.wait {
                    return Err(deny(USAGE, &[]));
                }
                options.wait = true;
                index += 1;
            }
            b"--wake" => {
                if options.wake.is_some() || index + 1 >= args.len() {
                    return Err(deny(USAGE, &[]));
                }
                let value = args[index + 1].as_encoded_bytes();
                options.wake = Some(if value == b"off" {
                    Wake::Off
                } else {
                    let parsed = std::str::from_utf8(value)
                        .ok()
                        .filter(|text| {
                            !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())
                        })
                        .and_then(|text| text.parse::<u64>().ok())
                        .filter(|minutes| *minutes <= u64::MAX / 60);
                    match parsed {
                        Some(minutes) => Wake::Minutes(minutes),
                        _ => {
                            return Err(deny(
                                USAGE,
                                &[b"MINUTES is a whole number from 1, or off.".to_vec()],
                            ));
                        }
                    }
                });
                index += 2;
            }
            b"--role" => {
                if index + 1 >= args.len() {
                    return Err(deny(USAGE, &[]));
                }
                let value = args[index + 1].as_encoded_bytes();
                let text = String::from_utf8_lossy(value).into_owned();
                match session::parse_role_option(&text, &options.roles) {
                    Ok(option) => options.roles.push(option),
                    Err(message) => return Err(deny(message.as_bytes(), &[])),
                }
                index += 2;
            }
            b"--profile" | b"--parallel" | b"--rounds" => {
                if index + 1 >= args.len() {
                    return Err(deny(USAGE, &[]));
                }
                let value = args[index + 1].as_encoded_bytes();
                if value.is_empty() {
                    return Err(deny(USAGE, &[]));
                }
                let text = String::from_utf8_lossy(value).into_owned();
                match arg {
                    b"--profile" => {
                        if options.profile.is_some() {
                            return Err(deny(USAGE, &[]));
                        }
                        options.profile = Some(text);
                    }
                    b"--parallel" => {
                        if options.parallel.is_some() {
                            return Err(deny(USAGE, &[]));
                        }
                        let bad = value.is_empty()
                            || value.starts_with(b"0")
                            || !value.iter().all(|b| b.is_ascii_digit());
                        let parsed = text.parse::<u32>().ok();
                        if bad || parsed.is_none_or(|n| !(1..=99).contains(&n)) {
                            return Err(deny(
                                USAGE,
                                &[b"N is a whole number from 1 to 99.".to_vec()],
                            ));
                        }
                        options.parallel = Some(text);
                    }
                    _ => {
                        if options.rounds.is_some() {
                            return Err(deny(USAGE, &[]));
                        }
                        let bad = value.is_empty()
                            || value.starts_with(b"0")
                            || !value.iter().all(|b| b.is_ascii_digit());
                        if bad || text.parse::<u64>().is_err() {
                            return Err(deny(USAGE, &[b"N is a whole number from 1.".to_vec()]));
                        }
                        options.rounds = Some(text);
                    }
                }
                index += 2;
            }
            _ if arg.starts_with(b"-") => {
                return Err(deny(
                    USAGE,
                    &[b"Next: blt-loop navigate cruise ID...".to_vec()],
                ));
            }
            _ => {
                if arg.is_empty() || arg.iter().copied().any(text::c_space) {
                    return Err(deny(
                        USAGE,
                        &[b"Next: blt-loop navigate cruise ID...".to_vec()],
                    ));
                }
                options.ids.push(String::from_utf8_lossy(arg).into_owned());
                index += 1;
            }
        }
    }
    Ok(options)
}

fn pretty_time(started: &str) -> String {
    if started.len() >= 16 && started.as_bytes().get(10) == Some(&b'T') {
        format!("{} {} UTC", &started[..10], &started[11..16])
    } else {
        started.to_string()
    }
}

fn role_label(role: &str) -> &str {
    engine::role_label(role)
}

fn issue_is_busy(issue: &Issue) -> bool {
    let state = SessionState::new(issue);
    let active_run = state.run_state() == "running";
    let running = state
        .session_dirs()
        .iter()
        .any(|dir| state.session_running(dir));
    if !active_run && !running {
        return false;
    }
    !(active_run && state.run_kind() == "cruise" && !running)
}

fn busy_issue_denial(issue: &Issue) -> u8 {
    let message = format!(
        "{} has a running run or session; cruise starts no second one.",
        issue.id
    );
    let next = format!(
        "Next: wait for it with blt-loop session wait {}, or stop it with blt-loop session stop {}",
        issue.id, issue.id
    )
    .into_bytes();
    deny(message.as_bytes(), &[next])
}

fn busy_issue(issue: &Issue) -> Option<u8> {
    issue_is_busy(issue).then(|| busy_issue_denial(issue))
}

fn load_issue(root: &Path, blt_dir: Option<&[u8]>, id: &str) -> Result<Issue, u8> {
    issue::load_at(
        OsStr::new(id),
        root.to_path_buf(),
        blt_dir.map(<[u8]>::to_vec),
    )
}

fn read_settings(path: &Path) -> Vec<(String, String)> {
    engine::read_settings(path)
}

#[derive(Debug)]
struct Retry;

impl std::fmt::Display for Retry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the cruise run changed")
    }
}

impl std::error::Error for Retry {}

fn retry() -> io::Error {
    io::Error::other(Retry)
}

fn is_retry(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|inner| inner.is::<Retry>())
}

fn with_choice(state: &SessionState, row: String) -> String {
    let bytes = state.roles_bytes().unwrap_or_default();
    let choice = session::choice_from_bytes(&bytes);
    format!("{row}{}", session::choice_suffix(&choice))
}

fn table_row(root: &Path, blt_dir: Option<&[u8]>, id: &str, loop_name: &[u8]) -> Option<String> {
    let issue = load_issue(root, blt_dir, id).ok()?;
    let state = SessionState::new(&issue);
    match state.run_state().as_str() {
        "closed" => return Some(format!("  {id}  closed")),
        "stopped" | "ended" => return Some(format!("  {id}  stopped")),
        _ => {}
    }
    if let Some(stop) = engine::read_stop(&state) {
        if stop.is_question() {
            return Some(with_choice(
                &state,
                format!(
                    "  {id}  {}, round {}, stop: question",
                    role_label(stop.question_role()),
                    stop.round
                ),
            ));
        }
        return Some(with_choice(
            &state,
            format!("  {id}  stop: {}", stop.short_kind()),
        ));
    }
    for dir in state.session_dirs() {
        if !engine::session_is_foreign(&state, &dir) && state.session_running(&dir) {
            let info = dir.join("info");
            let role = issue::value(&info, "role").unwrap_or_default();
            let round = issue::value(&info, "round").unwrap_or_default();
            let agent = issue::value(&info, "agent").unwrap_or_default();
            return Some(with_choice(
                &state,
                format!(
                    "  {id}  {}, round {round}, running ({agent})",
                    role_label(&role)
                ),
            ));
        }
    }
    let waiting = engine::peak_wait_active(&issue, &state, loop_name);
    if let Some(marker) = waiting.iter().min_by_key(|marker| marker.time.clone()) {
        return Some(with_choice(
            &state,
            format!("  {id}  waits until {} ({})", marker.time, marker.agent),
        ));
    }
    if let Some(waiting) = engine::progress_get(&state, "waiting-close")
        && !waiting.is_empty()
        && let Some(holder) = waiting.rsplit('|').next()
    {
        return Some(with_choice(
            &state,
            format!("  {id}  waits for the close of {holder}"),
        ));
    }
    if let Some(agent) = engine::waiting_agent(&state) {
        return Some(with_choice(
            &state,
            format!("  {id}  waits for agent {agent}"),
        ));
    }
    if let Some(waiting) = engine::waiting_external(&state) {
        return Some(with_choice(
            &state,
            format!(
                "  {id}  waits for {}, round {}",
                role_label(&waiting.role),
                waiting.round
            ),
        ));
    }
    if engine::peak_wait_pending(&issue, &state, loop_name)
        || (state.session_dirs().is_empty()
            && engine::progress_get(&state, "started").as_deref() != Some("1"))
    {
        return Some(with_choice(
            &state,
            format!("  {id}  waits for a free place"),
        ));
    }
    Some(with_choice(
        &state,
        format!("  {id}  waits for the next step"),
    ))
}

fn issue_table(root: &Path, blt_dir: Option<&[u8]>, ids: &[String], loop_name: &[u8]) -> Vec<u8> {
    let mut out = b"Issues:\n".to_vec();
    for id in ids {
        if let Some(row) = table_row(root, blt_dir, id, loop_name) {
            out.extend_from_slice(row.as_bytes());
            out.push(b'\n');
        }
    }
    out
}

struct Attached<'a> {
    paths: &'a engine::CruisePaths,
    run_id: Option<&'a str>,
    mode: Option<WaitMode>,
}

fn has_usage_limit_line(events: &[u8]) -> bool {
    text::lines(events).any(|line| line.starts_with(b"Step: ") && line.ends_with(b", usage limit"))
}

fn has_reset_wait_line(events: &[u8]) -> bool {
    text::lines(events)
        .any(|line| line.starts_with(b"Step: ") && engine::bytes_contain(line, b", waits until "))
}

fn issue_has_running(state: &SessionState) -> bool {
    state
        .session_dirs()
        .iter()
        .any(|dir| !engine::session_is_foreign(state, dir) && state.session_running(dir))
}

struct AgentWaitReason {
    dir: PathBuf,
    told_key: String,
    agent: String,
    message: String,
}

fn issue_state_at(dir: &Path) -> SessionState {
    SessionState {
        run_file: dir.join("run"),
        roles_file: dir.join("roles"),
        dir: dir.to_path_buf(),
    }
}

fn prune_told_agent_waits(
    state: &SessionState,
    waiting: &[(String, String)],
    told: &[(String, String)],
) {
    for (told_key, agent) in told {
        let Some(suffix) = told_key.strip_prefix(engine::TOLD_AGENT_WAIT_PREFIX) else {
            continue;
        };
        let waiting_key = format!("waiting-agent-{suffix}");
        let current = waiting
            .iter()
            .find(|(key, _)| key == &waiting_key)
            .map(|(_, value)| value.as_str());
        if current != Some(agent.as_str()) {
            let _ = engine::progress_set(state, told_key, "");
        }
    }
}

fn agent_wait_reasons(paths: &engine::CruisePaths, run_id: Option<&str>) -> Vec<AgentWaitReason> {
    let mut reasons = Vec::new();
    let Some(project) = paths.dir.parent() else {
        return reasons;
    };
    let Ok(entries) = fs::read_dir(project) else {
        return reasons;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_dir() {
            continue;
        }
        let dir = entry.path();
        if !dir.join("run").is_file() {
            continue;
        }
        let state = issue_state_at(&dir);
        let same_run = match run_id {
            Some(want) => state.run_value("run-id").as_deref() == Some(want),
            None => state.run_kind() == "cruise" && state.run_state() == "running",
        };
        if !same_run {
            continue;
        }
        let waiting = engine::progress_prefix(&state, "waiting-agent-");
        let told = engine::progress_prefix(&state, engine::TOLD_AGENT_WAIT_PREFIX);
        prune_told_agent_waits(&state, &waiting, &told);
        if issue_has_running(&state) {
            continue;
        }
        let limits = state.session_limits();
        for (waiting_key, agent) in waiting {
            if agent.is_empty() || limits.limit(&agent).is_none() {
                continue;
            }
            let Some(told_key) = engine::told_agent_wait_key(&waiting_key) else {
                continue;
            };
            if told
                .iter()
                .any(|(key, value)| key == &told_key && value == &agent)
            {
                continue;
            }
            let message = match session_state::agent_sessions(&state, &agent) {
                session_state::AgentSessions::Running => continue,
                session_state::AgentSessions::NoRunning => {
                    format!("no running session of agent {agent}")
                }
                session_state::AgentSessions::Uncountable => {
                    format!("cannot count the sessions of agent {agent}")
                }
            };
            reasons.push(AgentWaitReason {
                dir: state.dir.clone(),
                told_key,
                agent,
                message,
            });
        }
    }
    reasons
}

fn mark_agent_wait_reasons_told(reasons: &[AgentWaitReason]) -> io::Result<()> {
    for reason in reasons {
        let state = issue_state_at(&reason.dir);
        engine::progress_set(&state, &reason.told_key, &reason.agent)?;
    }
    Ok(())
}

fn return_reasons(
    events: &[u8],
    has_msg: bool,
    ended: bool,
    extra_stop: bool,
    agent_reasons: &[AgentWaitReason],
) -> Vec<String> {
    let mut reasons = Vec::new();
    if extra_stop || has_stop_line(events) {
        reasons.push("stop".to_string());
    }
    if !engine::closed_ids(events).is_empty() {
        reasons.push("closed".to_string());
    }
    if ended {
        reasons.push("end".to_string());
    }
    if has_usage_limit_line(events) {
        reasons.push("usage limit".to_string());
    }
    if has_reset_wait_line(events) {
        reasons.push("wait for a reset or peak hours".to_string());
    }
    for reason in agent_reasons {
        if !reasons.contains(&reason.message) {
            reasons.push(reason.message.clone());
        }
    }
    if has_msg {
        reasons.push("message".to_string());
    }
    reasons
}

type StopRow = (String, SessionState, engine::Stop);

fn run_stops(root: &Path, blt_dir: Option<&[u8]>, ids: &[String]) -> io::Result<Vec<StopRow>> {
    let mut stops = Vec::new();
    for id in ids {
        if let Ok(issue) = load_issue(root, blt_dir, id) {
            let state = SessionState::new(&issue);
            if let Some(stop) = engine::settled_stop(&state)? {
                stops.push((id.clone(), state, stop));
            }
        }
    }
    Ok(stops)
}

type KnownStates = std::collections::HashMap<String, SessionState>;

fn cached_state<'a>(
    root: &Path,
    blt_dir: Option<&[u8]>,
    known: &'a mut KnownStates,
    id: &str,
) -> Option<&'a SessionState> {
    if !known.contains_key(id) {
        let issue = load_issue(root, blt_dir, id).ok()?;
        known.insert(id.to_string(), SessionState::new(&issue));
    }
    known.get(id)
}

fn stopped_state(
    root: &Path,
    blt_dir: Option<&[u8]>,
    paths: &engine::CruisePaths,
    run_id: Option<&str>,
    known: &mut KnownStates,
) -> io::Result<Option<(Vec<String>, bool)>> {
    let Some(ids) = engine::queue_in_run(paths, run_id, None)? else {
        return Ok(None);
    };
    let mut stopped = Vec::new();
    let mut can_move = false;
    for id in ids {
        let Some(state) = cached_state(root, blt_dir, known, &id) else {
            continue;
        };
        if engine::settled_stop(state)?.is_some() {
            stopped.push(id);
        } else if !matches!(state.run_state().as_str(), "closed" | "stopped" | "ended") {
            can_move = true;
        }
    }
    Ok(Some((stopped, can_move)))
}

fn wait_gone(prefix: &[u8]) -> io::Result<u8> {
    let mut out = b"Reason: end\n".to_vec();
    out.extend_from_slice(prefix);
    out.extend_from_slice(b"Next: none\n");
    engine::write_cruise_end_output(&out)?;
    Ok(0)
}

fn no_run_refusal(root: &Path, loop_name: &[u8]) -> u8 {
    let message = b"no cruise runs in this project.";
    if matches!(
        crate::navigate::channel_dir_for_root(root, loop_name),
        crate::navigate::SharedDir::Ready(_)
    ) {
        let mut next = b"Next: ".to_vec();
        next.extend_from_slice(loop_name);
        next.extend_from_slice(b" navigate inbox --wait");
        return deny(message, &[next]);
    }
    deny(message, &[])
}

fn wake_return(
    root: &Path,
    blt_dir: Option<&[u8]>,
    attached: &Attached,
    prefix: &[u8],
    mode: &WaitMode,
) -> io::Result<u8> {
    let Some((stopped, _)) = stopped_state(
        root,
        blt_dir,
        attached.paths,
        attached.run_id,
        &mut KnownStates::new(),
    )?
    else {
        return wait_gone(prefix);
    };
    let (line, next) = if stopped.is_empty() {
        (
            "Reason: wake. Nothing needs an answer.".to_string(),
            format!("Next: run {} again", mode.again),
        )
    } else {
        (
            format!(
                "Reason: wake. Waiting for an answer: {}.",
                stopped.join(", ")
            ),
            format!("Next: answer each stop, then run {} again", mode.again),
        )
    };
    let out = if prefix.is_empty() {
        format!("{line} {next}\n").into_bytes()
    } else {
        let mut out = format!("{line}\n").into_bytes();
        out.extend_from_slice(prefix);
        out.extend_from_slice(format!("{next}\n").as_bytes());
        out
    };
    engine::write_cruise_end_output(&out)?;
    Ok(0)
}

fn stop_blocks(
    paths: &engine::CruisePaths,
    run_id: Option<&str>,
    held: Option<&engine::CruiseEnd>,
    stops: &[StopRow],
    events: &[u8],
) -> io::Result<Option<(Vec<u8>, Vec<engine::StopRef>)>> {
    let mut blocks = Vec::new();
    let mut refs = Vec::new();
    for (id, state, stop) in stops {
        let block = engine::render_stop_block(id, stop);
        let in_events = engine::bytes_contain(events, &block);
        let Some(announced) = engine::in_run(paths, run_id, held, || {
            Ok(engine::stop_block_announced(
                state,
                stop,
                &paths.events,
                &block,
            ))
        })?
        else {
            return Ok(None);
        };
        if !announced && !in_events {
            blocks.extend_from_slice(&block);
            refs.push(engine::StopRef {
                occurrence: stop.occurrence.clone(),
                id: id.clone(),
            });
        }
    }
    Ok(Some((blocks, refs)))
}

fn wait_tail(
    root: &Path,
    blt_dir: Option<&[u8]>,
    ids: &[String],
    loop_name: &[u8],
    again: &str,
    has_stops: bool,
) -> Vec<u8> {
    let mut tail = issue_table(root, blt_dir, ids, loop_name);
    if has_stops {
        tail.extend_from_slice(
            format!("Next: answer each stop above, then run {again} again\n").as_bytes(),
        );
    } else {
        tail.extend_from_slice(format!("Next: run {again} again\n").as_bytes());
    }
    tail
}

fn signal_after(
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
    new_stop: Option<String>,
    ended: bool,
) {
    if let Some(id) = new_stop
        && !*stop_signaled
    {
        *stop_signaled = true;
        signal::stop(signal_mode, &id);
    }
    if ended {
        signal::ended(signal_mode, "blt-loop");
    }
}

fn take_end_with_channel_lock(
    root: &Path,
    shared_dir: &crate::navigate::SharedDir,
    paths: &engine::CruisePaths,
    run_id: Option<&str>,
) -> io::Result<(ChannelReadLock, engine::CruiseEnd)> {
    let read_lock = match shared_dir {
        crate::navigate::SharedDir::Ready(_) => Some(crate::navigate::channel::lock_read(root)),
        _ => None,
    };
    let end = engine::take_cruise_end(paths, run_id, &paths.offset)?;
    Ok((read_lock, end))
}

type ChannelReadLock =
    Option<Result<crate::navigate::channel::ReadLock, crate::navigate::channel::ChannelError>>;

fn wait_end_return(
    root: &Path,
    blt_dir: Option<&[u8]>,
    attached: &Attached,
    loop_name: &[u8],
    prefix: &[u8],
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<u8> {
    let paths = attached.paths;
    let run_id = attached.run_id;
    let shared_dir = crate::navigate::channel_dir_for_root(root, loop_name);
    let (read_lock, mut end) = take_end_with_channel_lock(root, &shared_dir, paths, run_id)?;
    if !end.taken {
        drop(end);
        drop(read_lock);
        return wait_gone(prefix);
    }
    let batch = end.take_batch();
    let events = batch.text;
    let mut printed_stops = batch.stops;
    let Some(ids) = engine::queue_in_run(paths, run_id, Some(&end))? else {
        drop(end);
        drop(read_lock);
        return wait_gone(prefix);
    };
    let stops = run_stops(root, blt_dir, &ids)?;
    let Some((blocks, refs)) = stop_blocks(paths, run_id, Some(&end), &stops, &events)? else {
        drop(end);
        drop(read_lock);
        return wait_gone(prefix);
    };
    printed_stops.extend(refs);
    let extra_stop = !blocks.is_empty();
    let mut end_slot = Some(end);
    let (printed, warnings) = emit_shared(
        root,
        &shared_dir,
        read_lock.as_ref(),
        &mut |took| {
            let reasons = return_reasons(&events, took, true, extra_stop, &[]);
            let mut out = format!("Reason: {}\n", reasons.join(", ")).into_bytes();
            out.extend_from_slice(prefix);
            out.extend_from_slice(&events);
            out.extend_from_slice(&blocks);
            Some(out)
        },
        b"Next: none\n",
        &mut |final_out| {
            engine::finish_cruise_end(end_slot.take().unwrap(), final_out, &printed_stops)
                .map(engine::Printed::Done)
        },
    )?;
    drop(end_slot);
    drop(read_lock);
    crate::navigate::channel::print_warnings(&warnings);
    match printed {
        engine::Printed::Done(new_stop) => {
            signal_after(signal_mode, stop_signaled, new_stop, true);
            Ok(0)
        }
        _ => wait_gone(prefix),
    }
}

struct WaitEnv<'a> {
    root: &'a Path,
    blt_dir: Option<&'a [u8]>,
    attached: &'a Attached<'a>,
    loop_name: &'a [u8],
    prefix: &'a [u8],
}

fn wait_return(
    env: &WaitEnv,
    again: &str,
    blocked: &[String],
    peeked: &engine::Peeked,
) -> io::Result<Option<Option<String>>> {
    let WaitEnv {
        root,
        blt_dir,
        attached,
        loop_name,
        prefix,
    } = *env;
    let paths = attached.paths;
    let run_id = attached.run_id;
    let shared_dir = crate::navigate::channel_dir_for_root(root, loop_name);
    let Some(ids) = engine::queue_in_run(paths, run_id, None)? else {
        return Ok(None);
    };
    let stops = run_stops(root, blt_dir, &ids)?;
    let agent_reasons = agent_wait_reasons(paths, run_id);
    let events = &peeked.batch.text;
    let Some((blocks, refs)) = stop_blocks(paths, run_id, None, &stops, events)? else {
        return Ok(None);
    };
    let mut printed_stops = peeked.batch.stops.clone();
    printed_stops.extend(refs);
    let mut body = events.clone();
    body.extend_from_slice(&blocks);
    if !blocked.is_empty() {
        body.extend_from_slice(
            format!("Waiting for an answer: {}\n", blocked.join(", ")).as_bytes(),
        );
    }
    let extra_stop = !blocks.is_empty() || !blocked.is_empty();
    let tail = wait_tail(root, blt_dir, &ids, loop_name, again, !stops.is_empty());
    let (printed, warnings) = emit_shared(
        root,
        &shared_dir,
        None,
        &mut |took| {
            let reasons = return_reasons(events, took, false, extra_stop, &agent_reasons);
            if reasons.is_empty() {
                return None;
            }
            let mut out = format!("Reason: {}\n", reasons.join(", ")).into_bytes();
            out.extend_from_slice(prefix);
            out.extend_from_slice(&body);
            Some(out)
        },
        &tail,
        &mut |final_out| {
            let printed = engine::print_peeked_in_run(
                paths,
                run_id,
                &paths.offset,
                peeked,
                &printed_stops,
                final_out,
            )?;
            if matches!(&printed, engine::Printed::Done(_)) {
                mark_agent_wait_reasons_told(&agent_reasons)?;
            }
            Ok(printed)
        },
    )?;
    crate::navigate::channel::print_warnings(&warnings);
    Ok(match printed {
        engine::Printed::Gone => None,
        engine::Printed::Moved => Some(None),
        engine::Printed::Done(new_stop) => Some(Some(new_stop.unwrap_or_default())),
    })
}

fn wait_for_reason(
    root: &Path,
    blt_dir: Option<&[u8]>,
    attached: Attached,
    loop_name: &[u8],
    prefix: &[u8],
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<u8> {
    let Some(mode) = attached.mode.as_ref() else {
        return Ok(0);
    };
    let paths = attached.paths;
    let run_id = attached.run_id;
    let started = Instant::now();
    let shared_dir = crate::navigate::channel_dir_for_root(root, loop_name);
    let _channel_listen = match &shared_dir {
        crate::navigate::SharedDir::Ready(dir) => {
            Some(crate::navigate::channel::begin_listen(dir, root).map_err(listen_refusal)?)
        }
        _ => None,
    };
    let mut round: u64 = 0;
    let mut known = KnownStates::new();
    loop {
        round += 1;
        if paths.end.is_file() {
            return wait_end_return(
                root,
                blt_dir,
                &attached,
                loop_name,
                prefix,
                signal_mode,
                stop_signaled,
            );
        }
        match engine::driver_alive_in_run(paths, run_id)? {
            None => return wait_gone(prefix),
            Some(true) => {}
            Some(false) => {
                if !engine::ensure_cruise_driver(root, blt_dir, run_id)? {
                    return wait_gone(prefix);
                }
            }
        }
        let has_msg = matches!(
            &shared_dir,
            crate::navigate::SharedDir::Ready(dir)
                if crate::navigate::channel::has_wake(dir, root)
        );
        let Some(peeked) = engine::peek_batch_in_run(paths, run_id, &paths.offset)? else {
            return wait_gone(prefix);
        };
        let events = &peeked.batch.text;
        let mut due = has_stop_line(events)
            || has_usage_limit_line(events)
            || has_reset_wait_line(events)
            || has_msg;
        if !due && !engine::closed_ids(events).is_empty() {
            if engine::run_end_due(root, blt_dir, paths, run_id, events, None) {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            engine::pause_before_take(&paths.events);
            due = true;
        }
        if !due
            && (round == 1 || round.is_multiple_of(5))
            && !agent_wait_reasons(paths, run_id).is_empty()
        {
            due = true;
        }
        let mut blocked = Vec::new();
        if !due && (round == 1 || round.is_multiple_of(10)) {
            let Some((stopped, can_move)) =
                stopped_state(root, blt_dir, paths, run_id, &mut known)?
            else {
                return wait_gone(prefix);
            };
            if !stopped.is_empty() && !can_move {
                blocked = stopped;
                due = true;
            }
        }
        if !due {
            if mode.after.is_some_and(|after| started.elapsed() >= after) {
                return wake_return(root, blt_dir, &attached, prefix, mode);
            }
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        let env = WaitEnv {
            root,
            blt_dir,
            attached: &attached,
            loop_name,
            prefix,
        };
        match wait_return(&env, &mode.again, &blocked, &peeked)? {
            None => return wait_gone(prefix),
            Some(None) => std::thread::sleep(Duration::from_millis(50)),
            Some(Some(new_stop)) => {
                let new_stop = (!new_stop.is_empty()).then_some(new_stop);
                signal_after(signal_mode, stop_signaled, new_stop, false);
                return Ok(0);
            }
        }
    }
}

fn wait_cruise(
    root: &Path,
    blt_dir: Option<&[u8]>,
    attached: Attached,
    loop_name: &[u8],
    prefix: &[u8],
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<u8> {
    if attached.mode.is_some() {
        return wait_for_reason(
            root,
            blt_dir,
            attached,
            loop_name,
            prefix,
            signal_mode,
            stop_signaled,
        );
    }
    let Attached {
        paths,
        run_id,
        mode: _,
    } = attached;
    let timeout = Duration::from_secs(engine::wait_seconds());
    let started = Instant::now();
    let shared_dir = crate::navigate::channel_dir_for_root(root, loop_name);
    let _channel_listen = match &shared_dir {
        crate::navigate::SharedDir::Ready(dir) => {
            Some(crate::navigate::channel::begin_listen(dir, root).map_err(listen_refusal)?)
        }
        _ => None,
    };
    let mut seen = Vec::new();
    let mut seen_stops = Vec::new();
    let mut ended = loop {
        if paths.end.is_file() {
            break true;
        }
        let timed_out = started.elapsed() >= timeout;
        let has_msg = matches!(
            &shared_dir,
            crate::navigate::SharedDir::Ready(dir)
                if crate::navigate::channel::has_wake(dir, root)
        );
        let Some(new) = engine::peek_in_run(paths, run_id, &paths.offset)? else {
            return engine::print_run_gone(prefix, &seen);
        };
        let mut all = seen.clone();
        all.extend_from_slice(&new);
        let is_stop = has_stop_line(&all);
        if is_stop || !engine::closed_ids(&all).is_empty() || timed_out || has_msg {
            if !is_stop
                && !timed_out
                && !has_msg
                && engine::run_end_due(root, blt_dir, paths, run_id, &all, None)
            {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            if !is_stop && !timed_out && !has_msg {
                engine::pause_before_take(&paths.events);
            }
            let Some(consumed) = engine::consume_in_run(paths, run_id, &paths.offset)? else {
                return engine::print_run_gone(prefix, &seen);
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
            if !timed_out
                && !has_msg
                && !has_stop_line(&seen)
                && engine::run_end_due(root, blt_dir, paths, run_id, &seen, None)
            {
                continue;
            }
            break false;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let mut read_lock = None;
    let mut end_hold = None;
    if ended {
        let (lock, mut end) = take_end_with_channel_lock(root, &shared_dir, paths, run_id)?;
        read_lock = lock;
        if !end.taken {
            drop(end);
            drop(read_lock);
            return engine::print_run_gone(prefix, &seen);
        }
        let batch = end.take_batch();
        seen.extend(batch.text);
        seen_stops.extend(batch.stops);
        end_hold = Some(end);
    }
    let Some(ids) = engine::queue_in_run(paths, run_id, end_hold.as_ref())? else {
        drop(end_hold);
        drop(read_lock);
        return engine::print_run_gone(prefix, &seen);
    };
    let mut stops = Vec::new();
    for id in &ids {
        if let Ok(issue) = load_issue(root, blt_dir, id) {
            let state = SessionState::new(&issue);
            if let Some(stop) = engine::settled_stop(&state)? {
                stops.push((id, state, stop));
            }
        }
    }
    let mut end_seen = false;
    if !ended && !stops.is_empty() {
        let Some(consumed) = engine::consume_in_run(paths, run_id, &paths.offset)? else {
            return engine::print_run_gone(prefix, &seen);
        };
        end_seen = consumed.ended;
        if !consumed.ended {
            let batch = consumed.batch;
            seen.extend(batch.text);
            seen_stops.extend(batch.stops);
        }
    }
    if !ended && (end_seen || paths.end.is_file()) {
        let (lock, mut end) = take_end_with_channel_lock(root, &shared_dir, paths, run_id)?;
        read_lock = lock;
        if !end.taken {
            drop(end);
            drop(read_lock);
            return engine::print_run_gone(prefix, &seen);
        }
        let batch = end.take_batch();
        seen.extend(batch.text);
        seen_stops.extend(batch.stops);
        ended = true;
        end_hold = Some(end);
    }
    let events = seen;
    let mut out = Vec::new();
    out.extend_from_slice(prefix);
    out.extend_from_slice(&events);
    let mut printed_stops = seen_stops;
    for (id, state, stop) in &stops {
        let block = engine::render_stop_block(id, stop);
        let in_events = engine::bytes_contain(&events, &block);
        let Some(announced) = engine::in_run(paths, run_id, end_hold.as_ref(), || {
            Ok(engine::stop_block_announced(
                state,
                stop,
                &paths.events,
                &block,
            ))
        })?
        else {
            return engine::print_run_gone(prefix, &events);
        };
        if !announced && !in_events {
            out.extend_from_slice(&block);
            printed_stops.push(engine::StopRef {
                occurrence: stop.occurrence.clone(),
                id: id.to_string(),
            });
        }
    }
    let loop_cmd = String::from_utf8_lossy(loop_name).into_owned();
    let mut tail = Vec::new();
    if ended {
        tail.extend_from_slice(b"Next: none\n");
    } else if !stops.is_empty() {
        tail.extend_from_slice(&issue_table(root, blt_dir, &ids, loop_name));
        tail.extend_from_slice(
            format!("Next: answer each stop above, then run {loop_cmd} navigate cruise again\n")
                .as_bytes(),
        );
    } else {
        tail.extend_from_slice(&issue_table(root, blt_dir, &ids, loop_name));
        tail.extend_from_slice(format!("Next: run {loop_cmd} navigate cruise again\n").as_bytes());
    }
    let mut end_slot = end_hold;
    let (new_stop, warnings) = emit_cruise_with_shared(
        root,
        &shared_dir,
        read_lock.as_ref(),
        &out,
        &tail,
        |final_out| {
            if ended {
                engine::finish_cruise_end(end_slot.take().unwrap(), final_out, &printed_stops)
            } else {
                let mut stdout = io::stdout().lock();
                stdout.write_all(final_out)?;
                stdout.flush()?;
                drop(stdout);
                Ok(engine::record_in_run(paths, run_id, &printed_stops))
            }
        },
    )?;
    drop(end_slot);
    drop(read_lock);
    crate::navigate::channel::print_warnings(&warnings);
    if let Some(id) = new_stop
        && !*stop_signaled
    {
        *stop_signaled = true;
        signal::stop(signal_mode, &id);
    }
    if ended {
        signal::ended(signal_mode, "blt-loop");
    }
    Ok(0)
}

fn emit_shared(
    root: &Path,
    shared_dir: &crate::navigate::SharedDir,
    read_lock: Option<
        &Result<crate::navigate::channel::ReadLock, crate::navigate::channel::ChannelError>,
    >,
    head: &mut dyn FnMut(bool) -> Option<Vec<u8>>,
    tail: &[u8],
    finish_out: &mut dyn FnMut(&[u8]) -> io::Result<engine::Printed>,
) -> io::Result<(engine::Printed, Vec<String>)> {
    match shared_dir {
        crate::navigate::SharedDir::Unset => {
            let Some(mut final_out) = head(false) else {
                return Ok((engine::Printed::Moved, Vec::new()));
            };
            final_out.extend_from_slice(tail);
            Ok((finish_out(&final_out)?, Vec::new()))
        }
        crate::navigate::SharedDir::Unavailable(message, next) => {
            let Some(mut final_out) = head(false) else {
                return Ok((engine::Printed::Moved, Vec::new()));
            };
            final_out.extend_from_slice(b"--- shared messages ---\n\n");
            final_out.extend_from_slice(message);
            final_out.push(b'\n');
            final_out.extend_from_slice(next);
            final_out.push(b'\n');
            final_out.extend_from_slice(tail);
            Ok((finish_out(&final_out)?, Vec::new()))
        }
        crate::navigate::SharedDir::Ready(notes) => {
            let mut owned_lock = None;
            let lock = match read_lock {
                Some(Ok(lock)) => lock,
                Some(Err(error)) => {
                    let Some(mut final_out) = head(true) else {
                        return Ok((engine::Printed::Moved, Vec::new()));
                    };
                    final_out.extend_from_slice(b"--- shared messages ---\n\n");
                    final_out.extend_from_slice(error.message().as_bytes());
                    final_out.push(b'\n');
                    if let Some(next) = error.next() {
                        final_out.extend_from_slice(next.as_bytes());
                        final_out.push(b'\n');
                    }
                    final_out.extend_from_slice(tail);
                    return Ok((finish_out(&final_out)?, Vec::new()));
                }
                None => match crate::navigate::channel::lock_read(root) {
                    Ok(lock) => {
                        owned_lock = Some(lock);
                        owned_lock.as_ref().unwrap()
                    }
                    Err(error) => {
                        let Some(mut final_out) = head(true) else {
                            return Ok((engine::Printed::Moved, Vec::new()));
                        };
                        final_out.extend_from_slice(b"--- shared messages ---\n\n");
                        final_out.extend_from_slice(error.message().as_bytes());
                        final_out.push(b'\n');
                        if let Some(next) = error.next() {
                            final_out.extend_from_slice(next.as_bytes());
                            final_out.push(b'\n');
                        }
                        final_out.extend_from_slice(tail);
                        return Ok((finish_out(&final_out)?, Vec::new()));
                    }
                },
            };
            let mut write_attempted = false;
            let (result, warnings) =
                crate::navigate::channel::with_read_held(lock, notes, root, |snapshot| {
                    write_attempted = true;
                    let has_chan = !snapshot.messages.is_empty() || snapshot.older > 0;
                    let Some(mut final_out) = head(has_chan) else {
                        return Ok((false, engine::Printed::Moved));
                    };
                    if has_chan {
                        final_out.extend_from_slice(b"--- shared messages ---\n\n");
                        final_out.extend_from_slice(
                            format!("Unread foreign messages: {}\n", snapshot.messages.len())
                                .as_bytes(),
                        );
                        final_out.extend_from_slice(&crate::navigate::channel::format_messages(
                            &snapshot.messages,
                            snapshot.older,
                        ));
                    }
                    final_out.extend_from_slice(tail);
                    let printed = finish_out(&final_out)?;
                    Ok((matches!(printed, engine::Printed::Done(_)), printed))
                });
            drop(owned_lock);
            match result {
                Ok((_, _, printed)) => Ok((printed, warnings)),
                Err(error) if write_attempted => {
                    crate::navigate::channel::print_warnings(&warnings);
                    Err(io::Error::other(error.message()))
                }
                Err(error) => {
                    let Some(mut final_out) = head(true) else {
                        return Ok((engine::Printed::Moved, warnings));
                    };
                    final_out.extend_from_slice(b"--- shared messages ---\n\n");
                    final_out.extend_from_slice(error.message().as_bytes());
                    final_out.push(b'\n');
                    if let Some(next) = error.next() {
                        final_out.extend_from_slice(next.as_bytes());
                        final_out.push(b'\n');
                    }
                    final_out.extend_from_slice(tail);
                    Ok((finish_out(&final_out)?, warnings))
                }
            }
        }
    }
}

fn emit_cruise_with_shared(
    root: &Path,
    shared_dir: &crate::navigate::SharedDir,
    read_lock: Option<
        &Result<crate::navigate::channel::ReadLock, crate::navigate::channel::ChannelError>,
    >,
    prefix: &[u8],
    tail: &[u8],
    mut finish_out: impl FnMut(&[u8]) -> io::Result<Option<String>>,
) -> io::Result<(Option<String>, Vec<String>)> {
    let (printed, warnings) = emit_shared(
        root,
        shared_dir,
        read_lock,
        &mut |_| Some(prefix.to_vec()),
        tail,
        &mut |final_out| finish_out(final_out).map(engine::Printed::Done),
    )?;
    let new_stop = match printed {
        engine::Printed::Done(new_stop) => new_stop,
        _ => None,
    };
    Ok((new_stop, warnings))
}

fn has_stop_line(events: &[u8]) -> bool {
    text::lines(events).any(|line| line.starts_with(b"Stop: "))
}

fn ended_run_read(
    root: &Path,
    loop_name: &[u8],
    paths: &engine::CruisePaths,
    run_id: Option<&str>,
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<()> {
    let shared_dir = crate::navigate::channel_dir_for_root(root, loop_name);
    let head: &[u8] = b"";
    let (read_lock, mut end) = take_end_with_channel_lock(root, &shared_dir, paths, run_id)?;
    if !end.taken {
        let (_, warnings) = emit_cruise_with_shared(
            root,
            &shared_dir,
            read_lock.as_ref(),
            head,
            b"Next: none\n",
            |final_out| {
                let mut stdout = io::stdout().lock();
                stdout.write_all(final_out)?;
                stdout.flush()?;
                Ok(None)
            },
        )?;
        drop(end);
        drop(read_lock);
        crate::navigate::channel::print_warnings(&warnings);
        return Ok(());
    }
    let batch = end.take_batch();
    let stops = batch.stops;
    let mut end_slot = Some(end);
    let mut shown = head.to_vec();
    shown.extend_from_slice(&batch.text);
    let (new_stop, warnings) = emit_cruise_with_shared(
        root,
        &shared_dir,
        read_lock.as_ref(),
        &shown,
        b"Next: none\n",
        |final_out| engine::finish_cruise_end(end_slot.take().unwrap(), final_out, &stops),
    )?;
    drop(end_slot);
    drop(read_lock);
    crate::navigate::channel::print_warnings(&warnings);
    if let Some(id) = new_stop
        && !*stop_signaled
    {
        *stop_signaled = true;
        signal::stop(signal_mode, &id);
    }
    signal::ended(signal_mode, "blt-loop");
    Ok(())
}

fn read_ended_run(
    options: &Options,
    context: &CommandContext,
    run_id: Option<&str>,
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<()> {
    if !options.wait {
        return ended_run_read(
            context.root,
            context.loop_name,
            context.paths,
            run_id,
            signal_mode,
            stop_signaled,
        );
    }
    let shared_dir = crate::navigate::channel_dir_for_root(context.root, context.loop_name);
    let _channel_listen = match &shared_dir {
        crate::navigate::SharedDir::Ready(dir) => Some(
            crate::navigate::channel::begin_listen(dir, context.root).map_err(listen_refusal)?,
        ),
        _ => None,
    };
    let attached = Attached {
        paths: context.paths,
        run_id,
        mode: None,
    };
    wait_end_return(
        context.root,
        context.blt_dir,
        &attached,
        context.loop_name,
        b"",
        signal_mode,
        stop_signaled,
    )
    .map(|_| ())
}

fn run_profile_names(
    root: &Path,
    blt_dir: Option<&[u8]>,
    files: Option<&config::LoopFiles>,
) -> Vec<String> {
    if let Some(files) = files {
        return files.profile_names();
    }
    config::read_loop_files(root, blt_dir, "").profile_names()
}

struct RunDefaults {
    new_format: bool,
    has_supervisor: bool,
    has_default: bool,
    profile: String,
    profile_local: bool,
    why: String,
    table: String,
    rounds: String,
    sessions: String,
    run_rounds_set: bool,
    run_rounds: String,
    started: String,
    default_file: String,
    default_sources: String,
}

fn run_defaults(
    settings: &[(String, String)],
    default_table: &[u8],
    roles_table: &[u8],
) -> RunDefaults {
    let new_format = engine::setting_value(settings, "default_known") == "1";
    let file_text = engine::setting_value(settings, "file");
    if new_format {
        let table = String::from_utf8_lossy(default_table).into_owned();
        let profile =
            session_state::decode_profile_name(&engine::setting_value(settings, "default_profile"));
        let profile_local = engine::setting_value(settings, "default_profile_local") == "1";
        let why = engine::setting_value(settings, "default_why");
        let has_default = if settings.iter().any(|(key, _)| key == "default_set") {
            engine::setting_value(settings, "default_set") == "1"
        } else {
            !profile.is_empty() || !why.is_empty()
        };
        let saved_default_file = engine::setting_value(settings, "default_file");
        let default_file = if saved_default_file.is_empty() {
            file_text
        } else {
            saved_default_file
        };
        RunDefaults {
            new_format,
            has_supervisor: engine::setting_value(settings, "has_supervisor") == "1",
            has_default,
            profile,
            profile_local,
            why,
            table,
            rounds: engine::setting_value(settings, "default_rounds"),
            sessions: engine::setting_value(settings, "default_sessions"),
            run_rounds_set: engine::setting_value(settings, "run_rounds_set") == "1",
            run_rounds: engine::setting_value(settings, "run_rounds"),
            started: engine::setting_value(settings, "started"),
            default_file,
            default_sources: engine::setting_value(settings, "default_sources"),
        }
    } else {
        let table = String::from_utf8_lossy(roles_table).into_owned();
        let profile =
            session_state::decode_profile_name(&engine::setting_value(settings, "profile"));
        let why = engine::setting_value(settings, "profile_why");
        RunDefaults {
            new_format,
            has_supervisor: true,
            has_default: !profile.is_empty() || !why.is_empty(),
            profile,
            profile_local: false,
            why,
            table,
            rounds: engine::setting_value(settings, "rounds"),
            sessions: engine::setting_value(settings, "sessions"),
            run_rounds_set: true,
            run_rounds: engine::setting_value(settings, "rounds"),
            started: engine::setting_value(settings, "started"),
            default_file: file_text,
            default_sources: String::new(),
        }
    }
}

fn run_still_live(paths: &engine::CruisePaths, run_id: Option<&str>) -> io::Result<bool> {
    let live = engine::in_run(paths, run_id, None, || {
        Ok(paths.settings.is_file() && !paths.end.is_file())
    })?;
    Ok(live == Some(true))
}

fn changed_line(state: &SessionState, issue: &Issue, id: &str) -> io::Result<String> {
    let stop = engine::read_stop(state);
    let plain_stop = stop
        .as_ref()
        .is_some_and(|stop| !stop.is_question() && !engine::answer_path(state).is_file());
    let start = if plain_stop {
        "applies after the answer to the stop"
    } else {
        "applies from the next role"
    };
    let mut running = Vec::new();
    let mut waiting = Vec::new();
    for dir in state.session_dirs() {
        let info = dir.join("info");
        let role = issue::value(&info, "role").unwrap_or_default();
        let agent = issue::value(&info, "agent").unwrap_or_default();
        let label = engine::role_label(&role);
        if state.session_running(&dir) {
            running.push(format!("{label} ({agent})"));
        } else if state.question_pending(&issue.root, &dir) {
            waiting.push(format!("{label} ({agent})"));
        }
    }
    let mut parts = vec![start.to_string()];
    if !running.is_empty() {
        parts.push(format!("running: {}", running.join(", ")));
    }
    if !waiting.is_empty() {
        parts.push(format!("waits for an answer: {}", waiting.join(", ")));
    }
    Ok(format!("Changed: {id}: {}", parts.join("; ")))
}

fn option_role_keys(
    options: &[session::RoleOption],
    old_map: &std::collections::BTreeMap<String, Vec<String>>,
    new_map: &std::collections::BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    let mut add = |key: &str| {
        if !keys.iter().any(|item| item == key) {
            keys.push(key.to_string());
        }
    };
    for option in options {
        match option.role.as_str() {
            "lead" => {
                add("lead");
                add("contract-audit");
            }
            "audit" => {
                for map in [old_map, new_map] {
                    for key in map.keys() {
                        if key.starts_with("audit-") {
                            add(key);
                        }
                    }
                }
            }
            other => add(other),
        }
    }
    keys
}

struct PlannedAdd {
    issue: Issue,
    state: SessionState,
    combined: Vec<u8>,
    external: Option<engine::ExternalProgress>,
}

fn write_added_lines(out: &mut Vec<u8>, entries: &[(String, Option<&engine::ExternalProgress>)]) {
    let mut plain = Vec::new();
    for (id, external) in entries {
        if let Some(found) = external {
            out.extend_from_slice(
                format!(
                    "Added:   {id} ({}, round {}, in progress: {})\n",
                    role_label(&found.role),
                    found.round,
                    found.summary
                )
                .as_bytes(),
            );
        } else {
            plain.push(id.clone());
        }
    }
    if !plain.is_empty() {
        out.extend_from_slice(format!("Added:   {}\n", plain.join(", ")).as_bytes());
    }
}

struct PlannedChange {
    state: SessionState,
    combined: Vec<u8>,
    engine_bytes: Option<Vec<u8>>,
    stop_bytes: Option<Vec<u8>>,
    changed_line: String,
}

enum Outcome {
    Already(String),
    ClosedNotChanged(String),
    ClosedNotAdded(String),
    Changed(String),
    Add(String),
}

fn roles_denial(id: &str) -> u8 {
    let message =
        format!("the roles of {id} are not valid; a role-only change keeps its other roles");
    deny(message.as_bytes(), &[])
}

fn loop_tmp(path: &Path) -> std::path::PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".loop-tmp");
    std::path::PathBuf::from(value)
}

fn ids_bytes(ids: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for id in ids {
        out.extend_from_slice(id.as_bytes());
        out.push(b'\n');
    }
    out
}

fn new_start_check(
    paths: &engine::CruisePaths,
    to_add: &[Issue],
    end_taken: bool,
) -> io::Result<Result<(), usize>> {
    if paths.settings.is_file() && !paths.end.is_file() {
        return Err(retry());
    }
    if !end_taken && paths.end.is_file() {
        return Err(retry());
    }
    for (index, issue) in to_add.iter().enumerate() {
        if issue_is_busy(issue) {
            return Ok(Err(index));
        }
    }
    Ok(Ok(()))
}

enum Classified {
    Already(String),
    ClosedNotChanged(String),
    ClosedNotAdded(String),
    Change(Issue),
    Add(Issue),
}

struct CommandContext<'a> {
    root: &'a Path,
    blt_dir: Option<&'a [u8]>,
    paths: &'a engine::CruisePaths,
    loop_name: &'a [u8],
    self_path: &'a Path,
}

fn running_run(
    context: &CommandContext,
    options: &Options,
    files: Option<&config::LoopFiles>,
    run_id: Option<String>,
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<u8> {
    let root = context.root;
    let blt_dir = context.blt_dir;
    let paths = context.paths;
    let loop_name = context.loop_name;
    let optioned = options.profile.is_some() || !options.roles.is_empty();
    let named: Vec<(String, crate::json::J, bool)> = files
        .map(config::LoopFiles::merged_agents_with_source)
        .unwrap_or_default();
    let mut seen: Vec<String> = Vec::new();
    let mut loaded: Vec<Issue> = Vec::new();
    for typed in &options.ids {
        let issue = match load_issue(root, blt_dir, typed) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if seen.contains(&issue.id) {
            continue;
        }
        seen.push(issue.id.clone());
        loaded.push(issue);
    }
    let mut lock_ids: Vec<String> = loaded
        .iter()
        .filter(|issue| issue.status != "closed")
        .map(|issue| issue.id.clone())
        .collect();
    lock_ids.sort();
    lock_ids.dedup();
    let mut locks: Vec<engine::IssueLock> = Vec::new();
    for id in &lock_ids {
        let issue = loaded
            .iter()
            .find(|issue| &issue.id == id)
            .cloned()
            .unwrap();
        let state = SessionState::new(&issue);
        locks.push(engine::IssueLock::new(&state)?);
    }
    let Some(Some((queue_now, settings, default_table, roles_table))) =
        engine::in_run(paths, run_id.as_deref(), None, || {
            if !paths.settings.is_file() || paths.end.is_file() {
                return Ok(None);
            }
            engine::with_queue_lock(paths, || {
                (
                    engine::read_queue(paths),
                    read_settings(&paths.settings),
                    fs::read(paths.dir.join("default.table")).unwrap_or_default(),
                    fs::read(&paths.roles).unwrap_or_default(),
                )
            })
            .map(Some)
        })?
    else {
        return Err(retry());
    };
    let defaults = run_defaults(&settings, &default_table, &roles_table);
    engine::pause_at_gate("BLT_LOOP_TEST_ADD_SETTINGS_GATE");
    let (local_path, global_path) = match files {
        Some(files) => (files.local.path.clone(), files.global.path.clone()),
        None => {
            let local = if defaults.profile_local {
                defaults.default_file.as_bytes().to_vec()
            } else {
                config::local_loop_file_path(root, blt_dir).1
            };
            let global = if defaults.profile_local {
                config::loop_file_path().unwrap_or_default()
            } else {
                defaults.default_file.as_bytes().to_vec()
            };
            (local, global)
        }
    };
    let mut classified: Vec<Classified> = Vec::new();
    for issue in loaded {
        let id = issue.id.clone();
        if issue.status == "closed" {
            if queue_now.contains(&id) {
                if optioned {
                    classified.push(Classified::ClosedNotChanged(id));
                } else {
                    classified.push(Classified::Already(id));
                }
            } else {
                classified.push(Classified::ClosedNotAdded(id));
            }
            continue;
        }
        let fresh = match load_issue(root, blt_dir, &id) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        if queue_now.contains(&id) {
            if optioned {
                if fresh.status == "closed" {
                    classified.push(Classified::ClosedNotChanged(id));
                } else {
                    classified.push(Classified::Change(fresh));
                }
            } else {
                classified.push(Classified::Already(id));
            }
        } else if fresh.status == "closed" {
            classified.push(Classified::ClosedNotAdded(id));
        } else if let Some(code) = busy_issue(&fresh) {
            return Ok(code);
        } else {
            classified.push(Classified::Add(fresh));
        }
    }
    let mut outcomes: Vec<Outcome> = Vec::new();
    let mut planned_adds: Vec<PlannedAdd> = Vec::new();
    let mut planned_changes: std::collections::BTreeMap<String, PlannedChange> =
        std::collections::BTreeMap::new();
    for item in classified {
        match item {
            Classified::Already(id) => outcomes.push(Outcome::Already(id)),
            Classified::ClosedNotChanged(id) => outcomes.push(Outcome::ClosedNotChanged(id)),
            Classified::ClosedNotAdded(id) => outcomes.push(Outcome::ClosedNotAdded(id)),
            Classified::Add(issue) => {
                if options.profile.is_none() {
                    if defaults.new_format && defaults.has_supervisor && !defaults.has_default {
                        if !run_still_live(paths, run_id.as_deref())? {
                            return Err(retry());
                        }
                        let names = run_profile_names(root, blt_dir, files);
                        let message = format!(
                            "--profile: no default profile for the agent; profiles: {}",
                            names.join(", ")
                        );
                        return Ok(deny(message.as_bytes(), &[]));
                    }
                    if !session::valid_role_table(defaults.table.as_bytes()) {
                        if !run_still_live(paths, run_id.as_deref())? {
                            return Err(retry());
                        }
                        let mut next = b"Next: add with --profile NAME, or run ".to_vec();
                        next.extend_from_slice(loop_name);
                        next.extend_from_slice(b" navigate cruise stop and start the run again");
                        return Ok(deny(
                            b"the saved default roles of the run are not valid; no issue is added.",
                            &[next],
                        ));
                    }
                }
                let mut profile_used = defaults.profile.clone();
                let mut profile_local = defaults.profile_local;
                let mut why = defaults.why.clone();
                let mut base_table = defaults.table.clone();
                let mut choice_profile = None;
                let mut limit = if defaults.new_format {
                    if defaults.run_rounds_set {
                        defaults.run_rounds.clone()
                    } else if defaults.rounds.is_empty() {
                        "3".to_string()
                    } else {
                        defaults.rounds.clone()
                    }
                } else if defaults.rounds.is_empty() {
                    "3".to_string()
                } else {
                    defaults.rounds.clone()
                };
                let mut sessions = defaults.sessions.clone();
                let mut sources = config::RoleSources::decode(
                    &defaults.default_sources,
                    &base_table,
                    defaults.profile_local,
                );
                let (table_bytes, roles_path) = if optioned {
                    let Some(files) = files else {
                        return Ok(dispose_usage(loop_name));
                    };
                    let mut roles_path = defaults.default_file.as_bytes().to_vec();
                    if let Some(name) = options.profile.as_deref() {
                        let Some((parts, is_local)) = session::profile_parts_in(files, name) else {
                            let (message, lines) = files.missing_profile_refusal(name, loop_name);
                            return Ok(deny(&message, &lines));
                        };
                        base_table = parts.table.clone();
                        sources = parts.sources.clone();
                        limit = if defaults.new_format && defaults.run_rounds_set {
                            defaults.run_rounds.clone()
                        } else if !defaults.new_format {
                            limit
                        } else {
                            parts.rounds.clone().unwrap_or_else(|| "3".to_string())
                        };
                        sessions = parts.sessions.clone().unwrap_or_default();
                        profile_used = name.to_string();
                        profile_local = is_local;
                        roles_path = files.profile_file_path(is_local).to_vec();
                        why = "--profile".to_string();
                        if !defaults.has_default
                            || defaults.profile != name
                            || defaults.profile_local != is_local
                        {
                            choice_profile = Some(name.to_string());
                        }
                    }
                    let no_agents_message = files.no_agents_message();
                    let table = match session::resolve_role_options(
                        &base_table,
                        &mut sources,
                        &options.roles,
                        &named,
                        &no_agents_message,
                        loop_name,
                    ) {
                        Ok(table) => table,
                        Err((message, lines)) => return Ok(deny(&message, &lines)),
                    };
                    let choice = session::apply_options_to_choice(
                        session::Choice {
                            profile: choice_profile,
                            roles: Vec::new(),
                        },
                        &options.roles,
                        true,
                    );
                    let table_bytes = session::append_choice(table.as_bytes(), &choice);
                    let agents = session::table_agents(&table);
                    if let Some((message, lines)) = config::agent_problems_refusal(
                        &agents,
                        &sources,
                        &local_path,
                        &global_path,
                        &issue.root,
                        loop_name,
                    ) {
                        return Ok(deny(&message, &lines));
                    }
                    (table_bytes, roles_path)
                } else {
                    let table = session::build_table(&session::table_map(&base_table));
                    let choice = session::Choice::default();
                    let table_bytes = session::append_choice(table.as_bytes(), &choice);
                    let agents = session::table_agents(&table);
                    if let Some((message, lines)) = config::agent_problems_refusal(
                        &agents,
                        &sources,
                        &local_path,
                        &global_path,
                        &issue.root,
                        loop_name,
                    ) {
                        return Ok(deny(&message, &lines));
                    }
                    (table_bytes, defaults.default_file.as_bytes().to_vec())
                };
                let mut add_settings = Vec::new();
                session_state::put_setting(&mut add_settings, "state", "running");
                session_state::put_setting(&mut add_settings, "kind", "cruise");
                session_state::put_setting(&mut add_settings, "engine", "1");
                session_state::put_setting(&mut add_settings, "profile", &profile_used);
                session_state::put_setting(&mut add_settings, "why", &why);
                if profile_local {
                    session_state::put_setting(&mut add_settings, "profile_local", "1");
                }
                if let Some(encoded) = sources.encode(profile_local) {
                    session_state::put_setting(&mut add_settings, "sources", &encoded);
                }
                session_state::put_setting(
                    &mut add_settings,
                    "file",
                    &String::from_utf8_lossy(&roles_path),
                );
                session_state::put_setting(&mut add_settings, "limit", &limit);
                session_state::put_setting(&mut add_settings, "base", &issue.rounds.to_string());
                session_state::put_setting(&mut add_settings, "audits", &limit);
                session_state::put_setting(&mut add_settings, "started", &defaults.started);
                if let Some(run_id) = run_id.as_deref() {
                    session_state::put_setting(&mut add_settings, "run-id", run_id);
                }
                if !sessions.is_empty() {
                    session_state::put_setting(&mut add_settings, "sessions", &sessions);
                }
                let combined = session_state::build_combined(&table_bytes, &add_settings);
                let state = SessionState::new(&issue);
                let external =
                    engine::external_next_role_in_progress(&issue, &state, &table_bytes, loop_name);
                let id = issue.id.clone();
                outcomes.push(Outcome::Add(id));
                planned_adds.push(PlannedAdd {
                    issue,
                    state,
                    combined,
                    external,
                });
            }
            Classified::Change(fresh) => {
                let id = fresh.id.clone();
                let state = SessionState::new(&fresh);
                let Some(files) = files else {
                    return Ok(dispose_usage(loop_name));
                };
                let (
                    base_table,
                    mut sources,
                    choice_seed,
                    sessions_update,
                    profile_changed,
                    profile_local_update,
                    old_map,
                ) = if let Some(name) = options.profile.as_deref() {
                    let Some((parts, is_local)) = session::profile_parts_in(files, name) else {
                        let (message, lines) = files.missing_profile_refusal(name, loop_name);
                        return Ok(deny(&message, &lines));
                    };
                    let current_bytes = state.roles_bytes().unwrap_or_default();
                    let old_map = session::table_map(&String::from_utf8_lossy(&current_bytes));
                    let own_profile = if defaults.has_default
                        && defaults.profile == name
                        && defaults.profile_local == is_local
                    {
                        None
                    } else {
                        Some(name.to_string())
                    };
                    (
                        parts.table.clone(),
                        parts.sources.clone(),
                        session::Choice {
                            profile: own_profile,
                            roles: Vec::new(),
                        },
                        Some(parts.sessions.clone().unwrap_or_default()),
                        true,
                        Some(is_local),
                        old_map,
                    )
                } else {
                    let current_bytes = match state.roles_bytes() {
                        Ok(bytes) => bytes,
                        Err(_) => return Ok(roles_denial(&id)),
                    };
                    if !session::valid_role_table(&current_bytes) {
                        return Ok(roles_denial(&id));
                    }
                    let current_text = String::from_utf8_lossy(&current_bytes).into_owned();
                    let old_map = session::table_map(&current_text);
                    let current_table = session::build_table(&old_map);
                    let current_local = state.run_value("profile_local").as_deref() == Some("1");
                    let current_sources = state.run_value("sources").unwrap_or_default();
                    let sources = config::RoleSources::decode(
                        &current_sources,
                        &current_table,
                        current_local,
                    );
                    let current_choice = session::choice_from_bytes(&current_bytes);
                    (
                        current_table,
                        sources,
                        current_choice,
                        None,
                        false,
                        None,
                        old_map,
                    )
                };
                let no_agents_message = files.no_agents_message();
                let table_rows = match session::resolve_role_options(
                    &base_table,
                    &mut sources,
                    &options.roles,
                    &named,
                    &no_agents_message,
                    loop_name,
                ) {
                    Ok(table) => table,
                    Err((message, lines)) => return Ok(deny(&message, &lines)),
                };
                let choice = if profile_changed {
                    session::apply_options_to_choice(choice_seed, &options.roles, true)
                } else {
                    session::apply_options_to_choice(choice_seed, &options.roles, false)
                };
                let changed_keys = if profile_changed {
                    let new_map = session::table_map(&table_rows);
                    let mut keys = Vec::new();
                    for key in old_map.keys().chain(new_map.keys()) {
                        if !keys.contains(key) {
                            keys.push(key.clone());
                        }
                    }
                    keys
                } else {
                    let new_map = session::table_map(&table_rows);
                    option_role_keys(&options.roles, &old_map, &new_map)
                };
                let table_bytes = session::append_choice(table_rows.as_bytes(), &choice);
                let agents = session::table_agents(&table_rows);
                if let Some((message, lines)) = config::agent_problems_refusal(
                    &agents,
                    &sources,
                    &local_path,
                    &global_path,
                    &fresh.root,
                    loop_name,
                ) {
                    return Ok(deny(&message, &lines));
                }
                let changed = changed_line(&state, &fresh, &id)?;
                let stop_bytes = engine::refreshed_preparation_stop_bytes(&state, &table_bytes)?;
                let mut settings = state.settings();
                let effective_local = profile_local_update
                    .unwrap_or_else(|| state.run_value("profile_local").as_deref() == Some("1"));
                if let Some(name) = options.profile.as_deref() {
                    let file_path = files.profile_file_path(effective_local);
                    session_state::put_setting(&mut settings, "profile", name);
                    session_state::put_setting(&mut settings, "why", "--profile");
                    session_state::put_setting(
                        &mut settings,
                        "profile_local",
                        if effective_local { "1" } else { "" },
                    );
                    session_state::put_setting(
                        &mut settings,
                        "file",
                        &String::from_utf8_lossy(file_path),
                    );
                    session_state::put_setting(
                        &mut settings,
                        "sessions",
                        sessions_update.as_deref().unwrap_or(""),
                    );
                }
                session_state::put_setting(
                    &mut settings,
                    "sources",
                    sources.encode(effective_local).as_deref().unwrap_or(""),
                );
                let combined = session_state::build_combined(&table_bytes, &settings);
                let engine_bytes = if profile_changed {
                    let (bytes, _) = engine::cleared_waits(&state, true, &[]);
                    Some(bytes)
                } else {
                    let (bytes, changed) = engine::cleared_waits(&state, false, &changed_keys);
                    changed.then_some(bytes)
                };
                outcomes.push(Outcome::Changed(id.clone()));
                planned_changes.insert(
                    id,
                    PlannedChange {
                        state,
                        combined,
                        engine_bytes,
                        stop_bytes,
                        changed_line: changed,
                    },
                );
            }
        }
    }
    let change_writes = |writes: &mut Vec<session_state::PendingWrite>| {
        for change in planned_changes.values() {
            writes.extend(session_state::state_write_plan(
                &change.state,
                &change.combined,
            ));
            if let Some(bytes) = &change.engine_bytes {
                let path = engine::progress_file(&change.state);
                writes.push(session_state::PendingWrite {
                    temp: loop_tmp(&path),
                    path,
                    content: session_state::WriteContent::Bytes(bytes.clone()),
                });
            }
            if let Some(bytes) = &change.stop_bytes {
                let path = engine::stop_path(&change.state);
                writes.push(session_state::PendingWrite {
                    temp: loop_tmp(&path),
                    path,
                    content: session_state::WriteContent::Bytes(bytes.clone()),
                });
            }
        }
    };
    let mut added_entries: Vec<(String, Option<engine::ExternalProgress>)> = Vec::new();
    let Some(moved) = engine::in_run(paths, run_id.as_deref(), None, || {
        engine::with_queue_lock(paths, || -> io::Result<Vec<session_state::Aside>> {
            if !paths.settings.is_file() || paths.end.is_file() {
                return Err(retry());
            }
            let queue = engine::read_queue(paths);
            let mut roster = engine::read_roster(paths);
            let mut active: Vec<&PlannedAdd> = Vec::new();
            let mut queue_final = queue.clone();
            for planned in &planned_adds {
                let id = &planned.issue.id;
                if queue.contains(id) {
                    for outcome in outcomes.iter_mut() {
                        if let Outcome::Add(found) = outcome
                            && found == id
                        {
                            *outcome = Outcome::Already(id.clone());
                        }
                    }
                } else {
                    queue_final.push(id.clone());
                    if !roster.contains(id) {
                        roster.push(id.clone());
                    }
                    added_entries.push((id.clone(), planned.external.clone()));
                    active.push(planned);
                }
            }
            let mut writes = Vec::new();
            let mut aside = Vec::new();
            for planned in &active {
                writes.extend(session_state::state_write_plan(
                    &planned.state,
                    &planned.combined,
                ));
                aside.extend(engine::issue_run_paths(&planned.state));
            }
            change_writes(&mut writes);
            if !active.is_empty() {
                writes.push(session_state::PendingWrite {
                    temp: loop_tmp(&paths.queue),
                    path: paths.queue.clone(),
                    content: session_state::WriteContent::Bytes(ids_bytes(&queue_final)),
                });
                writes.push(session_state::PendingWrite {
                    temp: loop_tmp(&paths.roster),
                    path: paths.roster.clone(),
                    content: session_state::WriteContent::Bytes(ids_bytes(&roster)),
                });
            }
            session_state::publish_writes(&writes, &aside)
        })
    })?
    else {
        return Err(retry());
    };
    let moved = moved?;
    session_state::drop_aside(&moved);
    drop(locks);
    let mut prefix = Vec::new();
    if optioned {
        for outcome in &outcomes {
            match outcome {
                Outcome::ClosedNotChanged(id) => {
                    prefix.extend_from_slice(format!("Closed, not changed: {id}\n").as_bytes());
                }
                Outcome::Changed(id) => {
                    if let Some(change) = planned_changes.get(id) {
                        prefix.extend_from_slice(change.changed_line.as_bytes());
                        prefix.push(b'\n');
                    }
                }
                Outcome::ClosedNotAdded(id) => {
                    prefix.extend_from_slice(format!("Closed, not added: {id}\n").as_bytes());
                }
                Outcome::Add(_) => {}
                Outcome::Already(id) => {
                    prefix.extend_from_slice(format!("Already in the run: {id}\n").as_bytes());
                }
            }
        }
        if !added_entries.is_empty() {
            let entries: Vec<(String, Option<&engine::ExternalProgress>)> = added_entries
                .iter()
                .map(|(id, ext)| (id.clone(), ext.as_ref()))
                .collect();
            write_added_lines(&mut prefix, &entries);
        }
    } else {
        for outcome in &outcomes {
            if let Outcome::Already(id) = outcome {
                prefix.extend_from_slice(format!("Already in the run: {id}\n").as_bytes());
            }
        }
        for outcome in &outcomes {
            if let Outcome::ClosedNotAdded(id) = outcome {
                prefix.extend_from_slice(format!("Closed, not added: {id}\n").as_bytes());
            }
        }
        if !added_entries.is_empty() {
            let entries: Vec<(String, Option<&engine::ExternalProgress>)> = added_entries
                .iter()
                .map(|(id, ext)| (id.clone(), ext.as_ref()))
                .collect();
            write_added_lines(&mut prefix, &entries);
        }
    }
    if !engine::ensure_cruise_driver(root, blt_dir, run_id.as_deref())? {
        return if options.wait {
            wait_gone(&prefix)
        } else {
            engine::print_run_gone(&prefix, &[])
        };
    }
    wait_cruise(
        root,
        blt_dir,
        Attached {
            paths,
            run_id: run_id.as_deref(),
            mode: wait_mode(options, loop_name),
        },
        loop_name,
        &prefix,
        signal_mode,
        stop_signaled,
    )
}

fn dispose_usage(loop_name: &[u8]) -> u8 {
    let _ = loop_name;
    deny(USAGE, &[])
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Some((first, rest)) = args.split_first() else {
        return crate::refuse(USAGE, None);
    };
    if first.as_encoded_bytes() != b"cruise" {
        return crate::refuse(USAGE, None);
    }
    if rest
        .first()
        .is_some_and(|arg| arg.as_encoded_bytes() == b"stop")
    {
        return stop_command(&rest[1..], self_path);
    }
    let options = match parse_options(rest) {
        Ok(options) => options,
        Err(code) => return Ok(code),
    };
    if options.wake.is_some() && !options.wait {
        return Ok(deny(
            b"--wake works only with --wait.",
            &[b"Next: blt-loop navigate cruise --wait --wake MINUTES|off".to_vec()],
        ));
    }
    let optioned = options.profile.is_some() || !options.roles.is_empty();
    if optioned && options.ids.is_empty() {
        return Ok(deny(b"--profile and --role need an ID.", &[]));
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let loop_name = issue::loop_name(self_path);
    let signal_mode = config::read_loop_file(&root, "").signal_mode();
    let paths = engine::CruisePaths::new(&root);
    let mut stop_signaled = false;
    let mut early_file: Option<config::LoopFiles> = None;
    if optioned {
        let files = config::read_loop_files(
            &root,
            blt_dir.as_deref(),
            options.profile.as_deref().unwrap_or(""),
        );
        if let Some((message, lines)) = files.problems_refusal(&loop_name) {
            return Ok(deny(&message, &lines));
        }
        if let Some(name) = options.profile.as_deref() {
            if !files.has_supervisor() {
                let (message, lines) = files.no_supervisor_for_profile(&loop_name);
                return Ok(deny(&message, &lines));
            }
            if files.find_profile(name).is_none() {
                let (message, lines) = files.missing_profile_refusal(name, &loop_name);
                return Ok(deny(&message, &lines));
            }
        }
        let named = files.merged_agents_with_source();
        let no_agents_message = files.no_agents_message();
        let mut ignored_sources = config::RoleSources::default();
        if !options.roles.is_empty()
            && let Err((message, lines)) = session::resolve_role_options(
                "",
                &mut ignored_sources,
                &options.roles,
                &named,
                &no_agents_message,
                &loop_name,
            )
        {
            return Ok(deny(&message, &lines));
        }
        early_file = Some(files);
    }
    let context = CommandContext {
        root: &root,
        blt_dir: blt_dir.as_deref(),
        paths: &paths,
        loop_name: &loop_name,
        self_path,
    };
    let mut tries = 0;
    loop {
        match attempt(
            &options,
            &context,
            early_file.as_ref(),
            signal_mode,
            &mut stop_signaled,
        ) {
            Err(error) if is_retry(&error) && tries < 5 => tries += 1,
            Err(error) if is_retry(&error) => {
                return Ok(deny(
                    b"the cruise run changed while the command waited; run it again.",
                    &[],
                ));
            }
            other => return other,
        }
    }
}

fn attempt(
    options: &Options,
    context: &CommandContext,
    early_file: Option<&config::LoopFiles>,
    signal_mode: SignalMode,
    stop_signaled: &mut bool,
) -> io::Result<u8> {
    let root = context.root;
    let blt_dir = context.blt_dir;
    let paths = context.paths;
    let loop_name = context.loop_name;
    let self_path = context.self_path;
    let seen_run_id = engine::read_run_id(paths);
    let ended_pending = paths.end.is_file();
    if ended_pending && options.ids.is_empty() {
        engine::pause_at_gate("BLT_LOOP_TEST_END_CHECK_GATE");
        read_ended_run(
            options,
            context,
            seen_run_id.as_deref(),
            signal_mode,
            stop_signaled,
        )?;
        return Ok(0);
    }
    let run_exists = paths.settings.is_file() && !paths.end.is_file();
    if run_exists {
        let forbidden =
            options.parallel.is_some() || options.rounds.is_some() || options.allow_peak;
        if forbidden {
            let message =
                b"a cruise run is running; --parallel, --rounds and --allow-peak apply to a new run.";
            let mut next = b"Next: run ".to_vec();
            next.extend_from_slice(loop_name);
            next.extend_from_slice(
                b" navigate cruise again with no options, or blt-loop navigate cruise stop",
            );
            return Ok(deny(message, &[next]));
        }
        let run_id = engine::read_run_id(paths);
        if !options.ids.is_empty() {
            return running_run(
                context,
                options,
                early_file,
                run_id,
                signal_mode,
                stop_signaled,
            );
        }
        if !engine::ensure_cruise_driver(root, blt_dir, run_id.as_deref())? {
            return if options.wait {
                wait_gone(&[])
            } else {
                engine::print_run_gone(&[], &[])
            };
        }
        return wait_cruise(
            root,
            blt_dir,
            Attached {
                paths,
                run_id: run_id.as_deref(),
                mode: wait_mode(options, loop_name),
            },
            loop_name,
            &[],
            signal_mode,
            stop_signaled,
        );
    }
    if options.ids.is_empty() {
        return Ok(no_run_refusal(root, loop_name));
    }
    let project = config::read_project(root, blt_dir);
    if !project.problems.is_empty() {
        let mut message = project.shown.clone();
        message.extend_from_slice(b" is not valid:");
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(loop_name);
        next.extend_from_slice(b" config, or corrects the section by hand");
        return Ok(deny(&message, &[project.problems.clone(), next]));
    }
    let loaded;
    let files: &config::LoopFiles = if let Some(files) = early_file {
        files
    } else {
        loaded = config::read_loop_files(root, blt_dir, options.profile.as_deref().unwrap_or(""));
        &loaded
    };
    if let Some((message, lines)) = files.problems_refusal(loop_name) {
        return Ok(deny(&message, &lines));
    }
    engine::pause_at_gate("BLT_LOOP_TEST_FRESH_ISSUE_GATE");
    let mut to_add = Vec::new();
    let mut closed = Vec::new();
    let mut seen = Vec::new();
    for typed in &options.ids {
        let issue = match load_issue(root, blt_dir, typed) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        let id = issue.id.clone();
        if seen.contains(&id) {
            continue;
        }
        seen.push(id.clone());
        if issue.status == "closed" {
            closed.push(id);
            continue;
        }
        if issue_is_busy(&issue) {
            let live = {
                let _guard = engine::lock_cruise_end(paths)?;
                paths.settings.is_file() && !paths.end.is_file()
            };
            if live {
                return Err(retry());
            }
            return Ok(busy_issue_denial(&issue));
        }
        to_add.push(issue);
    }
    let mut out_header = Vec::new();
    for id in &closed {
        out_header.extend_from_slice(format!("Closed, not added: {id}\n").as_bytes());
    }
    if to_add.is_empty() {
        if ended_pending {
            read_ended_run(
                options,
                context,
                seen_run_id.as_deref(),
                signal_mode,
                stop_signaled,
            )?;
        }
        let mut stdout = io::stdout().lock();
        if options.wait && !ended_pending {
            stdout.write_all(b"Reason: closed\n")?;
        }
        stdout.write_all(&out_header)?;
        stdout.write_all(b"Next: none\n")?;
        stdout.flush()?;
        return Ok(0);
    }
    let chosen_profile = options.profile.clone();
    let first_run = Run::from_issue(to_add[0].clone(), self_path);
    let roles = match session::choose_roles(
        &first_run,
        files,
        chosen_profile.as_deref(),
        &options.roles,
        b"Next: install what is missing, then run this command again",
        Form::Cruise,
    ) {
        Ok(roles) => roles,
        Err(code) => return Ok(code),
    };
    let limit = options
        .rounds
        .clone()
        .or_else(|| roles.rounds.clone())
        .unwrap_or_else(|| "3".to_string());
    let parallel = options
        .parallel
        .clone()
        .or_else(|| roles.parallel.clone())
        .unwrap_or_else(|| "1".to_string());
    let parallel_source = if options.parallel.is_some() {
        "--parallel".to_string()
    } else if roles.parallel.is_some() {
        format!("profile {}", roles.chosen)
    } else {
        "default".to_string()
    };
    let rounds_source = if options.rounds.is_some() {
        "--rounds".to_string()
    } else if roles.rounds.is_some() {
        format!("profile {}", roles.chosen)
    } else {
        "default".to_string()
    };
    let has_supervisor = files.has_supervisor();
    let starter_agent = session::own_agent();
    let default_resolved = files.resolve_default(&starter_agent);
    let default_parts = default_resolved
        .as_ref()
        .and_then(|(name, _, _)| session::profile_parts_in(files, name));
    let default_table = if let Some((parts, _)) = &default_parts {
        session::build_table(&session::table_map(&parts.table))
    } else if !has_supervisor {
        session::build_table(&session::table_map(&String::from_utf8_lossy(&roles.table)))
    } else {
        String::new()
    };
    let started = billet::clock::now_iso();
    let run_id = engine::new_run_id();
    let ids: Vec<String> = to_add.iter().map(|issue| issue.id.clone()).collect();
    let added_external: Vec<(String, Option<engine::ExternalProgress>)> = to_add
        .iter()
        .map(|issue| {
            let state = SessionState::new(issue);
            let ext =
                engine::external_next_role_in_progress(issue, &state, &roles.table, loop_name);
            (issue.id.clone(), ext)
        })
        .collect();
    let default_profile = default_resolved
        .as_ref()
        .map(|(name, _, _)| name.clone())
        .unwrap_or_default();
    let default_why = default_resolved
        .as_ref()
        .map(|(_, why, _)| why.clone())
        .unwrap_or_default();
    let default_profile_local = default_resolved
        .as_ref()
        .is_some_and(|(_, _, is_local)| *is_local);
    let default_present = default_resolved.is_some();
    let default_rounds = default_parts
        .as_ref()
        .and_then(|(parts, _)| parts.rounds.clone())
        .unwrap_or_default();
    let default_sessions = default_parts
        .as_ref()
        .and_then(|(parts, _)| parts.sessions.clone())
        .unwrap_or_default();
    let default_file = if default_present {
        String::from_utf8_lossy(files.profile_file_path(default_profile_local)).into_owned()
    } else {
        String::new()
    };
    let default_sources = default_parts
        .as_ref()
        .and_then(|(parts, _)| parts.sources.encode(default_profile_local))
        .unwrap_or_default();
    let mut settings = vec![
        ("started".to_string(), started.clone()),
        (
            "profile".to_string(),
            session_state::encode_profile_name(&roles.chosen),
        ),
        ("profile_why".to_string(), roles.why.clone()),
        (
            "file".to_string(),
            String::from_utf8_lossy(&roles.file).into_owned(),
        ),
        ("parallel".to_string(), parallel.clone()),
        ("rounds".to_string(), limit.clone()),
        (
            "sessions".to_string(),
            roles.sessions.clone().unwrap_or_default(),
        ),
        (
            "allow_peak".to_string(),
            if options.allow_peak { "1" } else { "0" }.to_string(),
        ),
        ("default_known".to_string(), "1".to_string()),
        (
            "default_set".to_string(),
            if default_present { "1" } else { "0" }.to_string(),
        ),
        (
            "default_profile".to_string(),
            session_state::encode_profile_name(&default_profile),
        ),
        ("default_why".to_string(), default_why.clone()),
        ("default_rounds".to_string(), default_rounds),
        ("default_sessions".to_string(), default_sessions),
        (
            "has_supervisor".to_string(),
            if has_supervisor { "1" } else { "0" }.to_string(),
        ),
        ("agent".to_string(), starter_agent),
        (
            "run_rounds".to_string(),
            options.rounds.clone().unwrap_or_default(),
        ),
        (
            "run_rounds_set".to_string(),
            if options.rounds.is_some() { "1" } else { "0" }.to_string(),
        ),
    ];
    if default_profile_local {
        settings.push(("default_profile_local".to_string(), "1".to_string()));
    }
    if !default_file.is_empty() {
        settings.push(("default_file".to_string(), default_file));
    }
    if !default_sources.is_empty() {
        settings.push(("default_sources".to_string(), default_sources));
    }
    let mut lock_order: Vec<&Issue> = to_add.iter().collect();
    lock_order.sort_by(|a, b| a.id.cmp(&b.id));
    let mut locks: Vec<engine::IssueLock> = Vec::new();
    for issue in &lock_order {
        locks.push(engine::IssueLock::new(&SessionState::new(issue))?);
    }
    let default_table_path = paths.dir.join("default.table");
    let (read_guard, end_guard) = engine::lock_cruise_end_for_replace(paths)?;
    let precheck = engine::with_queue_lock(paths, || {
        new_start_check(paths, &to_add, paths.end.is_file())
    })??;
    if let Err(index) = precheck {
        return Ok(busy_issue_denial(&to_add[index]));
    }
    let mut old_end = engine::cruise_end_with_lock(paths, &paths.offset, end_guard)?;
    old_end.release_events();
    let mut old_stops = Vec::new();
    if old_end.taken {
        engine::pause_at_gate("BLT_LOOP_TEST_START_OUTPUT_GATE");
        let batch = old_end.take_batch();
        old_stops = batch.stops;
        let mut out = if options.wait {
            format!(
                "Reason: {}\n",
                return_reasons(&batch.text, false, true, false, &[]).join(", ")
            )
            .into_bytes()
        } else {
            Vec::new()
        };
        out.extend_from_slice(&batch.text);
        out.extend_from_slice(b"Next: none\n");
        engine::write_cruise_end_output(&out)?;
    }
    let Some(published) = engine::in_run(paths, old_end.run_id(), Some(&old_end), || {
        engine::with_queue_lock(
            paths,
            || -> io::Result<Result<Vec<session_state::Aside>, u8>> {
                if let Err(index) = new_start_check(paths, &to_add, old_end.taken)? {
                    return Ok(Err(busy_issue_denial(&to_add[index])));
                }
                fs::create_dir_all(&paths.dir)?;
                let mut writes = Vec::new();
                let mut aside = Vec::new();
                for issue in &to_add {
                    let state = SessionState::new(issue);
                    let combined = engine::issue_state_bytes(
                        issue,
                        "cruise",
                        &roles.table,
                        &roles,
                        &limit,
                        &started,
                        Some(&run_id),
                    );
                    writes.extend(session_state::state_write_plan(&state, &combined));
                    aside.extend(engine::issue_run_paths(&state));
                }
                let bytes_write = |path: &Path, bytes: Vec<u8>| session_state::PendingWrite {
                    temp: loop_tmp(path),
                    path: path.to_path_buf(),
                    content: session_state::WriteContent::Bytes(bytes),
                };
                writes.push(bytes_write(&paths.roles, roles.table.clone()));
                if default_table.is_empty() {
                    aside.push(default_table_path.clone());
                } else {
                    writes.push(bytes_write(
                        &default_table_path,
                        default_table.as_bytes().to_vec(),
                    ));
                }
                writes.push(bytes_write(&paths.queue, ids_bytes(&ids)));
                writes.push(bytes_write(&paths.roster, ids_bytes(&ids)));
                writes.push(bytes_write(
                    &paths.settings,
                    engine::settings_bytes(&settings),
                ));
                writes.push(bytes_write(
                    &paths.run_id,
                    format!("{run_id}\n").into_bytes(),
                ));
                aside.extend([
                    paths.events.clone(),
                    paths.offset.clone(),
                    paths.dir.join("stop-shown"),
                    paths.end.clone(),
                    paths.pid.clone(),
                ]);
                session_state::publish_writes(&writes, &aside).map(Ok)
            },
        )
    })?
    else {
        return Err(retry());
    };
    let published = published?;
    let moved = match published {
        Ok(moved) => moved,
        Err(code) => return Ok(code),
    };
    let end_replaced = moved.iter().any(|item| item.from == paths.end);
    let shown_aside = session_state::aside_path(&paths.dir.join("stop-shown"));
    let new_stop = if end_replaced {
        let stop = engine::record_shown_aside(&shown_aside, &paths.stop_shown_guard, &old_stops);
        let _ = fs::remove_file(&shown_aside);
        stop
    } else {
        None
    };
    session_state::drop_aside(&moved);
    drop(old_end);
    drop(read_guard);
    drop(locks);
    if end_replaced {
        if let Some(id) = new_stop
            && !*stop_signaled
        {
            *stop_signaled = true;
            signal::stop(signal_mode, &id);
        }
        signal::ended(signal_mode, "blt-loop");
    }
    let mut header = Vec::new();
    header.extend_from_slice(
        format!(
            "Run:     cruise started {}; at the same time: {parallel} ({parallel_source}); review rounds: {limit} ({rounds_source})\n",
            pretty_time(&started)
        )
        .as_bytes(),
    );
    if has_supervisor {
        if default_present {
            let local_mark = if default_profile_local {
                " (local)"
            } else {
                ""
            };
            let why = if default_why.is_empty() {
                String::new()
            } else {
                format!(" ({default_why})")
            };
            header.extend_from_slice(
                format!("Profile: {default_profile}{local_mark}{why}\n").as_bytes(),
            );
        } else {
            header.extend_from_slice(b"Profile: no default; an added issue needs --profile\n");
        }
    } else {
        let agent = text::lines(&roles.table)
            .next()
            .and_then(|line| line.split(|b| *b == b'\t').nth(1))
            .unwrap_or_default();
        header.extend_from_slice(b"Profile: none: every role runs in ");
        header.extend_from_slice(agent);
        header.extend_from_slice(b" with its default model and effort\n");
    }
    header.extend_from_slice(
        b"Stops:   the navigator answers within its work contract; else it asks the person\n",
    );
    let added_refs: Vec<(String, Option<&engine::ExternalProgress>)> = added_external
        .iter()
        .map(|(id, ext)| (id.clone(), ext.as_ref()))
        .collect();
    write_added_lines(&mut header, &added_refs);
    let mut prefix = out_header;
    prefix.extend_from_slice(&header);
    if !engine::ensure_cruise_driver(root, blt_dir, Some(&run_id))? {
        return if options.wait {
            wait_gone(&prefix)
        } else {
            engine::print_run_gone(&prefix, &[])
        };
    }
    wait_cruise(
        root,
        blt_dir,
        Attached {
            paths,
            run_id: Some(&run_id),
            mode: wait_mode(options, loop_name),
        },
        loop_name,
        &prefix,
        signal_mode,
        stop_signaled,
    )
}

fn stop_command(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let mut ids = Vec::new();
    for arg in args {
        let bytes = arg.as_encoded_bytes();
        if bytes.starts_with(b"-") || bytes.is_empty() {
            return Ok(deny(
                USAGE,
                &[b"Next: blt-loop navigate cruise stop [ID...]".to_vec()],
            ));
        }
        ids.push(String::from_utf8_lossy(bytes).into_owned());
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let loop_name = issue::loop_name(self_path);
    let paths = engine::CruisePaths::new(&root);
    if !paths.settings.is_file() || paths.end.is_file() {
        let mut next = b"Next: run ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" navigate cruise ID...");
        return Ok(deny(b"no cruise run is running.", &[next]));
    }
    let run_id = engine::read_run_id(&paths);
    let stop_all = ids.is_empty();
    let given = if stop_all {
        Vec::new()
    } else {
        let mut given = Vec::new();
        for typed in &ids {
            let issue = match load_issue(&root, blt_dir.as_deref(), typed) {
                Ok(issue) => issue,
                Err(code) => return Ok(code),
            };
            if !given.contains(&issue.id) {
                given.push(issue.id);
            }
        }
        given
    };
    let Some(queue) = engine::queue_in_run(&paths, run_id.as_deref(), None)? else {
        return engine::print_run_gone(&[], &[]);
    };
    let targets: Vec<String> = if stop_all {
        queue
    } else {
        given
            .iter()
            .filter(|id| queue.contains(id))
            .cloned()
            .collect()
    };
    let mut issues = Vec::new();
    for id in &targets {
        if issues.iter().any(|(existing, _)| existing == id) {
            continue;
        }
        if let Ok(issue) = load_issue(&root, blt_dir.as_deref(), id) {
            issues.push((id.clone(), issue));
        }
    }
    let mut order: Vec<usize> = (0..issues.len()).collect();
    order.sort_by(|&a, &b| issues[a].0.cmp(&issues[b].0));
    let mut locks: Vec<Option<engine::IssueLock>> = (0..issues.len()).map(|_| None).collect();
    for idx in order {
        let state = SessionState::new(&issues[idx].1);
        locks[idx] = Some(engine::IssueLock::new(&state)?);
    }
    let mut planned: Vec<Option<(String, String)>> = (0..issues.len()).map(|_| None).collect();
    for idx in 0..issues.len() {
        let id = issues[idx].0.clone();
        let Ok(fresh) = load_issue(&root, blt_dir.as_deref(), &id) else {
            continue;
        };
        issues[idx].1 = fresh;
        let issue = issues[idx].1.clone();
        let state = SessionState::new(&issue);
        let queued = engine::queue_in_run(&paths, run_id.as_deref(), None)?
            .is_some_and(|queue| queue.iter().any(|item| item == &issue.id));
        if !queued {
            continue;
        }
        if matches!(state.run_state().as_str(), "closed" | "stopped" | "ended") {
            continue;
        }
        let mut role = String::new();
        let mut round = String::new();
        for dir in state.session_dirs() {
            if state.session_running(&dir) {
                let info = dir.join("info");
                role = issue::value(&info, "role").unwrap_or_default();
                round = issue::value(&info, "round").unwrap_or_default();
            }
        }
        if role.is_empty() {
            role = engine::progress_get(&state, "last-role").unwrap_or_default();
            round = engine::progress_get(&state, "last-round").unwrap_or_default();
        }
        if round.is_empty() {
            round = format!("{:02}", issue.rounds);
        }
        if role.is_empty() {
            role = match status::next_step_kind(&issue, &loop_name) {
                status::NextStep::Design => "designer",
                status::NextStep::Arch => "architect",
                status::NextStep::ContractAudit => "contract-auditor",
                status::NextStep::Dev => "dev",
                status::NextStep::Lead => "lead",
                status::NextStep::Close | status::NextStep::Finish => "closer",
                status::NextStep::Closed | status::NextStep::Other => "none",
            }
            .to_string();
        }
        let info = engine::StoppedInfo {
            kind: "stopped".to_string(),
            round: round.clone(),
            signer: "navigator".to_string(),
            answer: String::new(),
            reason: String::new(),
        };
        engine::write_stopped(&state, &info)?;
        state.set_run_value("state", "stopped")?;
        engine::clear_stop(&state);
        engine::clear_answer(&state);
        engine::progress_set(&state, "waiting-close", "")?;
        engine::peak_wait_clear(&state)?;
        let _ = close_lock::release_run(&issue.root, &issue.id);
        planned[idx] = Some((role, round));
    }
    let mut entries = Vec::new();
    for (idx, (id, issue)) in issues.iter().enumerate() {
        let Some((mut role, mut round)) = planned[idx].clone() else {
            continue;
        };
        let stopped = session::stop_sessions_of(issue)?;
        if let Some((stopped_role, stopped_round)) = stopped.last() {
            role = stopped_role.clone();
            round = stopped_round.clone();
        }
        let phrase = if stopped.is_empty() {
            "not running"
        } else {
            "session ended"
        };
        entries.push((id.clone(), role, round, phrase));
    }
    let mut out = Vec::new();
    for (id, role, round, phrase) in entries {
        out.extend_from_slice(
            format!(
                "Stopped: {id} ({}, round {round}, {phrase})\n",
                role_label(&role)
            )
            .as_bytes(),
        );
    }
    let remaining_queue = engine::in_run(&paths, run_id.as_deref(), None, || {
        engine::with_queue_lock(&paths, || -> io::Result<Vec<String>> {
            let queue = engine::read_queue(&paths);
            let remaining: Vec<String> = queue
                .into_iter()
                .filter(|id| !targets.contains(id))
                .collect();
            engine::write_queue(&paths, &remaining)?;
            Ok(remaining)
        })?
    })?;
    drop(locks);
    let Some(remaining_queue) = remaining_queue else {
        return engine::print_run_gone(&out, &[]);
    };
    let remaining = remaining_queue.iter().any(|id| {
        load_issue(&root, blt_dir.as_deref(), id)
            .ok()
            .map(|issue| {
                !matches!(
                    SessionState::new(&issue).run_state().as_str(),
                    "closed" | "stopped" | "ended"
                )
            })
            .unwrap_or(false)
    });
    if !remaining && !paths.end.is_file() {
        if !engine::ensure_cruise_driver(&root, blt_dir.as_deref(), run_id.as_deref())? {
            return engine::print_run_gone(&out, &[]);
        }
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(2) && !paths.end.is_file() {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    if remaining {
        out.extend_from_slice(
            format!(
                "Next: run {} navigate cruise again\n",
                String::from_utf8_lossy(&loop_name)
            )
            .as_bytes(),
        );
    } else {
        out.extend_from_slice(b"Next: none\n");
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    Ok(0)
}

fn listen_refusal(error: crate::navigate::channel::ChannelError) -> io::Error {
    match error.next() {
        Some(next) => io::Error::other(format!("{}\n{next}", error.message())),
        None => io::Error::other(error.message()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_minutes_are_read_as_minutes_without_the_test_override() {
        assert_eq!(wake_duration(2), Duration::from_secs(120));
        assert_eq!(wake_duration(50), Duration::from_secs(3000));
    }

    #[test]
    fn wait_mode_uses_the_given_wake_minutes() {
        let options = Options {
            ids: Vec::new(),
            profile: None,
            roles: Vec::new(),
            parallel: None,
            rounds: None,
            allow_peak: false,
            wait: true,
            wake: Some(Wake::Minutes(7)),
        };
        let mode = wait_mode(&options, b"blt-loop").unwrap();
        assert_eq!(mode.after, Some(Duration::from_secs(420)));
    }

    #[test]
    fn wake_defaults_to_fifty_minutes_and_off_never_wakes() {
        let mut options = Options {
            ids: Vec::new(),
            profile: None,
            roles: Vec::new(),
            parallel: None,
            rounds: None,
            allow_peak: false,
            wait: true,
            wake: None,
        };
        let mode = wait_mode(&options, b"blt-loop").unwrap();
        assert_eq!(mode.after, Some(Duration::from_secs(3000)));
        options.wake = Some(Wake::Off);
        assert_eq!(wait_mode(&options, b"blt-loop").unwrap().after, None);
        options.wait = false;
        assert!(wait_mode(&options, b"blt-loop").is_none());
    }
}

use crate::config;
use crate::issue::{self, Issue};
use crate::session::{self, Form, Run};
use crate::session_state::{SessionState, set_value};
use crate::{close, close_lock, engine, status, text};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const USAGE: &[u8] = b"usage: blt-loop navigate cruise [ID...] [--profile NAME] [--parallel N] [--rounds N] [--allow-peak] | blt-loop navigate cruise stop [ID...]";

fn deny(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    close::refuse_lines(message, lines)
}

struct Options {
    ids: Vec<String>,
    profile: Option<String>,
    parallel: Option<String>,
    rounds: Option<String>,
    allow_peak: bool,
}

fn parse_options(args: &[OsString]) -> Result<Options, u8> {
    let mut options = Options {
        ids: Vec::new(),
        profile: None,
        parallel: None,
        rounds: None,
        allow_peak: false,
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

fn busy_issue(issue: &Issue) -> Option<u8> {
    let state = SessionState::new(issue);
    let active_run = state.run_state() == "running";
    let running = state
        .session_dirs()
        .iter()
        .any(|dir| state.session_running(dir));
    if !active_run && !running {
        return None;
    }
    if active_run && state.run_kind() == "cruise" && !running {
        return None;
    }
    let message = format!(
        "{} has a running run or session; cruise starts no second one.",
        issue.id
    );
    let next = format!(
        "Next: wait for it with blt-loop session wait {}, or stop it with blt-loop session stop {}",
        issue.id, issue.id
    )
    .into_bytes();
    Some(deny(message.as_bytes(), &[next]))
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

fn write_queue(paths: &engine::CruisePaths, ids: &[String]) -> io::Result<()> {
    engine::with_queue_lock(paths, || engine::write_queue(paths, ids))?
}

fn append_queue(paths: &engine::CruisePaths, add: &[String]) -> io::Result<Vec<String>> {
    engine::with_queue_lock(paths, || -> io::Result<Vec<String>> {
        let mut ids = engine::read_queue(paths);
        let mut roster = engine::read_roster(paths);
        let mut already = Vec::new();
        for id in add {
            if ids.contains(id) {
                already.push(id.clone());
            } else {
                ids.push(id.clone());
                if !roster.contains(id) {
                    roster.push(id.clone());
                }
            }
        }
        engine::write_roster(paths, &roster)?;
        engine::write_queue(paths, &ids)?;
        Ok(already)
    })?
}

fn new_issue_state(
    issue: &Issue,
    roles: &session::Roles,
    table: &[u8],
    limit: &str,
    started: &str,
) -> io::Result<()> {
    engine::reset_issue_state(issue, "cruise", table, roles, limit, started)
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
            return Some(format!(
                "  {id}  {}, round {}, stop: question",
                role_label(stop.question_role()),
                stop.round
            ));
        }
        return Some(format!("  {id}  stop: {}", stop.short_kind()));
    }
    for dir in state.session_dirs() {
        if state.session_running(&dir) {
            let info = dir.join("info");
            let role = issue::value(&info, "role").unwrap_or_default();
            let round = issue::value(&info, "round").unwrap_or_default();
            let agent = issue::value(&info, "agent").unwrap_or_default();
            return Some(format!(
                "  {id}  {}, round {round}, running ({agent})",
                role_label(&role)
            ));
        }
    }
    let waiting = engine::peak_wait_active(&issue, &state, loop_name);
    if let Some(marker) = waiting.iter().min_by_key(|marker| marker.time.clone()) {
        return Some(format!(
            "  {id}  waits until {} ({})",
            marker.time, marker.agent
        ));
    }
    if let Some(waiting) = engine::progress_get(&state, "waiting-close")
        && !waiting.is_empty()
        && let Some(holder) = waiting.rsplit('|').next()
    {
        return Some(format!("  {id}  waits for the close of {holder}"));
    }
    if let Some(agent) = engine::waiting_agent(&state) {
        return Some(format!("  {id}  waits for agent {agent}"));
    }
    if engine::peak_wait_pending(&issue, &state, loop_name)
        || (state.session_dirs().is_empty()
            && engine::progress_get(&state, "started").as_deref() != Some("1"))
    {
        return Some(format!("  {id}  waits for a free place"));
    }
    let role = engine::progress_get(&state, "last-role").unwrap_or_default();
    let round = engine::progress_get(&state, "last-round").unwrap_or_default();
    let agent = engine::progress_get(&state, "last-agent").unwrap_or_default();
    if role.is_empty() {
        Some(format!("  {id}  waits for a free place"))
    } else {
        Some(format!(
            "  {id}  {}, round {round}, running ({agent})",
            role_label(&role)
        ))
    }
}

fn issue_table(
    root: &Path,
    blt_dir: Option<&[u8]>,
    paths: &engine::CruisePaths,
    loop_name: &[u8],
) -> Vec<u8> {
    let mut out = b"Issues:\n".to_vec();
    let ids = engine::with_queue_lock(paths, || engine::read_queue(paths)).unwrap_or_default();
    for id in ids {
        if let Some(row) = table_row(root, blt_dir, &id, loop_name) {
            out.extend_from_slice(row.as_bytes());
            out.push(b'\n');
        }
    }
    out
}

fn wait_cruise(
    root: &Path,
    blt_dir: Option<&[u8]>,
    paths: &engine::CruisePaths,
    loop_name: &[u8],
    prefix: &[u8],
) -> io::Result<u8> {
    let timeout = Duration::from_secs(engine::wait_seconds());
    let started = Instant::now();
    let mut seen = Vec::new();
    let mut ended = loop {
        if paths.end.is_file() {
            seen.extend(engine::consume_events(&paths.events, &paths.offset)?);
            break true;
        }
        let timed_out = started.elapsed() >= timeout;
        let (new, _) = engine::peek_new_events(&paths.events, &paths.offset)?;
        let mut all = seen.clone();
        all.extend_from_slice(&new);
        let is_stop = has_stop_line(&all);
        if is_stop || !engine::closed_ids(&all).is_empty() || timed_out {
            if !is_stop && !timed_out && engine::run_end_due(root, blt_dir, paths, &all, None) {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            if !is_stop && !timed_out {
                engine::pause_before_take(&paths.events);
            }
            seen.extend(engine::consume_events(&paths.events, &paths.offset)?);
            if paths.end.is_file() {
                seen.extend(engine::consume_events(&paths.events, &paths.offset)?);
                break true;
            }
            if !timed_out
                && !has_stop_line(&seen)
                && engine::run_end_due(root, blt_dir, paths, &seen, None)
            {
                continue;
            }
            break false;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let ids = engine::with_queue_lock(paths, || engine::read_queue(paths)).unwrap_or_default();
    let mut stops = Vec::new();
    for id in &ids {
        if let Ok(issue) = load_issue(root, blt_dir, id) {
            let state = SessionState::new(&issue);
            if let Some(stop) = engine::settled_stop(&state)? {
                stops.push((id, state, stop));
            }
        }
    }
    if !stops.is_empty() {
        seen.extend(engine::consume_events(&paths.events, &paths.offset)?);
    }
    if !ended && paths.end.is_file() {
        seen.extend(engine::consume_events(&paths.events, &paths.offset)?);
        ended = true;
    }
    let events = seen;
    let mut out = Vec::new();
    out.extend_from_slice(prefix);
    out.extend_from_slice(&events);
    for (id, state, stop) in &stops {
        let block = engine::render_stop_block(id, stop);
        if !engine::stop_block_announced(state, stop, &paths.events, &block)
            && !engine::bytes_contain(&events, &block)
        {
            out.extend_from_slice(&block);
        }
    }
    let loop_cmd = String::from_utf8_lossy(loop_name).into_owned();
    if ended {
        out.extend_from_slice(b"Next: none\n");
    } else if !stops.is_empty() {
        out.extend_from_slice(&issue_table(root, blt_dir, paths, loop_name));
        out.extend_from_slice(
            format!("Next: answer each stop above, then run {loop_cmd} navigate cruise again\n")
                .as_bytes(),
        );
    } else {
        out.extend_from_slice(&issue_table(root, blt_dir, paths, loop_name));
        out.extend_from_slice(format!("Next: run {loop_cmd} navigate cruise again\n").as_bytes());
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    drop(stdout);
    if ended {
        let _ = fs::remove_dir_all(&paths.dir);
    }
    Ok(0)
}

fn has_stop_line(events: &[u8]) -> bool {
    text::lines(events).any(|line| line.starts_with(b"Stop: "))
}

fn ended_run_read(paths: &engine::CruisePaths) -> io::Result<()> {
    let events = engine::consume_events(&paths.events, &paths.offset)?;
    let mut out = events;
    out.extend_from_slice(b"Next: none\n");
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    stdout.flush()?;
    drop(stdout);
    let _ = fs::remove_dir_all(&paths.dir);
    Ok(())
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
        .is_some_and(|arg| matches!(arg.as_encoded_bytes(), b"-h" | b"--help"))
    {
        io::stdout().write_all(text::USAGE.as_bytes())?;
        return Ok(0);
    }
    if rest
        .first()
        .is_some_and(|arg| arg.as_encoded_bytes() == b"stop")
    {
        if rest
            .get(1)
            .is_some_and(|arg| matches!(arg.as_encoded_bytes(), b"-h" | b"--help"))
        {
            io::stdout().write_all(text::USAGE.as_bytes())?;
            return Ok(0);
        }
        return stop_command(&rest[1..], self_path);
    }
    let options = match parse_options(rest) {
        Ok(options) => options,
        Err(code) => return Ok(code),
    };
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
    if paths.end.is_file() {
        ended_run_read(&paths)?;
        if options.ids.is_empty() {
            return Ok(0);
        }
    }
    let run_exists = paths.settings.is_file() && !paths.end.is_file();
    if run_exists {
        let any_option = options.profile.is_some()
            || options.parallel.is_some()
            || options.rounds.is_some()
            || options.allow_peak;
        if any_option {
            let message =
                b"a cruise run is running; --parallel, --profile, --rounds and --allow-peak apply to a new run.";
            let mut next = b"Next: run ".to_vec();
            next.extend_from_slice(&loop_name);
            next.extend_from_slice(
                b" navigate cruise again with no options, or blt-loop navigate cruise stop",
            );
            return Ok(deny(message, &[next]));
        }
        let mut prefix = Vec::new();
        if !options.ids.is_empty() {
            let settings = read_settings(&paths.settings);
            let roles = session::Roles {
                table: fs::read(&paths.roles).unwrap_or_default(),
                chosen: engine::setting_value(&settings, "profile"),
                why: engine::setting_value(&settings, "profile_why"),
                file: engine::setting_value(&settings, "file").into_bytes(),
                rounds: Some(engine::setting_value(&settings, "rounds")),
                parallel: Some(engine::setting_value(&settings, "parallel")),
                sessions: Some(engine::setting_value(&settings, "sessions"))
                    .filter(|value| !value.is_empty()),
            };
            let limit = engine::setting_value(&settings, "rounds");
            let started = engine::setting_value(&settings, "started");
            let mut to_add = Vec::new();
            let mut already = Vec::new();
            let mut closed = Vec::new();
            let mut seen = Vec::new();
            let queue = engine::with_queue_lock(&paths, || engine::read_queue(&paths))?;
            for typed in &options.ids {
                let issue = match load_issue(&root, blt_dir.as_deref(), typed) {
                    Ok(issue) => issue,
                    Err(code) => return Ok(code),
                };
                let id = issue.id.clone();
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id.clone());
                if queue.contains(&id) {
                    already.push(id);
                    continue;
                }
                if issue.status == "closed" {
                    closed.push(id);
                    continue;
                }
                if let Some(code) = busy_issue(&issue) {
                    return Ok(code);
                }
                to_add.push((id, issue));
            }
            let new_ids: Vec<String> = to_add.iter().map(|(id, _)| id.clone()).collect();
            if !new_ids.is_empty() {
                for (_, issue) in &to_add {
                    new_issue_state(issue, &roles, &roles.table, &limit, &started)?;
                }
                let duplicated = append_queue(&paths, &new_ids)?;
                for id in duplicated {
                    if !already.contains(&id) {
                        already.push(id);
                    }
                }
            }
            for id in &already {
                prefix.extend_from_slice(format!("Already in the run: {id}\n").as_bytes());
            }
            for id in &closed {
                prefix.extend_from_slice(format!("Closed, not added: {id}\n").as_bytes());
            }
            if !new_ids.is_empty() {
                prefix.extend_from_slice(format!("Added:   {}\n", new_ids.join(", ")).as_bytes());
            }
        }
        engine::ensure_cruise_driver(&root, blt_dir.as_deref())?;
        return wait_cruise(&root, blt_dir.as_deref(), &paths, &loop_name, &prefix);
    }
    if options.ids.is_empty() {
        return crate::refuse(USAGE, None);
    }
    let project = config::read_project(&root, blt_dir.as_deref());
    if !project.problems.is_empty() {
        let mut message = project.shown.clone();
        message.extend_from_slice(b" is not valid:");
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" config, or corrects the section by hand");
        return Ok(deny(&message, &[project.problems.clone(), next]));
    }
    let file = config::read_loop_file(&root, options.profile.as_deref().unwrap_or(""));
    if !file.problems.is_empty() {
        let mut message = b"the loop file ".to_vec();
        message.extend_from_slice(&file.path);
        message.extend_from_slice(b" is not valid:");
        let mut lines: Vec<Vec<u8>> = text::lines(&file.problems)
            .map(|line| line.to_vec())
            .collect();
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" config, or corrects the file by hand");
        lines.push(next);
        return Ok(deny(&message, &lines));
    }
    let mut to_add = Vec::new();
    let mut closed = Vec::new();
    let mut seen = Vec::new();
    for typed in &options.ids {
        let issue = match load_issue(&root, blt_dir.as_deref(), typed) {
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
        if let Some(code) = busy_issue(&issue) {
            return Ok(code);
        }
        to_add.push(issue);
    }
    let mut out_header = Vec::new();
    for id in &closed {
        out_header.extend_from_slice(format!("Closed, not added: {id}\n").as_bytes());
    }
    if to_add.is_empty() {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&out_header)?;
        stdout.write_all(b"Next: none\n")?;
        stdout.flush()?;
        return Ok(0);
    }
    let chosen_profile = options.profile.clone();
    let first_run = Run::from_issue(to_add[0].clone(), self_path);
    let roles = match session::choose_roles(
        &first_run,
        &file,
        chosen_profile.as_deref(),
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
    fs::create_dir_all(&paths.dir)?;
    let started = billet::clock::now_iso();
    fs::write(&paths.roles, &roles.table)?;
    let ids: Vec<String> = to_add.iter().map(|issue| issue.id.clone()).collect();
    for name in [
        "events",
        "events.offset",
        "events.guard",
        "end",
        "driver.pid",
    ] {
        let _ = fs::remove_file(paths.dir.join(name));
    }
    write_queue(&paths, &ids)?;
    engine::write_roster(&paths, &ids)?;
    for issue in &to_add {
        new_issue_state(issue, &roles, &roles.table, &limit, &started)?;
    }
    let settings = vec![
        ("started".to_string(), started.clone()),
        ("profile".to_string(), roles.chosen.clone()),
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
    ];
    engine::write_settings(&paths.settings, &settings)?;
    let mut header = Vec::new();
    header.extend_from_slice(
        format!(
            "Run:     cruise started {}; at the same time: {parallel} ({parallel_source}); review rounds: {limit} ({rounds_source})\n",
            pretty_time(&started)
        )
        .as_bytes(),
    );
    if !roles.chosen.is_empty() {
        let why = if roles.why.is_empty() {
            String::new()
        } else {
            format!(" ({})", roles.why)
        };
        header.extend_from_slice(format!("Profile: {}{why}\n", roles.chosen).as_bytes());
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
    header.extend_from_slice(format!("Added:   {}\n", ids.join(", ")).as_bytes());
    let mut prefix = out_header;
    prefix.extend_from_slice(&header);
    engine::ensure_cruise_driver(&root, blt_dir.as_deref())?;
    wait_cruise(&root, blt_dir.as_deref(), &paths, &loop_name, &prefix)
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
    let targets = engine::with_queue_lock(&paths, || {
        let queue = engine::read_queue(&paths);
        if stop_all {
            queue
        } else {
            given
                .iter()
                .filter(|id| queue.contains(id))
                .cloned()
                .collect()
        }
    })?;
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
        let queued = engine::with_queue_lock(&paths, || -> io::Result<bool> {
            Ok(engine::read_queue(&paths)
                .iter()
                .any(|item| item == &issue.id))
        })??;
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
        set_value(&state.run_file, "state", "stopped")?;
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
    let remaining_queue = engine::with_queue_lock(&paths, || -> io::Result<Vec<String>> {
        let queue = engine::read_queue(&paths);
        let remaining: Vec<String> = queue
            .into_iter()
            .filter(|id| !targets.contains(id))
            .collect();
        engine::write_queue(&paths, &remaining)?;
        Ok(remaining)
    })??;
    drop(locks);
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
        engine::ensure_cruise_driver(&root, blt_dir.as_deref())?;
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

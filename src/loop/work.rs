use crate::issue;
use crate::session::{self, Run};
use crate::session_state;
use crate::{close, config, engine, proposals, review_role, status, text};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn deny(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    close::refuse_lines(message, lines)
}

fn contract_audit_state(run: &Run) -> String {
    let file = run.issue.path("contract-audit.md");
    if !file.is_file() {
        return "none".to_string();
    }
    let verdict = status::contract_verdict(&run.issue);
    let mut at = String::new();
    let mut designer = false;
    let mut architect = false;
    for line in run.issue.notes.split_terminator('\n') {
        let Some((stamp, who, _)) = issue::note_fields(line) else {
            continue;
        };
        match who {
            "contract-auditor" => {
                at = stamp.to_string();
                designer = false;
                architect = false;
            }
            "designer" => designer = true,
            "architect" => architect = true,
            _ => {}
        }
    }
    if at.is_empty() {
        return format!("{verdict} (no contract-auditor note: the order is not known)");
    }
    let later = match (designer, architect) {
        (true, true) => "s: designer, architect",
        (true, false) => ": designer",
        (false, true) => ": architect",
        (false, false) => "",
    };
    if later.is_empty() {
        format!("{verdict} (contract-auditor {at}); no later designer or architect note")
    } else {
        format!("{verdict} (contract-auditor {at}); later note{later}")
    }
}

fn contract_audit_is_next(run: &Run) -> bool {
    let issue = &run.issue;
    if issue.rounds != 0 {
        return false;
    }
    if !matches!(issue.status.as_str(), "open" | "claimed") {
        return false;
    }
    let holder = status::contract_holder(issue);
    if !issue.deferred.is_empty() && (issue.status == "open" || !holder.is_empty()) {
        return false;
    }
    if !status::pending_first(&issue.notes).is_empty() {
        return false;
    }
    if run.state().contract_audit_decision(issue) == "go to dev" {
        return false;
    }
    if holder == "contract-auditor" {
        return status::contract_verdict(issue) != "changes needed";
    }
    if !(holder.is_empty() && issue.status == "open") {
        return false;
    }
    let prep = status::preparation_note(&issue.notes);
    let mut prep_audit = "";
    if let Some(prep) = &prep {
        prep_audit = status::prepared_audit(prep);
        if review_role::prepared_for("designer", prep) == "needed, not reviewed"
            && issue::role_note("designer", &issue.notes).is_none()
        {
            return false;
        }
        if review_role::prepared_for("architect", prep) == "needed, not reviewed"
            && issue::role_note("architect", &issue.notes).is_none()
        {
            return false;
        }
    }
    if prep_audit == "not needed" {
        return false;
    }
    match status::contract_verdict(issue).as_str() {
        "changes needed" => {
            status::contract_authors(issue) != "designer architect"
                || status::finding_owners(issue) == "designer"
                || !contract_audit_state(run).contains("later note: designer")
        }
        "no findings" | "accepted with notes" => {
            if prep_audit != "needed" {
                return false;
            }
            contract_audit_state(run).contains("later note")
        }
        _ => prep_audit == "needed",
    }
}

fn work_limit_stop(run: &Run) -> Option<String> {
    if let Some(limit_text) = run.state().run_value("limit")
        && !limit_text.is_empty()
        && let Ok(limit) = limit_text.parse::<i64>()
        && run
            .state()
            .run_rounds(&run.issue)
            .is_some_and(|rounds| rounds >= limit)
    {
        let step = status::next_step(&run.issue, &run.loop_name);
        let mut prefix = run.loop_name.clone();
        prefix.extend_from_slice(b" dev ");
        prefix.extend_from_slice(run.issue.id.as_bytes());
        let is_dev = step == prefix
            || step.starts_with(&[prefix.clone(), b" ".to_vec()].concat())
            || step.starts_with(&[prefix.clone(), b",".to_vec()].concat());
        if is_dev && !contract_audit_is_next(run) {
            return Some(format!("limit of {limit_text} review rounds"));
        }
    }
    let ca_limit = run.state().contract_audit_limit(&run.issue);
    if run.state().contract_audit_count(&run.issue) >= ca_limit && contract_audit_is_next(run) {
        return Some(format!("limit of {ca_limit} contract audits"));
    }
    None
}

fn record_supervisor(run: &Run) -> io::Result<()> {
    let own = session::own_agent();
    if own.is_empty() {
        return Ok(());
    }
    let own_sid = match own.as_str() {
        "claude" => env::var("CLAUDE_CODE_SESSION_ID").unwrap_or_default(),
        "codex" => env::var("CODEX_THREAD_ID").unwrap_or_default(),
        "agy" => env::var("ANTIGRAVITY_CONVERSATION_ID").unwrap_or_default(),
        "opencode" => env::var("OPENCODE_SESSION_ID").unwrap_or_default(),
        "pi" => env::var("PI_SESSION_ID").unwrap_or_default(),
        _ => String::new(),
    };
    let own_file = match own.as_str() {
        "pi" => env::var("PI_SESSION_FILE").unwrap_or_default(),
        _ => String::new(),
    };
    let began = billet::clock::now_iso();
    let run_started = run.state().run_value("started").unwrap_or_default();
    let mut fields = vec![
        ("role", "supervisor"),
        ("round", ""),
        ("auditor", ""),
        ("agent", own.as_str()),
        ("model", ""),
        ("effort", ""),
        ("session", own_sid.as_str()),
    ];
    if !own_file.is_empty() {
        fields.push(("session_file", own_file.as_str()));
    }
    fields.extend([
        ("started", began.as_str()),
        ("part_started", began.as_str()),
        ("run", run_started.as_str()),
        ("ended", ""),
        ("exit", ""),
        ("question", ""),
    ]);
    let line = session_state::sessions_line(&fields);
    let docs = run.issue.docs_path();
    fs::create_dir_all(&docs)?;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(docs.join("sessions.jsonl"))?;
    file.write_all(&line)
}

fn planned_roles(table: &[u8]) -> String {
    let mut roles: Vec<String> = Vec::new();
    for line in text::lines(table) {
        let role = line.split(|byte| *byte == b'\t').next().unwrap_or_default();
        if role.is_empty() || role == b"profile" || role.starts_with(b"#") {
            continue;
        }
        let name = String::from_utf8_lossy(role).into_owned();
        if !roles.contains(&name) {
            roles.push(name);
        }
    }
    roles.sort_by_key(|role| match role.as_str() {
        "designer" => 0,
        "architect" => 1,
        "dev" => 2,
        "gate" => 3,
        "lead" => 5,
        "closer" => 6,
        role if role.starts_with("audit-") => 4,
        _ => 7,
    });
    roles.join(", ")
}

const SUPERVISOR_TEMPLATE: &str = include_str!("../../loop/roles/supervisor.md");

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let usage =
        b"usage: blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]";
    let next =
        b"Next: blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]";
    let Some((id, rest)) = args.split_first() else {
        return Ok(deny(usage, &[next.to_vec()]));
    };
    if !issue::valid_id(id.as_os_str()) {
        return Ok(deny(usage, &[next.to_vec()]));
    }
    let mut profile: Option<String> = None;
    let mut role_options: Vec<session::RoleOption> = Vec::new();
    let mut limit: Option<String> = None;
    let mut index = 0;
    while index < rest.len() {
        if index + 1 >= rest.len() {
            return Ok(deny(usage, &[next.to_vec()]));
        }
        let flag = rest[index].as_encoded_bytes();
        let arg = &rest[index + 1];
        match flag {
            b"--profile" => {
                if arg.is_empty() {
                    return Ok(deny(usage, &[next.to_vec()]));
                }
                profile = Some(String::from_utf8_lossy(arg.as_encoded_bytes()).into_owned());
            }
            b"--role" => {
                let text = String::from_utf8_lossy(arg.as_encoded_bytes()).into_owned();
                match session::parse_role_option(&text, &role_options) {
                    Ok(option) => role_options.push(option),
                    Err(message) => return Ok(deny(message.as_bytes(), &[])),
                }
            }
            b"--rounds" => {
                let text = arg.as_encoded_bytes();
                let bad = text.is_empty()
                    || text.starts_with(b"0")
                    || !text.iter().all(|b| b.is_ascii_digit());
                if bad {
                    return Ok(deny(
                        usage,
                        &[b"N is a whole number from 1.".to_vec(), next.to_vec()],
                    ));
                }
                limit = Some(String::from_utf8_lossy(text).into_owned());
            }
            _ => return Ok(deny(usage, &[next.to_vec()])),
        }
        index += 2;
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let run = match Run::load(id.as_os_str(), &here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    if let Some(code) = crate::write_dirs::refuse(&run.issue.root) {
        return Ok(code);
    }
    if run.issue.status == "closed" {
        let mut next = b"Next: ".to_vec();
        next.extend_from_slice(&status::next_step(&run.issue, &run.loop_name));
        return Ok(deny(
            format!("{} is closed: there is no work to do.", run.issue.id).as_bytes(),
            &[next],
        ));
    }
    let project = config::read_project(&run.issue.root, run.issue.blt_dir.as_deref());
    if !project.problems.is_empty() {
        let mut message = b"the blt-loop section of ".to_vec();
        message.extend_from_slice(&project.shown);
        message.extend_from_slice(b" is not valid:");
        let mut lines: Vec<Vec<u8>> = text::lines(&project.problems)
            .map(|line| line.to_vec())
            .collect();
        let mut next = b"Next: a person runs ".to_vec();
        next.extend_from_slice(&run.loop_name);
        next.extend_from_slice(b" config, or corrects the section by hand");
        lines.push(next);
        return Ok(deny(&message, &lines));
    }
    let mut attached = false;
    let mut stopped_run = String::new();
    let mut stopped_reason = String::new();
    let engine_run = run.state().run_value("engine").as_deref() == Some("1");
    if (run.state().run_state() == "running" && run.state().run_kind() == "cruise")
        || engine::in_live_cruise_run(&run.issue, run.state())
    {
        let message = format!(
            "{} has a running run or session; work starts no second one.",
            run.issue.id
        );
        return Ok(deny(message.as_bytes(), &[session::wait_or_stop(&run)]));
    }
    if run.state().run_state() == "running" && run.state().run_kind() == "one" {
        return Ok(deny(
            format!(
                "{} has a running run of one role; work does not take it over.",
                run.issue.id
            )
            .as_bytes(),
            &[session::wait_or_stop(&run)],
        ));
    }
    if run.state().run_state() == "running"
        && run.state().run_kind() == "work"
        && run.state().roles_bytes().is_ok()
    {
        if !engine_run {
            let mut active = false;
            for dir in run.state().session_dirs() {
                if run.state().session_running(&dir)
                    || run.state().question_pending(&run.issue.root, &dir)
                {
                    active = true;
                }
            }
            if !active && let Some(reason) = work_limit_stop(&run) {
                stopped_run = run.state().run_value("started").unwrap_or_default();
                stopped_reason = reason;
            } else {
                attached = true;
            }
        } else {
            attached = true;
        }
    }
    if !attached {
        let chosen = profile.clone().unwrap_or_default();
        let files = config::read_loop_files(&run.issue.root, run.issue.blt_dir.as_deref(), &chosen);
        let mut extra_next = b"Next: install what is missing, then run ".to_vec();
        extra_next.extend_from_slice(&run.loop_name);
        extra_next.extend_from_slice(b" work ");
        extra_next.extend_from_slice(run.issue.id.as_bytes());
        extra_next.extend_from_slice(b" again");
        let roles = match session::choose_roles(
            &run,
            &files,
            profile.as_deref(),
            &role_options,
            &extra_next,
            session::Form::Work,
        ) {
            Ok(roles) => roles,
            Err(code) => return Ok(code),
        };
        let limit = limit
            .clone()
            .or_else(|| roles.rounds.clone())
            .unwrap_or_else(|| "3".to_string());
        if !stopped_run.is_empty() {
            run.state().set_run_value("state", "stopped")?;
        }
        session::new_run(&run, &roles, "work", &limit)?;
    }
    record_supervisor(&run)?;
    let mut out = Vec::new();
    out.extend_from_slice(b"Role:  supervisor\n");
    out.extend_from_slice(format!("Issue: {} ({})\n", run.issue.id, run.issue.status).as_bytes());
    out.extend_from_slice(b"Root:  ");
    out.extend_from_slice(&crate::path_bytes(&run.issue.root));
    out.extend_from_slice(b" (paths below are relative to it)\n");
    out.extend_from_slice(&crate::write_dirs::resolve(&run.issue.root, None).header(false));
    let counts = format!(
        "contract audits: {} of {}, review rounds: {} of {}",
        run.state().contract_audit_count(&run.issue),
        run.state().contract_audit_limit(&run.issue),
        run.state()
            .run_rounds(&run.issue)
            .map(|rounds| rounds.to_string())
            .unwrap_or_default(),
        run.state().run_value("limit").unwrap_or_default()
    );
    if attached {
        out.extend_from_slice(
            format!(
                "Run:   attached to the run started {}; {counts}\n",
                run.state().run_value("started").unwrap_or_default()
            )
            .as_bytes(),
        );
        if profile.is_some() || limit.is_some() || !role_options.is_empty() {
            out.extend_from_slice(
                b"       the run keeps its profile, roles and round limit; --profile, --role and --rounds apply to a new run\n",
            );
        }
    } else {
        out.extend_from_slice(format!("Run:   new; {counts}\n").as_bytes());
        if !stopped_run.is_empty() {
            out.extend_from_slice(
                format!("       run started {stopped_run} stopped at its {stopped_reason}\n")
                    .as_bytes(),
            );
        }
    }
    let chosen = run.state().run_value("profile").unwrap_or_default();
    let source = run.state().run_value("why").unwrap_or_default();
    let is_local = run.state().run_value("profile_local").as_deref() == Some("1");
    if !chosen.is_empty() {
        let local_mark = if is_local { " (local)" } else { "" };
        let why = if source.is_empty() {
            run.state().run_value("file").unwrap_or_default()
        } else {
            source
        };
        if !why.is_empty() {
            out.extend_from_slice(format!("Profile: {chosen}{local_mark} ({why})\n").as_bytes());
        } else {
            out.extend_from_slice(format!("Profile: {chosen}{local_mark}\n").as_bytes());
        }
        let table = run.state().table_bytes();
        config::role_rows(&mut out, &table)?;
    } else {
        let table = run.state().table_bytes();
        let agent = text::lines(&table)
            .next()
            .and_then(|line| line.split(|b| *b == b'\t').nth(1))
            .unwrap_or_default()
            .to_vec();
        out.extend_from_slice(b"Profile: none: every role runs in ");
        out.extend_from_slice(&agent);
        out.extend_from_slice(
            b" with its default model and effort; to choose the agent and model for each role, run ",
        );
        out.extend_from_slice(&run.loop_name);
        out.extend_from_slice(b" config\n");
    }
    if !role_options.is_empty() {
        out.extend_from_slice(
            format!("Roles:   {}\n", session::roles_line(&role_options)).as_bytes(),
        );
    }
    out.extend_from_slice(
        b"Stops:   the supervisor answers the stops `preparation` and `auditors`; it asks the person at other stops\n",
    );
    let table = run.state().table_bytes();
    let mut extra_keys: Vec<&[u8]> = Vec::new();
    for line in text::lines(&table) {
        let role = line.split(|byte| *byte == b'\t').next().unwrap_or_default();
        if role.starts_with(b"audit-") && !extra_keys.contains(&role) {
            extra_keys.push(role);
        }
    }
    let extras = extra_keys.len();
    out.extend_from_slice(format!("Extra auditors: {extras}\n").as_bytes());
    out.extend_from_slice(format!("Planned roles: {}\n", planned_roles(&table)).as_bytes());
    let mut running = String::new();
    for dir in run.state().session_dirs() {
        if run.state().session_running(&dir) {
            running.push(' ');
            running.push_str(&run.state().session_name(&dir));
        }
    }
    if !running.is_empty() {
        out.extend_from_slice(
            format!(
                "Running sessions:{running} (attached: wait for them, do not start them again)\n"
            )
            .as_bytes(),
        );
    } else {
        out.extend_from_slice(b"Running sessions: none\n");
    }
    let (_, designer, architect) = review_role::lineage(&run.issue);
    match designer {
        Some(note) => {
            out.extend_from_slice(format!("Designer: reviewed ({note})\n").as_bytes());
        }
        None => out.extend_from_slice(b"Designer: not reviewed\n"),
    }
    match architect {
        Some(note) => {
            out.extend_from_slice(format!("Architect: reviewed ({note})\n").as_bytes());
        }
        None => out.extend_from_slice(b"Architect: not reviewed\n"),
    }
    out.extend_from_slice(format!("Contract audit: {}\n", contract_audit_state(&run)).as_bytes());
    if let Some(note) = status::preparation_note(&run.issue.notes) {
        out.extend_from_slice(format!("Preparation: {note}\n").as_bytes());
    }
    let added = proposals::added(&run.issue);
    out.extend_from_slice(&proposals::line(&added));
    out.push(b'\n');
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    config::mode_block(&mut stdout, &project, &run.loop_name)?;
    text::instructions(
        &mut stdout,
        SUPERVISOR_TEMPLATE,
        &[
            (b"ID".as_slice(), run.issue.id.as_bytes()),
            (
                b"LOOP".as_slice(),
                &text::render_loop_name(self_path, &run.loop_name, run.issue.blt_dir.as_deref()),
            ),
            (b"BLT".as_slice(), &issue::blt_command(&run.issue)),
        ],
    )?;
    stdout.flush()?;
    drop(stdout);
    engine::ensure_work_driver(&run)?;
    Ok(0)
}

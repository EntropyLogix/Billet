use crate::engine::{self, AnswerFile};
use crate::issue::{self, Issue};
use crate::session::Run;
use crate::session_state::SessionState;
use crate::status;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

fn refuse(message: &str, next: Option<&str>) -> io::Result<u8> {
    crate::refuse(message.as_bytes(), next.map(str::as_bytes))
}

fn in_running_run(issue: &Issue, state: &SessionState) -> bool {
    if state.run_state() != "running"
        || issue::value(&state.run_file, "engine").as_deref() != Some("1")
    {
        return false;
    }
    match state.run_kind().as_str() {
        "work" => true,
        "cruise" => {
            let paths = engine::CruisePaths::new(&issue.root);
            if !paths.settings.is_file() || paths.end.is_file() {
                return false;
            }
            let queue =
                engine::with_queue_lock(&paths, || engine::read_queue(&paths)).unwrap_or_default();
            queue.contains(&issue.id)
        }
        _ => false,
    }
}

fn answer_list(stop: &engine::Stop) -> String {
    let answers = &stop.answers;
    if answers.len() <= 1 {
        return answers.first().cloned().unwrap_or_default();
    }
    let mut out = String::new();
    for (index, answer) in answers.iter().enumerate() {
        if index > 0 {
            if index == answers.len() - 1 {
                out.push_str(" or ");
            } else {
                out.push_str(", ");
            }
        }
        out.push_str(answer);
    }
    out
}

fn value_of<'a>(keys: &'a [(String, String)], name: &str) -> Option<&'a str> {
    keys.iter()
        .rev()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn valid_prepare_value(value: &str) -> bool {
    matches!(value, "needed" | "no" | "done")
}

fn prepare_word(value: &str) -> &'static str {
    match value {
        "needed" => "needed",
        "no" => "not needed",
        "done" => "done by hand",
        _ => "not asked",
    }
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let usage = b"usage: blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT";
    if args.len() < 2 {
        return crate::refuse(usage, None);
    }
    if !issue::valid_id(args[0].as_os_str()) {
        return crate::refuse(usage, Some(b"blt-loop answer ID ANSWER --reason TEXT"));
    }
    let id = args[0].to_string_lossy().into_owned();
    let answer = args[1].to_string_lossy().into_owned();
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut key_order: Vec<String> = Vec::new();
    let mut reason: Option<String> = None;
    let mut index = 2;
    while index < args.len() {
        let arg = args[index].as_encoded_bytes();
        if arg == b"--reason" {
            if index + 1 >= args.len() {
                reason = Some(String::new());
                index += 1;
                continue;
            }
            reason = Some(args[index + 1].to_string_lossy().into_owned());
            index += 2;
            continue;
        }
        let text = args[index].to_string_lossy().into_owned();
        if let Some((key, value)) = text.split_once('=') {
            if key.is_empty() {
                return crate::refuse(usage, None);
            }
            key_order.push(key.to_string());
            keys.push((key.to_string(), value.to_string()));
            index += 1;
        } else {
            return crate::refuse(usage, None);
        }
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let issue = match issue::load_at(std::ffi::OsStr::new(&id), root, blt_dir) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    let state = SessionState::new(&issue);
    let lock = if state.dir.is_dir() {
        Some(engine::lock_issue(&state)?)
    } else {
        None
    };
    let issue = if state.dir.is_dir() {
        match issue::load_at(
            std::ffi::OsStr::new(&issue.id),
            issue.root.clone(),
            issue.blt_dir.clone(),
        ) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        }
    } else {
        issue
    };
    let loop_cmd = engine::loop_command_owned(&issue, &issue::loop_name(self_path));
    let status_next = format!("{loop_cmd} status {}", issue.id);
    let state = SessionState::new(&issue);
    if !in_running_run(&issue, &state) {
        return refuse(
            &format!("{} is not in a running run.", issue.id),
            Some(&status_next),
        );
    }
    let Some(stop) = engine::read_stop(&state) else {
        return refuse(
            &format!("{} has no stop to answer.", issue.id),
            Some(&status_next),
        );
    };
    if stop.is_question() {
        return refuse(
            &format!(
                "the stop of {} ({}) is a question of a role; use session answer.",
                issue.id, stop.kind
            ),
            stop.commands.first().map(String::as_str),
        );
    }
    if !stop.answers.iter().any(|allowed| allowed == &answer) {
        return refuse(
            &format!(
                "the stop of {} ({}) takes {}, not {answer}.",
                issue.id,
                stop.kind,
                answer_list(&stop)
            ),
            Some(&stop.next),
        );
    }
    let reason_text = reason.unwrap_or_default();
    let next_with_reason = {
        let mut command = format!("{loop_cmd} answer {} {answer}", issue.id);
        for key in &key_order {
            if let Some(value) = keys.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
                command.push(' ');
                command.push_str(&format!("{key}={value}"));
            }
        }
        command.push_str(" --reason TEXT");
        command
    };
    if reason_text.trim().is_empty() {
        return refuse("--reason TEXT is needed.", Some(&next_with_reason));
    }
    if !matches!(stop.kind.as_str(), "preparation" | "auditors") && !keys.is_empty() {
        return refuse(&format!("{} takes no keys.", stop.kind), Some(&stop.next));
    }
    let signer = if state.run_kind() == "cruise" {
        "navigator"
    } else {
        "supervisor"
    };
    let prepare_full = format!(
        "{loop_cmd} answer {} prepare designer=needed|no|done architect=needed|no|done contract-audit=needed|no|done auditors=lead|extra --reason TEXT",
        issue.id
    );
    let prepare_auditors = format!(
        "{loop_cmd} answer {} prepare auditors=lead|extra --reason TEXT",
        issue.id
    );
    let note = if stop.kind == "preparation" {
        for key in &key_order {
            if !matches!(
                key.as_str(),
                "designer" | "architect" | "contract-audit" | "auditors"
            ) {
                return refuse(
                    &format!(
                        "{key} is not a prepare key; use designer=, architect=, contract-audit= and auditors=."
                    ),
                    Some(&prepare_full),
                );
            }
        }
        let designer = value_of(&keys, "designer");
        let architect = value_of(&keys, "architect");
        let contract_audit = value_of(&keys, "contract-audit");
        let auditors = value_of(&keys, "auditors");
        let (Some(designer), Some(architect), Some(contract_audit), Some(auditors)) =
            (designer, architect, contract_audit, auditors)
        else {
            return refuse(
                "prepare needs designer=, architect=, contract-audit= and auditors=.",
                Some(&prepare_full),
            );
        };
        for (key, value) in [
            ("designer", designer),
            ("architect", architect),
            ("contract-audit", contract_audit),
        ] {
            if !valid_prepare_value(value) {
                return refuse(
                    &format!("{key}={value} is not valid; use needed, no or done."),
                    Some(&prepare_full),
                );
            }
        }
        if !matches!(auditors, "lead" | "extra") {
            return refuse(
                &format!("auditors={auditors} is not valid; use lead or extra."),
                Some(&prepare_full),
            );
        }
        format!(
            "preparation: designer {}, architect {}, contract audit {}, auditors {auditors}: {reason_text}",
            prepare_word(designer),
            prepare_word(architect),
            prepare_word(contract_audit)
        )
    } else if stop.kind == "auditors" {
        if key_order.iter().any(|key| key != "auditors") {
            return refuse(
                &format!(
                    "the auditors stop of {} takes only the key auditors, with lead or extra.",
                    issue.id
                ),
                Some(&prepare_auditors),
            );
        }
        let Some(auditors) = value_of(&keys, "auditors") else {
            return refuse(
                "prepare needs auditors=lead or extra.",
                Some(&prepare_auditors),
            );
        };
        if !matches!(auditors, "lead" | "extra") {
            return refuse(
                &format!("auditors={auditors} is not valid; use lead or extra."),
                Some(&prepare_auditors),
            );
        }
        let previous = status::preparation_note(&issue.notes);
        let choices = match previous.as_deref() {
            Some(prep) if status::preparation_is_full(prep) => format!(
                "designer {}, architect {}, contract audit {}",
                status::preparation_choice(prep, "designer"),
                status::preparation_choice(prep, "architect"),
                status::preparation_choice(prep, "contract audit")
            ),
            _ => "designer not asked, architect not asked, contract audit not asked".to_string(),
        };
        format!("preparation: {choices}, auditors {auditors}: {reason_text}")
    } else if stop.kind == "contract audit limit" && answer == "one-more-audit" {
        format!("contract audit: one more audit: {reason_text}")
    } else if stop.kind == "contract audit limit" && answer == "go-to-dev" {
        format!("contract audit: go to dev: {reason_text}")
    } else {
        format!(
            "{} round {}: {answer}: {reason_text}",
            stop.kind, stop.round
        )
    };
    if let Err(error) = engine::write_note(&issue, signer, &note) {
        let _ = error;
        return refuse(
            &format!("could not write the note for {}.", issue.id),
            Some(&status_next),
        );
    }
    let answer_file = AnswerFile {
        answer: answer.clone(),
        reason: reason_text,
        keys,
        stop_kind: stop.kind.clone(),
        stop_round: stop.round.clone(),
        stop_role: stop.role.clone(),
    };
    engine::write_answer(&state, &answer_file)?;
    engine::clear_stop(&state);
    drop(lock);
    match state.run_kind().as_str() {
        "work" => {
            let run = Run::from_issue(issue.clone(), self_path);
            engine::ensure_work_driver(&run)?;
        }
        "cruise" => {
            let paths = engine::CruisePaths::new(&issue.root);
            let run_id = engine::read_run_id(&paths);
            engine::ensure_cruise_driver(&issue.root, issue.blt_dir.as_deref(), run_id.as_deref())?;
        }
        _ => {}
    }
    let next = if state.run_kind() == "cruise" {
        format!("run {loop_cmd} navigate cruise again")
    } else {
        format!("{loop_cmd} session wait {}", issue.id)
    };
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Answer: {} {} round {}: {} (note by {signer})",
        issue.id, stop.kind, stop.round, answer
    )?;
    writeln!(out, "Next: {next}")?;
    out.flush()?;
    Ok(0)
}

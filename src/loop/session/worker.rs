use super::Setting;
use super::process;
use crate::issue::value;
use crate::session_state::{SessionState, record_session, set_value};
use crate::{os_from_bytes, path_bytes, text};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

fn field(info: &Path, key: &str) -> Vec<u8> {
    value(info, key)
        .map(|text| text.into_bytes())
        .unwrap_or_default()
}

fn scan_sid(log: &Path, key: &str) -> Option<String> {
    let bytes = fs::read(log).ok()?;
    for line in text::lines(&bytes) {
        let Ok(row) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        let Some(found) = row.get(key).and_then(|v| v.as_str()) else {
            continue;
        };
        if !found.is_empty() {
            return Some(found.to_string());
        }
    }
    None
}

fn scan_export_sid(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let row = serde_json::from_slice::<serde_json::Value>(&bytes).ok()?;
    let found = row.get("session_id").and_then(|v| v.as_str())?;
    (!found.is_empty()).then(|| found.to_string())
}

pub(crate) fn session_run(args: &[OsString]) -> io::Result<u8> {
    let (dir, mode) = match args {
        [dir, mode, ..] => (PathBuf::from(dir), mode.clone()),
        _ => return Ok(2),
    };
    #[cfg(windows)]
    let _job = if env::var_os("BLT_LOOP_WORKER_JOB").is_some() {
        Some(process::Job::attach_current(std::process::id())?)
    } else {
        None
    };
    if let Some(gate) = env::var_os("BLT_LOOP_TEST_WORKER_START_GATE").map(PathBuf::from) {
        let _ = fs::write(gate.join("ready"), b"1\n");
        let open = gate.join("open");
        let started = std::time::Instant::now();
        while !open.is_file() && started.elapsed() < std::time::Duration::from_secs(60) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    fs::write(
        dir.join("pid.loop-tmp"),
        format!("{}\n", std::process::id()),
    )?;
    fs::rename(dir.join("pid.loop-tmp"), dir.join("pid"))?;
    let mut session_lock = crate::session_state::join_session_live(&dir)?;
    let info = dir.join("info");
    let root = PathBuf::from(os_from_bytes(&field(&info, "root")));
    let docs = field(&info, "docs");
    let state_dir = PathBuf::from(os_from_bytes(&field(&info, "state")));
    let agent = field(&info, "agent");
    let model = field(&info, "model");
    let effort = field(&info, "effort");
    let mut sid = field(&info, "sid");
    let tmp = field(&info, "tmp");
    let worktree = field(&info, "worktree");
    let question = field(&info, "question");
    let write = field(&info, "write");
    let state = SessionState {
        run_file: state_dir.join("run"),
        roles_file: state_dir.join("roles"),
        dir: state_dir,
    };
    let mut dirs: Vec<Vec<u8>> = Vec::new();
    for dir_bytes in [path_bytes(&root).into_owned(), worktree, tmp.clone()] {
        if !dir_bytes.is_empty() && !dirs.contains(&dir_bytes) {
            dirs.push(dir_bytes);
        }
    }
    for dir_bytes in crate::write_dirs::decode(&write) {
        if !dirs.contains(&dir_bytes) {
            dirs.push(dir_bytes);
        }
    }
    let prompt = if mode.as_encoded_bytes() == b"resume" {
        let mut out = b"The person answered your question. Read the answer at the end of ".to_vec();
        out.extend_from_slice(&question);
        out.extend_from_slice(b", then go on with your role.");
        out
    } else {
        field(&info, "call")
    };
    let mut system = Vec::new();
    if let Some(lock) = session_lock.as_mut() {
        lock.read_to_end(&mut system)?;
    } else {
        system = fs::read(dir.join("supervised"))?;
    }
    while system.last() == Some(&b'\n') {
        system.pop();
    }
    let setting = Setting {
        agent: String::from_utf8_lossy(&agent).into_owned(),
        model: String::from_utf8_lossy(&model).into_owned(),
        effort: String::from_utf8_lossy(&effort).into_owned(),
        peak: None,
    };
    let resumed = mode.as_encoded_bytes() == b"resume";
    let export =
        (setting.agent == "devin").then(|| path_bytes(&dir.join("export.json")).into_owned());
    let args = process::agent_args(
        &setting,
        resumed,
        &sid,
        &dirs,
        &system,
        &prompt,
        export.as_deref(),
    );
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("log"))?;
    let mut code = process::launch_logged(&args, &root, Path::new(&os_from_bytes(&tmp)), &log)?;
    if code == 0 && setting.agent == "pi" && crate::usage::pi_role_failed(&dir.join("log")) {
        code = 1;
    }
    if sid.is_empty() {
        let found = if setting.agent == "devin" {
            scan_export_sid(&dir.join("export.json"))
        } else {
            let keys: &[&str] = match setting.agent.as_str() {
                "codex" => &["thread_id"],
                "agy" => &["conversation_id"],
                "opencode" => &["sessionID", "session_id"],
                _ => &[],
            };
            keys.iter().find_map(|key| scan_sid(&dir.join("log"), key))
        };
        if let Some(found) = found {
            set_value(&info, "sid", &found)?;
            sid = found.into_bytes();
        }
    }
    let _ = sid;
    if dir.join("exit").is_file() {
        return Ok(0);
    }
    set_value(&info, "ended", &billet::clock::now_iso())?;
    let code_text = code.to_string();
    record_session(
        &root,
        &String::from_utf8_lossy(&docs),
        &dir,
        Some(&code_text),
    )?;
    crate::stats::sync_in_worker(
        &root,
        &String::from_utf8_lossy(&docs),
        &String::from_utf8_lossy(&field(&info, "id")),
        &String::from_utf8_lossy(&field(&info, "role")),
        &String::from_utf8_lossy(&field(&info, "round")),
    );
    if value(&info, "role").as_deref() == Some("closer") && !state.question_pending(&root, &dir) {
        let issue_id = field(&info, "id");
        if !issue_id.is_empty() {
            let program = crate::start_path()?;
            let call_args = vec![
                OsString::from("session"),
                OsString::from("_commit"),
                os_from_bytes(&issue_id),
                dir.clone().into_os_string(),
            ];
            let committed = match process::check_program(&program) {
                Ok(()) => process::run_captured(&program, &call_args, &root, &[]).ok(),
                Err(reason) => {
                    let _ = fs::write(dir.join("result"), format!("Not committed: {reason}\n"));
                    None
                }
            };
            if let Some((commit_status, commit_out)) = committed {
                let line = if commit_status == 0 {
                    text::lines(&commit_out)
                        .rfind(|line| {
                            line.starts_with(b"Commit: ") || line.starts_with(b"Not committed: ")
                        })
                        .map(|line| line.to_vec())
                } else {
                    text::lines(&commit_out)
                        .filter_map(|line| line.strip_prefix(b"blt-loop: "))
                        .next()
                        .map(|line| [b"Not committed: ".as_slice(), line].concat())
                };
                if let Some(mut line) = line {
                    line.push(b'\n');
                    let _ = fs::write(dir.join("result"), line);
                }
            }
        }
    }
    if !state.question_pending(&root, &dir) && !tmp.is_empty() {
        let _ = fs::remove_dir_all(Path::new(&os_from_bytes(&tmp)));
    }
    let tmp_exit = dir.join("exit.loop-tmp");
    fs::write(&tmp_exit, format!("{code}\n"))?;
    fs::rename(&tmp_exit, dir.join("exit"))?;
    drop(session_lock);
    Ok(0)
}

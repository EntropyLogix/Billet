use crate::issue::{self, Issue};
use crate::session_state::{self, SessionState, pid_running};
use crate::status::{self, NextStep};
use crate::text;
use std::env;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const LOCK: &str = "close.lock";
const GUARD: &str = "close.guard";

#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub kind: String,
    pub id: String,
    pub pid: String,
}

pub(crate) fn project_dir(root: &Path) -> PathBuf {
    let hash = if env::var_os("BLT_LOOP_INTERNAL").as_deref() == Some(OsStr::new("1")) {
        "1111111111111111".to_string()
    } else {
        session_state::root_hash(root).unwrap_or_default()
    };
    session_state::state_root().join("blt-loop").join(hash)
}

fn lock_path(root: &Path) -> PathBuf {
    project_dir(root).join(LOCK)
}

fn open_guard(root: &Path) -> io::Result<File> {
    let dir = project_dir(root);
    fs::create_dir_all(&dir)?;
    let path = dir.join(GUARD);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    file.lock()?;
    Ok(file)
}

fn read_record(root: &Path) -> Option<Record> {
    let bytes = fs::read(lock_path(root)).ok()?;
    let mut kind = String::new();
    let mut id = String::new();
    let mut pid = String::new();
    for line in text::lines(&bytes) {
        let Some(pos) = line.iter().position(|b| *b == b'=') else {
            continue;
        };
        let key = &line[..pos];
        let value = String::from_utf8_lossy(&line[pos + 1..]).into_owned();
        match key {
            b"kind" => kind = value,
            b"id" => id = value,
            b"pid" => pid = value,
            _ => {}
        }
    }
    (!kind.is_empty() && !id.is_empty()).then_some(Record { kind, id, pid })
}

fn write_record(root: &Path, record: &Record) -> io::Result<()> {
    let dir = project_dir(root);
    fs::create_dir_all(&dir)?;
    let path = lock_path(root);
    let tmp = dir.join("close.lock.loop-tmp");
    fs::write(
        &tmp,
        format!(
            "kind={}\nid={}\npid={}\n",
            record.kind, record.id, record.pid
        ),
    )?;
    fs::rename(&tmp, path)
}

fn clear_record(root: &Path) {
    let _ = fs::remove_file(lock_path(root));
}

fn load_issue(root: &Path, blt_dir: Option<&[u8]>, id: &str) -> Option<Issue> {
    issue::load_at(
        OsStr::new(id),
        root.to_path_buf(),
        blt_dir.map(<[u8]>::to_vec),
    )
    .ok()
}

fn at_close_step(issue: &Issue, loop_name: &[u8]) -> bool {
    matches!(
        status::next_step_kind(issue, loop_name),
        NextStep::Close | NextStep::Finish
    )
}

fn record_free(record: &Record, root: &Path, blt_dir: Option<&[u8]>, loop_name: &[u8]) -> bool {
    match record.kind.as_str() {
        "archive" => !pid_running(record.pid.as_bytes()),
        "run" | "by hand" => {
            let Some(issue) = load_issue(root, blt_dir, &record.id) else {
                return false;
            };
            if !at_close_step(&issue, loop_name) {
                return true;
            }
            if record.kind == "by hand" {
                return false;
            }
            if pid_running(record.pid.as_bytes()) {
                return false;
            }
            !SessionState::new(&issue).closer_session_running()
        }
        _ => true,
    }
}

pub(crate) fn wait_duration() -> Duration {
    wait_duration_from(env::var("BLT_LOOP_CLOSE_WAIT").ok().as_deref())
}

fn wait_duration_from(value: Option<&str>) -> Duration {
    let seconds = value.and_then(|text| text.parse::<u64>().ok()).unwrap_or(
        crate::engine::DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT,
    );
    Duration::from_secs(seconds)
}

pub(crate) enum Acquire {
    Taken,
    Busy(String),
}

pub(crate) fn acquire_run(
    root: &Path,
    blt_dir: Option<&[u8]>,
    loop_name: &[u8],
    id: &str,
    pid: u32,
) -> io::Result<Acquire> {
    let _guard = open_guard(root)?;
    let record = read_record(root);
    match record {
        None => {
            write_record(
                root,
                &Record {
                    kind: "run".to_string(),
                    id: id.to_string(),
                    pid: pid.to_string(),
                },
            )?;
            Ok(Acquire::Taken)
        }
        Some(record) if record.id == id => {
            if record.kind == "run" && record.pid != pid.to_string() {
                write_record(
                    root,
                    &Record {
                        kind: "run".to_string(),
                        id: id.to_string(),
                        pid: pid.to_string(),
                    },
                )?;
            }
            Ok(Acquire::Taken)
        }
        Some(record) if record_free(&record, root, blt_dir, loop_name) => {
            write_record(
                root,
                &Record {
                    kind: "run".to_string(),
                    id: id.to_string(),
                    pid: pid.to_string(),
                },
            )?;
            Ok(Acquire::Taken)
        }
        Some(record) => Ok(Acquire::Busy(record.id)),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn acquire_wait(
    root: &Path,
    blt_dir: Option<&[u8]>,
    loop_name: &[u8],
    kind: &str,
    id: &str,
    pid: u32,
    timeout: Duration,
    on_wait: &mut dyn FnMut(&str),
) -> io::Result<Result<(), String>> {
    let started = Instant::now();
    let mut notified = false;
    loop {
        let busy = {
            let _guard = open_guard(root)?;
            let record = read_record(root);
            let free = match &record {
                None => true,
                Some(record) if record.id == id => false,
                Some(record) => record_free(record, root, blt_dir, loop_name),
            };
            if free {
                write_record(
                    root,
                    &Record {
                        kind: kind.to_string(),
                        id: id.to_string(),
                        pid: if kind == "by hand" {
                            String::new()
                        } else {
                            pid.to_string()
                        },
                    },
                )?;
                None
            } else if let Some(record) = record
                && record.id != id
            {
                Some(record.id)
            } else {
                None
            }
        };
        if let Some(holder) = busy {
            if !notified {
                on_wait(&holder);
                notified = true;
            }
            if started.elapsed() >= timeout {
                return Ok(Err(holder));
            }
            std::thread::sleep(Duration::from_millis(100));
        } else {
            return Ok(Ok(()));
        }
    }
}

pub(crate) fn release_run(root: &Path, id: &str) -> io::Result<()> {
    let _guard = open_guard(root)?;
    if let Some(record) = read_record(root)
        && record.kind == "run"
        && record.id == id
    {
        clear_record(root);
    }
    Ok(())
}

pub(crate) fn release_by_hand(root: &Path, id: &str) -> io::Result<()> {
    let _guard = open_guard(root)?;
    if let Some(record) = read_record(root)
        && record.kind == "by hand"
        && record.id == id
    {
        clear_record(root);
    }
    Ok(())
}

pub(crate) fn release_archive(root: &Path, id: &str, pid: u32) -> io::Result<()> {
    let _guard = open_guard(root)?;
    if let Some(record) = read_record(root)
        && record.kind == "archive"
        && record.id == id
        && record.pid == pid.to_string()
    {
        clear_record(root);
    }
    Ok(())
}

pub(crate) fn busy_holder(
    root: &Path,
    blt_dir: Option<&[u8]>,
    loop_name: &[u8],
    id: &str,
) -> io::Result<Option<String>> {
    let _guard = open_guard(root)?;
    let record = read_record(root);
    Ok(match record {
        None => None,
        Some(record) if record.id == id => None,
        Some(record) if record_free(&record, root, blt_dir, loop_name) => None,
        Some(record) => Some(record.id),
    })
}

pub(crate) fn wait_line(holder: &str) -> String {
    format!("waits for the close of {holder}")
}

#[cfg(test)]
mod tests {
    use super::wait_duration_from;
    use std::time::Duration;

    const EXPECTED_DEFAULT_WAIT_SECONDS: u64 = 9 * 60;

    #[test]
    fn wait_duration_uses_the_named_default_without_an_environment_value() {
        assert_eq!(
            wait_duration_from(None),
            Duration::from_secs(EXPECTED_DEFAULT_WAIT_SECONDS)
        );
    }
}

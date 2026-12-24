use super::talk;
use crate::session;
use serde_json::Value;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

fn find_claude(sid: Option<&str>, current_dir: &Path) -> Option<PathBuf> {
    let base = env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".claude"));
    let projects = base.join("projects");
    let mut files = Vec::new();
    collect_jsonl(&projects, &mut files);
    if files.is_empty() {
        return None;
    }
    sort_newest(&mut files);
    if let Some(sid) = sid {
        let name = format!("{sid}.jsonl");
        if let Some(path) = files
            .iter()
            .find(|path| path.file_name().is_some_and(|file| file == name.as_str()))
        {
            return Some(path.clone());
        }
        if let Some(path) = files.iter().find(|path| {
            path.file_name()
                .is_some_and(|file| file.to_string_lossy().contains(sid))
        }) {
            return Some(path.clone());
        }
        if let Some(path) = files.iter().find(|path| file_mentions(path, sid)) {
            return Some(path.clone());
        }
        return None;
    }
    if files.len() == 1 {
        return files.into_iter().next();
    }
    let current = current_dir.to_string_lossy();
    files
        .iter()
        .find(|path| file_mentions(path, &current))
        .cloned()
        .or_else(|| files.into_iter().next())
}

fn find_codex(sid: Option<&str>, current_dir: &Path) -> Option<PathBuf> {
    let base = env::var_os("CODEX_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".codex"));
    let mut files = Vec::new();
    collect_jsonl(&base.join("sessions"), &mut files);
    collect_jsonl(&base.join("archived_sessions"), &mut files);
    if files.is_empty() {
        return None;
    }
    sort_newest(&mut files);
    if let Some(sid) = sid {
        let suffix = format!("-{sid}.jsonl");
        let exact = format!("{sid}.jsonl");
        if let Some(path) = files.iter().find(|path| {
            path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name == exact || name.ends_with(&suffix) || name.contains(sid)
            })
        }) {
            return Some(path.clone());
        }
        if let Some(path) = files.iter().find(|path| file_mentions(path, sid)) {
            return Some(path.clone());
        }
        return None;
    }
    if files.len() == 1 {
        return files.into_iter().next();
    }
    let current = current_dir.to_string_lossy();
    files
        .iter()
        .find(|path| file_mentions(path, &current))
        .cloned()
        .or_else(|| files.into_iter().next())
}

fn find_agy(sid: Option<&str>, current_dir: &Path) -> Option<PathBuf> {
    let base = env::var_os("ANTIGRAVITY_APP_DATA_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").unwrap_or_default())
                .join(".gemini")
                .join("antigravity-cli")
        });
    let brain = base.join("brain");
    if let Some(sid) = sid {
        let logs = brain.join(sid).join(".system_generated").join("logs");
        return ["transcript.jsonl", "transcript_full.jsonl"]
            .into_iter()
            .map(|name| logs.join(name))
            .find(|path| path.is_file());
    }
    let mut files = Vec::new();
    collect_agy(&brain, &mut files);
    if files.is_empty() {
        return None;
    }
    sort_newest(&mut files);
    if files.len() == 1 {
        return files.into_iter().next();
    }
    let current = current_dir.to_string_lossy();
    files
        .iter()
        .find(|path| file_mentions(path, &current))
        .cloned()
        .or_else(|| files.into_iter().next())
}

fn collect_agy(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_dir() {
            continue;
        }
        let logs = path.join(".system_generated").join("logs");
        let compact = logs.join("transcript.jsonl");
        let full = logs.join("transcript_full.jsonl");
        if compact.is_file() {
            out.push(compact);
        } else if full.is_file() {
            out.push(full);
        } else {
            collect_agy(&path, out);
        }
    }
}

fn collect_jsonl(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect_jsonl(&path, out);
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "jsonl") {
            out.push(path);
        }
    }
}

fn sort_newest(files: &mut [PathBuf]) {
    files.sort_by_key(|path| {
        std::cmp::Reverse(fs::metadata(path).and_then(|meta| meta.modified()).ok())
    });
}

fn file_mentions(path: &Path, needle: &str) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut buffer = vec![0u8; 64 * 1024];
    let Ok(read) = io::Read::read(&mut file, &mut buffer) else {
        return false;
    };
    String::from_utf8_lossy(&buffer[..read]).contains(needle)
}

pub(super) fn transcript_dirs(path: &Path) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let Ok(file) = fs::File::open(path) else {
        return out;
    };
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        let Ok(record) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        for cwd in [&record["cwd"], &record["payload"]["cwd"]] {
            if let Some(cwd) = cwd.as_str()
                && seen.insert(cwd.to_string())
            {
                out.push(PathBuf::from(cwd));
            }
        }
    }
    out
}

pub(super) fn state_dir(root: &Path) -> PathBuf {
    let scope = crate::session_state::root_hash(root).unwrap_or_else(|| path_hash(root));
    crate::session_state::state_root()
        .join("blt-loop")
        .join(scope)
        .join("navigator")
}

pub(super) fn current_session_id() -> Option<String> {
    let agent = session::own_agent();
    let key = match agent.as_str() {
        "claude" => "CLAUDE_CODE_SESSION_ID",
        "codex" => "CODEX_THREAD_ID",
        "agy" => "ANTIGRAVITY_CONVERSATION_ID",
        "opencode" => "OPENCODE_SESSION_ID",
        "pi" => "PI_SESSION_ID",
        _ => return None,
    };
    let value = env::var(key).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| format!("{agent}:{value}"))
}

pub(super) fn find_transcript(agent: &str, sid: Option<&str>) -> Option<PathBuf> {
    let current_dir = env::current_dir().unwrap_or_default();
    match agent {
        "claude" => find_claude(sid, &current_dir),
        "codex" => find_codex(sid, &current_dir),
        "agy" => find_agy(sid, &current_dir),
        _ => None,
    }
}

fn role_session() -> bool {
    env::var_os("BLT_LOOP_SUPERVISED").is_some_and(|value| value == "1")
}

pub(super) fn current_session() -> Option<talk::Session> {
    if role_session() {
        return None;
    }
    let id = current_session_id()?;
    let (agent, sid) = id.split_once(':')?;
    Some(talk::Session {
        agent: agent.to_string(),
        sid: sid.to_string(),
        path: find_transcript(agent, Some(sid)).unwrap_or_default(),
    })
}

fn path_hash(path: &Path) -> String {
    let bytes = crate::path_bytes(path);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes.iter() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

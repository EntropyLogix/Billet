use crate::path_bytes;
use crate::session_state;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub(crate) struct Message {
    pub seq: u64,
    pub sender: String,
    pub project: String,
    pub time: String,
    pub text: String,
    pub by: String,
    pub display: String,
    pub wake: Option<Vec<String>>,
}

impl Message {
    fn wakes(&self, reader: &str) -> bool {
        self.wake
            .as_ref()
            .is_none_or(|ids| ids.iter().any(|id| id == ALL || id == reader))
    }
}

pub(crate) const ALL: &str = "all";

#[derive(Clone, Debug)]
pub(crate) struct ChannelRead {
    pub messages: Vec<Message>,
    pub older: usize,
    pub warnings: Vec<String>,
    pub writers: Vec<String>,
    pub other_writers: Vec<String>,
    pub listening: Vec<String>,
    pub next_start: Vec<(String, String)>,
    pub names: Vec<(String, String)>,
    pub wake: bool,
    unreadable: bool,
}

pub(crate) struct ReadLock {
    _lock: File,
}

pub(crate) type ReadRunResult<T> = (Result<(usize, usize, T), ChannelError>, Vec<String>);

pub(crate) struct ListenGuard {
    _lock: File,
    dir: Vec<u8>,
    root: PathBuf,
}

impl Drop for ListenGuard {
    fn drop(&mut self) {
        let _ = touch_seen(&self.dir, &self.root);
    }
}

#[derive(Debug)]
pub(crate) enum ChannelError {
    Lock(String),
    Malformed(PathBuf, String),
    BadMachineId(PathBuf),
    Input(String),
    Io(String),
}

impl ChannelError {
    pub(crate) fn message(&self) -> String {
        match self {
            Self::Lock(text) | Self::Input(text) | Self::Io(text) => text.clone(),
            Self::Malformed(path, reason) => {
                format!(
                    "the channel file {} has a bad record ({reason}).",
                    path.display()
                )
            }
            Self::BadMachineId(path) => {
                format!("machine ID file {} is not valid.", path.display())
            }
        }
    }

    pub(crate) fn next(&self) -> Option<String> {
        match self {
            Self::Malformed(path, _) => Some(format!("Next: check or fix {}", path.display())),
            Self::BadMachineId(path) => Some(format!("Next: fix or remove {}", path.display())),
            _ => None,
        }
    }
}

struct StateData {
    object: Map<String, Value>,
    read: BTreeMap<String, u64>,
    exists: bool,
    valid: bool,
    first_read_done: bool,
    warning: Option<String>,
    project: Option<String>,
    machine: Option<String>,
    seen: Option<String>,
}

fn channel_dir(dir: &[u8]) -> PathBuf {
    PathBuf::from(crate::os_from_bytes(dir)).join("channel")
}

fn canonical(path: &Path) -> PathBuf {
    crate::paths::canonical(path).unwrap_or_else(|_| path.to_path_buf())
}

fn hash(bytes: &[u8]) -> String {
    let mut a = 0xcbf2_9ce4_8422_2325u64;
    let mut b = 0x8422_2325_cbf2_9ce4u64;
    for (index, byte) in bytes.iter().enumerate() {
        a ^= u64::from(*byte);
        a = a.wrapping_mul(0x0000_0100_0000_01b3);
        b ^= u64::from(*byte).wrapping_add(index as u64);
        b = b.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{a:016x}{b:016x}")
}

fn is_valid_machine_id(machine: &str) -> bool {
    let Some((label, rand)) = machine.split_once('-') else {
        return false;
    };
    !label.is_empty()
        && label.bytes().all(|b| b.is_ascii_lowercase())
        && rand.len() == 3
        && rand
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn is_valid_writer_id(name: &str) -> bool {
    let Some((machine, suffix)) = name.split_once('.') else {
        return false;
    };
    suffix.len() == 6
        && suffix
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && is_valid_machine_id(machine)
}

fn new_machine_id() -> Result<String, ChannelError> {
    const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut chars = String::with_capacity(3);
    while chars.len() < 3 {
        let hex = billet::ident::new_claim_id()
            .map_err(|e| ChannelError::Io(format!("cannot make machine ID: {e}.")))?;
        for i in (0..hex.len()).step_by(2) {
            let byte = u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|e| ChannelError::Io(format!("cannot make machine ID: {e}.")))?;
            if byte < 252 {
                chars.push(ALPHABET[(byte % 36) as usize] as char);
                if chars.len() == 3 {
                    break;
                }
            }
        }
    }
    Ok(format!("{}-{chars}", machine_label()))
}

fn validate_machine_id(path: &Path, raw: &str) -> Result<String, ChannelError> {
    let value = raw.trim();
    if is_valid_machine_id(value) {
        Ok(value.to_string())
    } else {
        Err(ChannelError::BadMachineId(path.to_path_buf()))
    }
}

fn machine_label() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

#[cfg(unix)]
fn machine_name() -> String {
    unsafe extern "C" {
        fn gethostname(name: *mut std::ffi::c_char, len: usize) -> std::ffi::c_int;
    }
    let mut buf = [0u8; 256];
    let rc = unsafe { gethostname(buf.as_mut_ptr().cast(), buf.len()) };
    if rc == 0 {
        let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        if let Ok(name) = std::str::from_utf8(&buf[..len]) {
            let trimmed = name.trim();
            if !trimmed.is_empty() && !trimmed.chars().any(char::is_control) {
                return trimmed.to_string();
            }
        }
    }
    "unknown".to_string()
}

#[cfg(windows)]
fn machine_name() -> String {
    std::env::var("COMPUTERNAME")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && !v.chars().any(char::is_control))
        .unwrap_or_else(|| "unknown".to_string())
}

fn machine_id_at(state_root: &Path) -> Result<String, ChannelError> {
    let path = state_root.join("blt-loop").join("machine-id");
    match fs::read_to_string(&path) {
        Ok(value) => return validate_machine_id(&path, &value),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(ChannelError::Io(format!(
                "cannot read {}: {e}.",
                path.display()
            )));
        }
    }
    let parent = path.parent().expect("machine id parent");
    fs::create_dir_all(parent)
        .map_err(|e| ChannelError::Io(format!("cannot make {}: {e}.", parent.display())))?;
    let value = new_machine_id()?;
    let temp = parent.join(format!(
        ".machine-id.tmp.{}.{}",
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(value.as_bytes())?;
        file.sync_data()?;
        fs::hard_link(&temp, &path).or_else(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                Ok(())
            } else {
                Err(e)
            }
        })
    })();
    let _ = fs::remove_file(&temp);
    if let Err(e) = result {
        return Err(ChannelError::Io(format!("cannot make machine ID: {e}.")));
    }
    let id = fs::read_to_string(&path)
        .map_err(|e| ChannelError::Io(format!("cannot read {}: {e}.", path.display())))?;
    validate_machine_id(&path, &id)
}

fn writer_id_at(state_root: &Path, root: &Path) -> Result<(String, String), ChannelError> {
    let real = canonical(root);
    let machine = machine_id_at(state_root)?;
    let short = &hash(&path_bytes(&real))[..6];
    Ok((format!("{machine}.{short}"), machine))
}

fn project(root: &Path) -> String {
    canonical(root)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/".to_string())
}

fn files(dir: &[u8], writer: &str) -> (PathBuf, PathBuf) {
    let base = channel_dir(dir);
    (
        base.join(format!("{writer}.jsonl")),
        base.join(format!("{writer}.json")),
    )
}

fn local_lock_at(state_root: &Path, writer: &str, suffix: &str) -> io::Result<File> {
    let path = state_root
        .join("blt-loop")
        .join("navigator")
        .join("writers");
    fs::create_dir_all(&path)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path.join(format!("{writer}.{suffix}")))?;
    file.lock()?;
    Ok(file)
}

fn listen_lock_at(state_root: &Path, writer: &str) -> io::Result<File> {
    let path = state_root
        .join("blt-loop")
        .join("navigator")
        .join("writers");
    fs::create_dir_all(&path)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path.join(format!("{writer}.listen")))?;
    file.lock_shared()?;
    Ok(file)
}

fn listening_now_at(state_root: &Path, writer: &str) -> bool {
    let path = state_root
        .join("blt-loop")
        .join("navigator")
        .join("writers")
        .join(format!("{writer}.listen"));
    let Ok(file) = OpenOptions::new().read(true).write(true).open(path) else {
        return false;
    };
    match file.try_lock() {
        Ok(()) => false,
        Err(std::fs::TryLockError::WouldBlock) => true,
        Err(std::fs::TryLockError::Error(_)) => false,
    }
}

fn temp_sibling(path: &Path) -> PathBuf {
    let count = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(
        ".{}.tmp.{}.{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id(),
        count
    ))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = temp_sibling(path);
    let result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_data()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn current_path(root: &Path, notes: &[u8]) -> PathBuf {
    let mut key = path_bytes(&canonical(root)).into_owned();
    key.push(0);
    key.extend_from_slice(
        path_bytes(&canonical(&PathBuf::from(crate::os_from_bytes(notes)))).as_ref(),
    );
    session_state::state_root()
        .join("blt-loop")
        .join("navigator")
        .join("shared-chapters")
        .join(hash(&key))
}

pub(super) fn read_current(root: &Path, notes: &[u8]) -> Option<Vec<u8>> {
    fs::read(current_path(root, notes)).ok()
}

pub(super) fn write_current(root: &Path, notes: &[u8], chapter: &[u8]) -> io::Result<()> {
    write_atomic(&current_path(root, notes), chapter)
}

fn valid_text(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    (!text.is_empty() && !text.chars().any(|c| c.is_control())).then(|| text.to_string())
}

fn parse_message(line: &[u8], writer: &str, last: u64) -> Result<Message, String> {
    let value: Value = serde_json::from_slice(line).map_err(|e| format!("invalid JSON: {e}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "record is not a JSON object".to_string())?;
    let seq = object
        .get("n")
        .and_then(Value::as_u64)
        .filter(|&n| n >= 1)
        .ok_or_else(|| "n is missing or not a whole number from 1".to_string())?;
    if last == 0 && seq != 1 {
        return Err("first n must be 1".to_string());
    }
    if last > 0 && Some(seq) != last.checked_add(1) {
        return Err("n is not one more than the last".to_string());
    }
    let by = valid_text(object.get("by")).ok_or_else(|| "by is missing or invalid".to_string())?;
    if !matches!(by.as_str(), "project" | "person" | "person-through") {
        return Err("by is not project, person or person-through".to_string());
    }
    let project = valid_text(object.get("project"))
        .ok_or_else(|| "project is missing or invalid".to_string())?;
    let time =
        valid_text(object.get("time")).ok_or_else(|| "time is missing or invalid".to_string())?;
    let text =
        valid_text(object.get("text")).ok_or_else(|| "text is missing or invalid".to_string())?;
    let wake = match object.get("wake") {
        None => None,
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .map(|item| item.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| "wake is not a list of text".to_string())?,
        ),
        Some(_) => return Err("wake is not a list of text".to_string()),
    };
    Ok(Message {
        seq,
        sender: writer.to_string(),
        project: project.clone(),
        time,
        text,
        by,
        display: project,
        wake,
    })
}

fn read_writer(path: &Path, writer: &str) -> (Vec<Message>, Option<String>, bool) {
    let raw = match fs::read(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (Vec::new(), None, false),
        Err(e) => {
            return (
                Vec::new(),
                Some(format!("Warning: {} cannot be read: {e}", path.display())),
                true,
            );
        }
    };
    let mut messages = Vec::new();
    for (line_no, line) in raw.split_inclusive(|b| *b == b'\n').enumerate() {
        if !line.ends_with(b"\n") {
            return (
                messages,
                Some(format!(
                    "Warning: {} line {} has no newline",
                    path.display(),
                    line_no + 1
                )),
                false,
            );
        }
        let line = &line[..line.len() - 1];
        match parse_message(line, writer, messages.last().map_or(0, |m: &Message| m.seq)) {
            Ok(message) => messages.push(message),
            Err(reason) => {
                return (
                    messages,
                    Some(format!(
                        "Warning: {} line {}: {reason}",
                        path.display(),
                        line_no + 1
                    )),
                    false,
                );
            }
        }
    }
    (messages, None, false)
}

fn own_warning_reason(path: &Path, warning: Option<&str>, fallback: &str) -> String {
    let Some(warning) = warning else {
        return fallback.to_string();
    };
    let prefix = format!("Warning: {} ", path.display());
    let rest = warning.strip_prefix(&prefix).unwrap_or(warning);
    rest.strip_prefix("has a ").unwrap_or(rest).to_string()
}

fn check_own_state(path: &Path, state: &StateData) -> Result<(), ChannelError> {
    if state.exists && !state.valid {
        return Err(ChannelError::Malformed(
            path.to_path_buf(),
            own_warning_reason(path, state.warning.as_deref(), "bad state"),
        ));
    }
    Ok(())
}

fn read_state(path: &Path) -> StateData {
    let raw = match fs::read(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return StateData {
                object: Map::new(),
                read: BTreeMap::new(),
                exists: false,
                valid: false,
                first_read_done: false,
                warning: None,
                project: None,
                machine: None,
                seen: None,
            };
        }
        Err(e) => {
            return StateData {
                object: Map::new(),
                read: BTreeMap::new(),
                exists: true,
                valid: false,
                first_read_done: false,
                warning: Some(format!("Warning: {} cannot be read: {e}", path.display())),
                project: None,
                machine: None,
                seen: None,
            };
        }
    };
    let Ok(Value::Object(mut object)) = serde_json::from_slice(&raw) else {
        return StateData {
            object: Map::new(),
            read: BTreeMap::new(),
            exists: true,
            valid: false,
            first_read_done: false,
            warning: Some(format!("Warning: {} has a bad state", path.display())),
            project: None,
            machine: None,
            seen: None,
        };
    };
    let raw_read = object.remove("read");
    let read_valid = raw_read
        .as_ref()
        .and_then(Value::as_object)
        .is_some_and(|map| map.values().all(Value::is_u64));
    let read: BTreeMap<String, u64> = raw_read
        .as_ref()
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
                .collect()
        })
        .unwrap_or_default();
    let id = valid_text(object.get("id"));
    let project = valid_text(object.get("project"));
    let machine = valid_text(object.get("machine"));
    let seen = valid_text(object.get("seen"));
    let valid =
        id.is_some() && project.is_some() && machine.is_some() && seen.is_some() && read_valid;
    let first_read_done =
        valid && (object.get("first_read") == Some(&Value::Bool(true)) || !read.is_empty());
    let warning = (!valid).then(|| format!("Warning: {} has a bad state", path.display()));
    StateData {
        object,
        read,
        exists: true,
        valid,
        first_read_done,
        warning,
        project: valid.then_some(project).flatten(),
        machine: valid.then_some(machine).flatten(),
        seen: valid.then_some(seen).flatten(),
    }
}

fn write_state(
    path: &Path,
    mut object: Map<String, Value>,
    read: &BTreeMap<String, u64>,
    root: &Path,
    writer: &str,
    mark_first_read: bool,
) -> io::Result<()> {
    object.insert("id".into(), Value::String(writer.into()));
    object.insert("project".into(), Value::String(project(root)));
    object.insert("machine".into(), Value::String(machine_name()));
    object.insert("seen".into(), Value::String(billet::clock::now_iso()));
    object.insert(
        "read".into(),
        serde_json::to_value(read).unwrap_or_else(|_| Value::Object(Map::new())),
    );
    if mark_first_read {
        object.insert("first_read".into(), Value::Bool(true));
    }
    write_atomic(
        path,
        serde_json::to_vec(&Value::Object(object))
            .unwrap()
            .as_slice(),
    )
}

fn all_writers(dir: &[u8]) -> Vec<(String, PathBuf, PathBuf)> {
    let base = channel_dir(dir);
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut writers = BTreeSet::new();
    for entry in entries.flatten() {
        if !entry.path().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(writer) = name
            .strip_suffix(".jsonl")
            .or_else(|| name.strip_suffix(".json"))
            && is_valid_writer_id(writer)
        {
            writers.insert(writer.to_string());
        }
    }
    writers
        .into_iter()
        .map(|writer| {
            let (messages, state) = files(dir, &writer);
            (writer, messages, state)
        })
        .collect()
}

fn display_names(states: &[(String, StateData)]) -> BTreeMap<String, String> {
    let rows: Vec<(&str, &str, &str)> = states
        .iter()
        .map(|(writer, state)| {
            (
                writer.as_str(),
                state.project.as_deref().unwrap_or(writer.as_str()),
                state.machine.as_deref().unwrap_or("unknown"),
            )
        })
        .collect();
    let mut out = BTreeMap::new();
    for &(writer, name, machine) in &rows {
        let same: Vec<_> = rows
            .iter()
            .copied()
            .filter(|(_, n, _)| *n == name)
            .collect();
        let shown = if same.len() == 1 {
            name.to_string()
        } else {
            let same_machine: Vec<_> = same.into_iter().filter(|(_, _, m)| *m == machine).collect();
            if same_machine.len() == 1 {
                format!("{name} ({machine})")
            } else {
                let suffix = writer.rsplit('.').next().unwrap_or(writer);
                let mut picked = None;
                for len in 3..=suffix.len() {
                    let Some(prefix) = suffix.get(..len) else {
                        break;
                    };
                    let unique = same_machine.iter().all(|&(other, _, _)| {
                        if other == writer {
                            return true;
                        }
                        let other_suffix = other.rsplit('.').next().unwrap_or(other);
                        other_suffix.get(..len) != Some(prefix)
                    });
                    if unique {
                        picked = Some(prefix);
                        break;
                    }
                }
                match picked {
                    Some(prefix) => format!("{name} ({machine}, {prefix})"),
                    None => format!("{name} ({machine}, {writer})"),
                }
            }
        };
        let shown = if shown == ALL {
            format!("{ALL} ({machine})")
        } else {
            shown
        };
        out.insert(writer.to_string(), shown);
    }
    out
}

fn is_unread_for(reader: &str, sender: &str, message: &Message, mark: u64) -> bool {
    message.seq > mark && (sender != reader || message.by == "person")
}

fn unread_count(
    reader: &str,
    read_map: &BTreeMap<String, u64>,
    by_writer: &BTreeMap<String, Vec<Message>>,
) -> usize {
    let mut count = 0usize;
    for (sender, messages) in by_writer {
        let mark = read_map.get(sender).copied().unwrap_or(0);
        for message in messages {
            if is_unread_for(reader, sender, message, mark) {
                count += 1;
            }
        }
    }
    count
}

fn read_snapshot(
    state_root: &Path,
    dir: &[u8],
    own: &str,
    apply_fresh: bool,
) -> (ChannelRead, BTreeMap<String, u64>, StateData) {
    let (_, own_state_path) = files(dir, own);
    let own_state = read_state(&own_state_path);
    let fresh = !own_state.exists || (own_state.valid && !own_state.first_read_done);
    let list = all_writers(dir);
    let states: Vec<(String, StateData)> = list
        .iter()
        .map(|(id, _, state_path)| (id.clone(), read_state(state_path)))
        .collect();
    let names = display_names(&states);
    let mut warnings = Vec::new();
    let mut by_writer: BTreeMap<String, Vec<Message>> = BTreeMap::new();
    let mut any_unreadable = false;
    for ((id, messages_path, _), (_, state)) in list.iter().zip(states.iter()) {
        if let Some(warning) = &state.warning {
            warnings.push(warning.clone());
        }
        let (mut messages, warning, unreadable) = read_writer(messages_path, id);
        if let Some(warning) = warning {
            warnings.push(warning);
        }
        if unreadable {
            any_unreadable = true;
        }
        let shown_name = names.get(id).cloned().unwrap_or_else(|| id.clone());
        for message in &mut messages {
            message.display = if message.by == "person" {
                format!("person, {}", message.project)
            } else if message.by == "person-through" {
                format!("person, through {shown_name}")
            } else {
                shown_name.clone()
            };
        }
        by_writer.insert(id.clone(), messages);
    }
    let mut all = Vec::new();
    let mut wake = false;
    for (id, messages) in &by_writer {
        let mark = own_state.read.get(id).copied().unwrap_or(0);
        for message in messages {
            if is_unread_for(own, id, message, mark) {
                wake |= message.wakes(own);
                all.push(message.clone());
            }
        }
    }
    let mut writers = Vec::new();
    let mut other_writers = Vec::new();
    let mut listening = Vec::new();
    let mut next_start = Vec::new();
    for (id, state) in &states {
        let name = names.get(id).cloned().unwrap_or_else(|| id.clone());
        let seen = state.seen.as_deref().unwrap_or("never");
        let is_listening = listening_now_at(state_root, id);
        let status = if is_listening {
            "listens now".to_string()
        } else {
            format!("seen {seen}")
        };
        let read_label = if (state.exists && !state.valid) || any_unreadable {
            "read unknown".to_string()
        } else {
            match unread_count(id, &state.read, &by_writer) {
                0 => "read all".to_string(),
                unread => format!("{unread} not read"),
            }
        };
        let you = if id == own { " (you)" } else { "" };
        writers.push(format!("- {name}{you}: {status}, {read_label}"));
        if id != own {
            other_writers.push(format!("{name}: {status}, {read_label}"));
            if is_listening {
                listening.push(name);
            } else {
                next_start.push((name, seen.to_string()));
            }
        }
    }
    all.sort_by(|a, b| {
        a.time
            .cmp(&b.time)
            .then_with(|| a.sender.cmp(&b.sender))
            .then_with(|| a.seq.cmp(&b.seq))
    });
    let mut next_read = own_state.read.clone();
    let older = if apply_fresh && fresh {
        all.len().saturating_sub(20)
    } else {
        0
    };
    if older > 0 {
        for message in all.drain(..older) {
            next_read
                .entry(message.sender)
                .and_modify(|n| *n = (*n).max(message.seq))
                .or_insert(message.seq);
        }
    }
    for message in &all {
        next_read
            .entry(message.sender.clone())
            .and_modify(|n| *n = (*n).max(message.seq))
            .or_insert(message.seq);
    }
    (
        ChannelRead {
            messages: all,
            older,
            warnings,
            writers,
            other_writers,
            listening,
            next_start,
            names: states
                .iter()
                .map(|(id, _)| {
                    (
                        id.clone(),
                        names.get(id).cloned().unwrap_or_else(|| id.clone()),
                    )
                })
                .collect(),
            wake,
            unreadable: any_unreadable,
        },
        next_read,
        own_state,
    )
}

pub(crate) fn print_warnings(warnings: &[String]) {
    if !warnings.is_empty() {
        let _ = io::stderr().write_all(format!("{}\n", warnings.join("\n")).as_bytes());
    }
}

pub(crate) fn format_message(message: &Message) -> Vec<u8> {
    format!("{} ({}): {}\n", message.display, message.time, message.text).into_bytes()
}

pub(crate) fn format_messages(messages: &[Message], older: usize) -> Vec<u8> {
    let mut out = Vec::new();
    if older > 0 {
        out.extend_from_slice(format!("{older} older messages not shown\n").as_bytes());
    }
    for message in messages {
        out.extend_from_slice(&format_message(message));
    }
    out
}

fn should_mark_first_read(state_root: &Path, dir: &[u8], writer: &str, state: &StateData) -> bool {
    if state.first_read_done {
        return true;
    }
    let (snapshot, _, _) = read_snapshot(state_root, dir, writer, false);
    !snapshot.unreadable && snapshot.messages.len() <= 20
}

fn say_as_at(
    state_root: &Path,
    dir: &[u8],
    root: &Path,
    text: &[u8],
    by: &str,
    wake: &[String],
) -> Result<Message, ChannelError> {
    let text = std::str::from_utf8(text)
        .map_err(|_| ChannelError::Input("message is not valid UTF-8 text.".into()))?;
    if text.is_empty() || text.chars().any(|c| c.is_control()) {
        return Err(ChannelError::Input(
            "message must be one non-empty line without control characters.".into(),
        ));
    }
    let (writer, _) = writer_id_at(state_root, root)?;
    let (path, state_path) = files(dir, &writer);
    let _lock = local_lock_at(state_root, &writer, "lock")
        .map_err(|e| ChannelError::Lock(format!("cannot lock writer: {e}.")))?;
    let state = read_state(&state_path);
    check_own_state(&state_path, &state)?;
    let (raw, messages) = match fs::read(&path) {
        Ok(raw) => {
            let (messages, warning, unreadable) = read_writer(&path, &writer);
            if unreadable {
                return Err(ChannelError::Io(format!("cannot read {}.", path.display())));
            }
            if let Some(reason) = warning {
                let reason = own_warning_reason(&path, Some(&reason), "bad record");
                return Err(ChannelError::Malformed(path, reason));
            }
            (raw, messages)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (Vec::new(), Vec::new()),
        Err(e) => {
            return Err(ChannelError::Io(format!(
                "cannot read {}: {e}.",
                path.display()
            )));
        }
    };
    let mark_first_read = should_mark_first_read(state_root, dir, &writer, &state);
    let seq = messages
        .last()
        .map_or(0, |m| m.seq)
        .checked_add(1)
        .ok_or_else(|| ChannelError::Input("channel message number is at its limit.".into()))?;
    let project_name = project(root);
    let message = Message {
        seq,
        sender: writer.clone(),
        project: project_name.clone(),
        time: billet::clock::now_iso(),
        text: text.into(),
        by: by.into(),
        display: project_name,
        wake: Some(wake.to_vec()),
    };
    let mut line = serde_json::to_vec(&serde_json::json!({
        "n": seq,
        "time": message.time,
        "by": by,
        "project": message.project,
        "text": message.text,
        "wake": wake,
    }))
    .unwrap();
    line.push(b'\n');
    let mut output = raw;
    output.extend_from_slice(&line);
    write_atomic(&path, &output)
        .map_err(|e| ChannelError::Io(format!("cannot write {}: {e}.", path.display())))?;
    write_state(
        &state_path,
        state.object,
        &state.read,
        root,
        &writer,
        mark_first_read,
    )
    .map_err(|e| ChannelError::Io(format!("cannot write {}: {e}.", state_path.display())))?;
    Ok(message)
}

pub(super) fn say_as(
    dir: &[u8],
    root: &Path,
    text: &[u8],
    by: &str,
    wake: &[String],
) -> Result<Message, ChannelError> {
    say_as_at(&session_state::state_root(), dir, root, text, by, wake)
}

pub(crate) fn has_wake(dir: &[u8], root: &Path) -> bool {
    let state_root = session_state::state_root();
    let Ok((writer, _)) = writer_id_at(&state_root, root) else {
        return true;
    };
    let (snapshot, _, own_state) = read_snapshot(&state_root, dir, &writer, true);
    snapshot.wake || (own_state.exists && !own_state.valid)
}

fn lock_read_at(state_root: &Path, root: &Path) -> Result<ReadLock, ChannelError> {
    let (writer, _) = writer_id_at(state_root, root)?;
    local_lock_at(state_root, &writer, "read.lock")
        .map(|lock| ReadLock { _lock: lock })
        .map_err(|e| ChannelError::Lock(format!("cannot lock channel reader: {e}.")))
}

pub(crate) fn lock_read(root: &Path) -> Result<ReadLock, ChannelError> {
    lock_read_at(&session_state::state_root(), root)
}

fn run_read_at<T>(
    state_root: &Path,
    _read_lock: &ReadLock,
    dir: &[u8],
    root: &Path,
    emit: impl FnOnce(&ChannelRead) -> io::Result<(bool, T)>,
) -> ReadRunResult<T> {
    let (writer, _) = match writer_id_at(state_root, root) {
        Ok(id) => id,
        Err(err) => return (Err(err), Vec::new()),
    };
    let (_, state_path) = files(dir, &writer);
    let (snapshot, next_read, own_state) = read_snapshot(state_root, dir, &writer, true);
    if let Err(err) = check_own_state(&state_path, &own_state) {
        return (Err(err), Vec::new());
    }
    let count = snapshot.messages.len();
    let older = snapshot.older;
    let warnings = snapshot.warnings.clone();
    let (commit, result) = match emit(&snapshot) {
        Ok(pair) => pair,
        Err(e) => {
            return (
                Err(ChannelError::Io(format!(
                    "cannot write channel output: {e}."
                ))),
                warnings,
            );
        }
    };
    if commit {
        let _write_lock = match local_lock_at(state_root, &writer, "lock") {
            Ok(lock) => lock,
            Err(e) => {
                return (
                    Err(ChannelError::Lock(format!("cannot lock writer: {e}."))),
                    warnings,
                );
            }
        };
        let latest = read_state(&state_path);
        if let Err(err) = check_own_state(&state_path, &latest) {
            return (Err(err), Vec::new());
        }
        let mut merged_read = latest.read;
        for (sender, seq) in next_read {
            merged_read
                .entry(sender)
                .and_modify(|cur| *cur = (*cur).max(seq))
                .or_insert(seq);
        }
        if let Err(e) = write_state(
            &state_path,
            latest.object,
            &merged_read,
            root,
            &writer,
            true,
        ) {
            return (
                Err(ChannelError::Io(format!(
                    "cannot write {}: {e}.",
                    state_path.display()
                ))),
                warnings,
            );
        }
    }
    (Ok((count, older, result)), warnings)
}

pub(crate) fn with_read_held<T>(
    read_lock: &ReadLock,
    dir: &[u8],
    root: &Path,
    emit: impl FnOnce(&ChannelRead) -> io::Result<(bool, T)>,
) -> ReadRunResult<T> {
    run_read_at(&session_state::state_root(), read_lock, dir, root, emit)
}

pub(crate) fn with_read<T>(
    dir: &[u8],
    root: &Path,
    emit: impl FnOnce(&ChannelRead) -> io::Result<(bool, T)>,
) -> Result<(usize, usize, T), ChannelError> {
    let state_root = session_state::state_root();
    let lock = lock_read_at(&state_root, root)?;
    let (result, warnings) = run_read_at(&state_root, &lock, dir, root, emit);
    drop(lock);
    print_warnings(&warnings);
    result
}

pub(crate) fn own_listening(root: &Path) -> bool {
    let state_root = session_state::state_root();
    writer_id_at(&state_root, root).is_ok_and(|(writer, _)| listening_now_at(&state_root, &writer))
}

pub(crate) fn begin_listen(dir: &[u8], root: &Path) -> Result<ListenGuard, ChannelError> {
    let state_root = session_state::state_root();
    let (writer, _) = writer_id_at(&state_root, root)?;
    touch_seen_at(&state_root, dir, root)?;
    let lock = listen_lock_at(&state_root, &writer)
        .map_err(|e| ChannelError::Lock(format!("cannot lock listener: {e}.")))?;
    Ok(ListenGuard {
        _lock: lock,
        dir: dir.to_vec(),
        root: root.to_path_buf(),
    })
}

pub(super) fn wait_unread(
    dir: &[u8],
    root: &Path,
    mut emit: impl FnMut(&[Message], usize) -> io::Result<()>,
) -> Result<(), ChannelError> {
    let state_root = session_state::state_root();
    let _listen = begin_listen(dir, root)?;
    let mut seen_warnings = BTreeSet::new();
    loop {
        let lock = lock_read_at(&state_root, root)?;
        let (result, warnings) = run_read_at(&state_root, &lock, dir, root, |snapshot| {
            if !snapshot.wake {
                Ok((false, false))
            } else {
                emit(&snapshot.messages, snapshot.older)?;
                Ok((true, true))
            }
        });
        drop(lock);
        let fresh_warnings: Vec<String> = warnings
            .into_iter()
            .filter(|w| seen_warnings.insert(w.clone()))
            .collect();
        print_warnings(&fresh_warnings);
        let (_, _, delivered) = result?;
        if delivered {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub(crate) fn writer_status(
    dir: &[u8],
    root: &Path,
) -> Result<(Vec<String>, Vec<String>), ChannelError> {
    let state_root = session_state::state_root();
    let (own, _) = writer_id_at(&state_root, root)?;
    if let Err(error) = touch_seen_at(&state_root, dir, root)
        && !matches!(error, ChannelError::Malformed(_, _))
    {
        return Err(error);
    }
    let (snapshot, _, _) = read_snapshot(&state_root, dir, &own, false);
    Ok((snapshot.writers, snapshot.warnings))
}

fn touch_seen_at(state_root: &Path, dir: &[u8], root: &Path) -> Result<(), ChannelError> {
    let (writer, _) = writer_id_at(state_root, root)?;
    let (_, state_path) = files(dir, &writer);
    let _lock = local_lock_at(state_root, &writer, "lock")
        .map_err(|e| ChannelError::Lock(format!("cannot lock writer: {e}.")))?;
    let state = read_state(&state_path);
    check_own_state(&state_path, &state)?;
    let mark_first_read = should_mark_first_read(state_root, dir, &writer, &state);
    write_state(
        &state_path,
        state.object,
        &state.read,
        root,
        &writer,
        mark_first_read,
    )
    .map_err(|e| ChannelError::Io(format!("cannot write {}: {e}.", state_path.display())))?;
    Ok(())
}

fn touch_seen(dir: &[u8], root: &Path) -> Result<(), ChannelError> {
    touch_seen_at(&session_state::state_root(), dir, root)
}

pub(crate) struct Sent {
    pub signature: String,
    pub woken: Vec<String>,
    pub later: Vec<(String, String)>,
}

fn named_ids(names: &[(String, String)], spec: &str) -> Vec<Vec<String>> {
    if spec.is_empty() {
        return vec![Vec::new()];
    }
    let mut found = Vec::new();
    for (id, name) in names {
        let Some(rest) = spec.strip_prefix(name.as_str()) else {
            continue;
        };
        let rest = if rest.is_empty() {
            rest
        } else if let Some(rest) = rest.strip_prefix(',') {
            if rest.is_empty() {
                continue;
            }
            rest
        } else {
            continue;
        };
        for mut tail in named_ids(names, rest) {
            tail.push(id.clone());
            tail.sort();
            tail.dedup();
            if !found.contains(&tail) {
                found.push(tail);
            }
        }
    }
    found
}

pub(crate) fn resolve_wake(
    dir: &[u8],
    root: &Path,
    spec: &str,
) -> Result<Vec<String>, ChannelError> {
    if spec == ALL {
        return Ok(vec![ALL.to_string()]);
    }
    let state_root = session_state::state_root();
    let (own, _) = writer_id_at(&state_root, root)?;
    let (snapshot, _, _) = read_snapshot(&state_root, dir, &own, false);
    let mut found = named_ids(&snapshot.names, spec);
    if found.len() == 1 && !found[0].is_empty() {
        return Ok(found.remove(0));
    }
    let shown = snapshot
        .names
        .iter()
        .map(|(_, name)| name.as_str())
        .chain(std::iter::once(ALL))
        .collect::<Vec<_>>()
        .join(", ");
    let what = if found.len() > 1 {
        "unclear"
    } else {
        "unknown"
    };
    Err(ChannelError::Input(format!(
        "{what} name in --wake: {spec}. Names: {shown}."
    )))
}

pub(crate) fn say_recipients(
    dir: &[u8],
    root: &Path,
    wake: &[String],
) -> Result<Sent, ChannelError> {
    let state_root = session_state::state_root();
    let (own, _) = writer_id_at(&state_root, root)?;
    let (snapshot, _, _) = read_snapshot(&state_root, dir, &own, false);
    let mut woken = Vec::new();
    let mut later = Vec::new();
    let mut signature = String::new();
    for (id, name) in &snapshot.names {
        if *id == own {
            signature = name.clone();
            continue;
        }
        let named = wake.iter().any(|item| item == ALL || item == id);
        if named && snapshot.listening.contains(name) {
            woken.push(name.clone());
        } else {
            let seen = snapshot
                .next_start
                .iter()
                .find(|(other, _)| other == name)
                .map_or("listens now", |(_, seen)| seen.as_str());
            later.push((name.clone(), seen.to_string()));
        }
    }
    Ok(Sent {
        signature,
        woken,
        later,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_names_may_hold_commas_and_unclear_lists_are_not_one_answer() {
        let names = |rows: &[(&str, &str)]| -> Vec<(String, String)> {
            rows.iter()
                .map(|(id, name)| (id.to_string(), name.to_string()))
                .collect()
        };
        let known = names(&[("1", "a"), ("2", "b,c"), ("3", "b"), ("4", "c")]);
        assert_eq!(named_ids(&known, "a"), vec![vec!["1".to_string()]]);
        assert_eq!(named_ids(&known, "b,c").len(), 2);
        assert!(named_ids(&known, "d").is_empty());
        assert!(named_ids(&known, "a,").is_empty());
        let plain = names(&[("1", "a"), ("2", "b,c")]);
        assert_eq!(
            named_ids(&plain, "b,c,a"),
            vec![vec!["1".to_string(), "2".to_string()]]
        );
    }

    #[test]
    fn a_message_without_wake_wakes_everyone_and_all_wakes_everyone() {
        let mut message = Message {
            seq: 1,
            sender: "s".into(),
            project: "p".into(),
            time: "t".into(),
            text: "x".into(),
            by: "project".into(),
            display: "p".into(),
            wake: None,
        };
        assert!(message.wakes("r"));
        message.wake = Some(Vec::new());
        assert!(!message.wakes("r"));
        message.wake = Some(vec!["r".into()]);
        assert!(message.wakes("r") && !message.wakes("q"));
        message.wake = Some(vec![ALL.into()]);
        assert!(message.wakes("q"));
    }

    #[test]
    fn a_project_named_all_is_shown_with_its_machine() {
        let state = |project: &str| StateData {
            project: Some(project.to_string()),
            machine: Some("m".to_string()),
            ..read_state(Path::new("/nonexistent-state"))
        };
        let shown = display_names(&[("m.1".to_string(), state("all"))]);
        assert_eq!(shown["m.1"], "all (m)");
    }

    #[test]
    fn valid_writer_ids_and_display_names_handle_collisions_and_bad_state() {
        assert!(is_valid_writer_id("linux-k4p.3f9a2c"));
        assert!(is_valid_writer_id("macos-0az.abcdef"));
        assert!(is_valid_writer_id("windows-123.000fff"));
        assert!(!is_valid_writer_id("channel"));
        assert!(!is_valid_writer_id("copy"));
        assert!(!is_valid_writer_id("a"));
        assert!(!is_valid_writer_id("linux-k4p.3f9a2c (1)"));
        assert!(!is_valid_writer_id("linux-k4p.3F9A2C"));
        assert!(!is_valid_writer_id("linux-k4p.3f9a2"));

        let state = |project: &str, machine: &str| StateData {
            object: Map::new(),
            read: BTreeMap::new(),
            exists: true,
            valid: true,
            first_read_done: false,
            warning: None,
            project: Some(project.to_string()),
            machine: Some(machine.to_string()),
            seen: Some("2026-12-23T00:00:00Z".to_string()),
        };
        let bad_state = StateData {
            object: Map::new(),
            read: BTreeMap::new(),
            exists: true,
            valid: false,
            first_read_done: false,
            warning: Some("bad".to_string()),
            project: None,
            machine: None,
            seen: None,
        };
        let names = display_names(&[
            ("linux-aaa.3f9a2c".into(), state("app", "omv")),
            ("linux-bbb.3f9b1d".into(), state("app", "omv")),
            ("linux-ccc.111222".into(), state("app", "omv")),
            ("macos-ddd.999999".into(), state("app", "mac")),
            ("linux-eee.444444".into(), state("other", "omv")),
            ("linux-fff.555555".into(), bad_state),
        ]);
        assert_eq!(names["linux-aaa.3f9a2c"], "app (omv, 3f9a)");
        assert_eq!(names["linux-bbb.3f9b1d"], "app (omv, 3f9b)");
        assert_eq!(names["linux-ccc.111222"], "app (omv, 111)");
        assert_eq!(names["macos-ddd.999999"], "app (mac)");
        assert_eq!(names["linux-eee.444444"], "other");
        assert_eq!(names["linux-fff.555555"], "linux-fff.555555");

        let same_hash = display_names(&[
            ("linux-aaa.a83f12".into(), state("app", "omv")),
            ("linux-bbb.a83f12".into(), state("app", "omv")),
        ]);
        assert_eq!(same_hash["linux-aaa.a83f12"], "app (omv, linux-aaa.a83f12)");
        assert_eq!(same_hash["linux-bbb.a83f12"], "app (omv, linux-bbb.a83f12)");
    }

    #[test]
    fn machine_name_is_non_empty_and_not_control() {
        let name = machine_name();
        assert!(!name.is_empty());
        assert!(!name.chars().any(char::is_control));
    }

    #[test]
    fn temp_store_round_trip_filters_orders_warns_and_preserves_unknown() {
        let base = std::env::temp_dir().join(format!(
            "blt-chan-unit-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&base);
        let chan = base.join("chan");
        fs::create_dir_all(chan.join("channel")).unwrap();
        let dir_bytes = path_bytes(&chan).into_owned();
        let w1 = "linux-aaa.111111";
        let w2 = "linux-bbb.222222";
        fs::write(
            chan.join("channel").join("copy.json"),
            r#"{"id":"copy","project":"Ghost","machine":"m","seen":"2026-12-23T00:00:00Z","read":{}}"#,
        )
        .unwrap();
        fs::write(
            chan.join("channel").join("copy.jsonl"),
            "{\"n\":1,\"time\":\"2026-12-23T00:00:01Z\",\"by\":\"project\",\"project\":\"Ghost\",\"text\":\"ghost\"}\n",
        )
        .unwrap();
        fs::write(
            chan.join("channel").join("a.json"),
            r#"{"id":"a","project":"Same","machine":"m","seen":"2026-12-23T00:00:00Z","read":{}}"#,
        )
        .unwrap();
        fs::write(
            chan.join("channel").join("b.json"),
            r#"{"id":"b","project":"Same","machine":"m","seen":"2026-12-23T00:00:00Z","read":{}}"#,
        )
        .unwrap();
        fs::write(
            chan.join("channel").join(format!("{w1}.json")),
            format!(
                "{{\"id\":\"{w1}\",\"project\":\"one\",\"machine\":\"m1\",\"seen\":\"2026-12-23T00:00:00Z\",\"read\":{{}},\"extra\":\"ok\"}}\n"
            ),
        )
        .unwrap();
        fs::write(
            chan.join("channel").join(format!("{w1}.jsonl")),
            concat!(
                "{\"n\":1,\"time\":\"2026-12-23T00:00:02Z\",\"by\":\"person\",\"project\":\"one\",\"text\":\"own-person\"}\n",
                "{\"n\":2,\"time\":\"2026-12-23T00:00:03Z\",\"by\":\"person-through\",\"project\":\"one\",\"text\":\"own-through\"}\n",
                "{\"n\":3,\"time\":\"2026-12-23T00:00:04Z\",\"by\":\"project\",\"project\":\"one\",\"text\":\"own-proj\"}\n",
            ),
        )
        .unwrap();
        fs::write(
            chan.join("channel").join(format!("{w2}.json")),
            format!(
                "{{\"id\":\"{w2}\",\"project\":\"two\",\"machine\":\"m2\",\"seen\":\"2026-12-23T00:00:00Z\",\"read\":{{}}}}\n"
            ),
        )
        .unwrap();
        fs::write(
            chan.join("channel").join(format!("{w2}.jsonl")),
            concat!(
                "{\"n\":1,\"time\":\"2026-12-23T00:00:01Z\",\"by\":\"project\",\"project\":\"two\",\"text\":\"foreign\"}\n",
                "broken\n",
                "{\"n\":3,\"time\":\"2026-12-23T00:00:05Z\",\"by\":\"project\",\"project\":\"two\",\"text\":\"after-broken\"}\n",
            ),
        )
        .unwrap();
        let (snap, next_read, own_state) = read_snapshot(&base, &dir_bytes, w1, true);
        assert_eq!(
            snap.messages
                .iter()
                .map(|m| m.text.as_str())
                .collect::<Vec<_>>(),
            vec!["foreign", "own-person"]
        );
        assert_eq!(snap.messages[0].display, "two");
        assert_eq!(snap.messages[1].display, "person, one");
        assert_eq!(snap.warnings.len(), 1);
        assert!(snap.warnings[0].contains("line 2"), "{:?}", snap.warnings);
        assert_eq!(next_read.get(w2).copied(), Some(1));
        assert_eq!(next_read.get(w1).copied(), Some(1));
        assert_eq!(
            own_state.object.get("extra").and_then(Value::as_str),
            Some("ok")
        );
        assert_eq!(snap.other_writers.len(), 1);
        assert_eq!(snap.writers.len(), 2);
        assert!(snap.writers[0].contains("(you)"));
        assert!(snap.writers[0].contains("2 not read"), "{:?}", snap.writers);
        assert!(snap.writers[1].contains("3 not read"), "{:?}", snap.writers);
        let formatted = String::from_utf8(format_messages(&snap.messages, 3)).unwrap();
        assert!(
            formatted.find("3 older messages not shown\n").unwrap()
                < formatted.find("foreign").unwrap(),
            "{formatted}"
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn new_machine_ids_are_valid_alnum_and_parse_message_checks_by() {
        let mut saw_non_hex = false;
        for _ in 0..500 {
            let id = new_machine_id().unwrap();
            assert!(is_valid_machine_id(&id), "{id}");
            assert!(is_valid_writer_id(&format!("{id}.abcdef")), "{id}");
            let (_, rand) = id.split_once('-').unwrap();
            assert_eq!(rand.len(), 3, "{id}");
            assert!(
                rand.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
                "{id}"
            );
            if rand.bytes().any(|b| matches!(b, b'g'..=b'z')) {
                saw_non_hex = true;
            }
        }
        assert!(saw_non_hex, "machine ID random chars must come from a-z0-9");
        let bad = parse_message(
            br#"{"n":1,"time":"2026-12-23T00:00:01Z","by":"bogus","project":"p","text":"hi"}"#,
            "linux-aaa.123456",
            0,
        );
        assert!(bad.is_err());
        for valid in ["project", "person", "person-through"] {
            let line = format!(
                "{{\"n\":1,\"time\":\"2026-12-23T00:00:01Z\",\"by\":\"{valid}\",\"project\":\"p\",\"text\":\"hi\"}}"
            );
            assert!(parse_message(line.as_bytes(), "linux-aaa.123456", 0).is_ok());
        }
    }

    #[test]
    fn store_works_cross_platform_with_explicit_paths() {
        let base = std::env::temp_dir().join(format!(
            "blt-chan-xplat-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&base);
        let state_root = base.join("state");
        let chan = base.join("chan");
        let proj_a = base.join("proj-a");
        let proj_b = base.join("proj-b");
        fs::create_dir_all(&proj_a).unwrap();
        fs::create_dir_all(&proj_b).unwrap();
        let dir_bytes = path_bytes(&chan).into_owned();

        let id1 = machine_id_at(&state_root).unwrap();
        let id2 = machine_id_at(&state_root).unwrap();
        assert_eq!(id1, id2);
        assert!(is_valid_machine_id(&id1), "{id1}");
        let id_path = state_root.join("blt-loop").join("machine-id");
        fs::write(&id_path, "BAD_ID").unwrap();
        let bad_err = machine_id_at(&state_root).unwrap_err();
        assert!(bad_err.message().contains("machine-id"));
        assert!(bad_err.next().is_some());
        fs::remove_file(&id_path).unwrap();
        let id3 = machine_id_at(&state_root).unwrap();
        assert!(is_valid_machine_id(&id3), "{id3}");

        let target = base.join("atomic.txt");
        write_atomic(&target, b"first").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"first");
        write_atomic(&target, b"second").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"second");

        let (writer_a, _) = writer_id_at(&state_root, &proj_a).unwrap();
        let (writer_b, _) = writer_id_at(&state_root, &proj_b).unwrap();
        let wlock = local_lock_at(&state_root, &writer_a, "lock").unwrap();
        let wlock_probe = OpenOptions::new()
            .read(true)
            .write(true)
            .open(
                state_root
                    .join("blt-loop")
                    .join("navigator")
                    .join("writers")
                    .join(format!("{writer_a}.lock")),
            )
            .unwrap();
        assert!(matches!(
            wlock_probe.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        drop(wlock);
        assert!(wlock_probe.try_lock().is_ok());
        drop(wlock_probe);

        assert!(!listening_now_at(&state_root, &writer_a));
        let llock = listen_lock_at(&state_root, &writer_a).unwrap();
        assert!(listening_now_at(&state_root, &writer_a));
        drop(llock);
        assert!(!listening_now_at(&state_root, &writer_a));

        let m1 = say_as_at(&state_root, &dir_bytes, &proj_b, b"one", "project", &[]).unwrap();
        let m2 = say_as_at(&state_root, &dir_bytes, &proj_b, b"two", "project", &[]).unwrap();
        assert_eq!(m1.seq, 1);
        assert_eq!(m2.seq, 2);

        let rlock = lock_read_at(&state_root, &proj_a).unwrap();
        let (no_commit, _) = run_read_at(&state_root, &rlock, &dir_bytes, &proj_a, |snap| {
            assert_eq!(snap.messages.len(), 2);
            Ok((false, ()))
        });
        assert!(no_commit.is_ok());
        let (with_commit, _) = run_read_at(&state_root, &rlock, &dir_bytes, &proj_a, |snap| {
            assert_eq!(snap.messages.len(), 2);
            Ok((true, ()))
        });
        assert!(with_commit.is_ok());
        let (after_commit, _) = run_read_at(&state_root, &rlock, &dir_bytes, &proj_a, |snap| {
            assert!(snap.messages.is_empty());
            Ok((false, ()))
        });
        assert!(after_commit.is_ok());
        drop(rlock);

        let (_, state_a_path) = files(&dir_bytes, &writer_a);
        let state_a_val: Value = serde_json::from_slice(&fs::read(&state_a_path).unwrap()).unwrap();
        assert_eq!(state_a_val["read"][&writer_b], serde_json::json!(2));
        assert_eq!(state_a_val["first_read"], serde_json::json!(true));

        fs::write(&state_a_path, b"{broken").unwrap();
        assert!(say_as_at(&state_root, &dir_bytes, &proj_a, b"nope", "project", &[]).is_err());
        assert_eq!(fs::read(&state_a_path).unwrap(), b"{broken");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parse_message_reports_true_n_errors() {
        let writer = "linux-aaa.123456";
        assert_eq!(
            parse_message(
                br#"{"n":0,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                0,
            )
            .unwrap_err(),
            "n is missing or not a whole number from 1"
        );
        assert_eq!(
            parse_message(
                br#"{"n":0,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                1,
            )
            .unwrap_err(),
            "n is missing or not a whole number from 1"
        );
        assert_eq!(
            parse_message(
                br#"{"n":-1,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                0,
            )
            .unwrap_err(),
            "n is missing or not a whole number from 1"
        );
        assert_eq!(
            parse_message(
                br#"{"n":2,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                0,
            )
            .unwrap_err(),
            "first n must be 1"
        );
        assert_eq!(
            parse_message(
                br#"{"n":3,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                1,
            )
            .unwrap_err(),
            "n is not one more than the last"
        );
        assert_eq!(
            parse_message(
                br#"{"n":1,"time":"2026-12-23T00:00:01Z","by":"project","project":"p","text":"hi"}"#,
                writer,
                1,
            )
            .unwrap_err(),
            "n is not one more than the last"
        );
    }

    #[test]
    fn own_malformed_channel_messages_drop_warning_prefix_and_extra_verb() {
        let base = std::env::temp_dir().join(format!(
            "blt-chan-malformed-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&base);
        let state_root = base.join("state");
        let chan = base.join("chan");
        let proj = base.join("proj");
        fs::create_dir_all(chan.join("channel")).unwrap();
        fs::create_dir_all(&proj).unwrap();
        let dir_bytes = path_bytes(&chan).into_owned();
        let (writer, _) = writer_id_at(&state_root, &proj).unwrap();
        let (jsonl_path, state_path) = files(&dir_bytes, &writer);

        fs::write(&state_path, b"{broken").unwrap();
        let state_err =
            say_as_at(&state_root, &dir_bytes, &proj, b"hi", "project", &[]).unwrap_err();
        assert_eq!(
            state_err.message(),
            format!(
                "the channel file {} has a bad record (bad state).",
                state_path.display()
            )
        );
        fs::remove_file(&state_path).unwrap();

        fs::write(&jsonl_path, b"{broken\n").unwrap();
        let jsonl_err =
            say_as_at(&state_root, &dir_bytes, &proj, b"hi", "project", &[]).unwrap_err();
        let msg = jsonl_err.message();
        assert!(
            msg.starts_with(&format!(
                "the channel file {} has a bad record (line 1: ",
                jsonl_path.display()
            )),
            "{msg}"
        );
        assert!(!msg.contains("Warning:"), "{msg}");
        assert_eq!(
            msg.matches(&jsonl_path.display().to_string()).count(),
            1,
            "{msg}"
        );

        let _ = fs::remove_dir_all(&base);
    }
}

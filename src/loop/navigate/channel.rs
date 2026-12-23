use super::batch::Scope;
use crate::path_bytes;
use crate::session_state;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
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
}

#[derive(Debug)]
pub(crate) enum ChannelError {
    Lock(String),
    Malformed(PathBuf, String),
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
        }
    }

    pub(crate) fn next(&self) -> Option<String> {
        match self {
            Self::Malformed(path, _) => Some(format!(
                "Next: check or fix {} (one JSON object per line with seq, sender, project, time and text)",
                path.display()
            )),
            _ => None,
        }
    }
}

fn channel_path(notes: &[u8]) -> PathBuf {
    PathBuf::from(crate::os_from_bytes(notes)).join("channel.jsonl")
}

fn canonical_bytes(path: &Path) -> Vec<u8> {
    let resolved = crate::paths::canonical(path).unwrap_or_else(|_| path.to_path_buf());
    path_bytes(&resolved).into_owned()
}

fn canonical_notes_bytes(notes: &[u8]) -> Vec<u8> {
    let path = PathBuf::from(crate::os_from_bytes(notes));
    canonical_bytes(&path)
}

fn key_hash(bytes: &[u8]) -> String {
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

fn pair_key(root: &Path, notes: &[u8]) -> String {
    let mut key = canonical_bytes(root);
    key.push(0);
    key.extend_from_slice(&canonical_notes_bytes(notes));
    key_hash(&key)
}

fn cursor_path(root: &Path, notes: &[u8]) -> PathBuf {
    session_state::state_root()
        .join("blt-loop")
        .join("navigator")
        .join("channels")
        .join(pair_key(root, notes))
}

fn current_path(root: &Path, notes: &[u8]) -> PathBuf {
    session_state::state_root()
        .join("blt-loop")
        .join("navigator")
        .join("shared-chapters")
        .join(pair_key(root, notes))
}

fn temp_sibling(path: &Path) -> PathBuf {
    let count = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "tmp".to_string());
    path.with_file_name(format!(".{name}.tmp.{}.{count}", std::process::id()))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = temp_sibling(path);
    let result = (|| -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp)?;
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

pub(super) fn read_current(root: &Path, notes: &[u8]) -> Option<Vec<u8>> {
    fs::read(current_path(root, notes)).ok()
}

pub(super) fn write_current(root: &Path, notes: &[u8], chapter: &[u8]) -> io::Result<()> {
    write_atomic(&current_path(root, notes), chapter)
}

fn single_line(text: &str) -> bool {
    !text.is_empty()
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}'))
}

fn required_text<'a>(
    obj: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<&'a str> {
    obj.get(key)
        .and_then(serde_json::Value::as_str)
        .filter(|text| single_line(text))
}

fn parse_line(line: &str, last_seq: u64) -> Result<Message, String> {
    let value = serde_json::from_str::<serde_json::Value>(line)
        .map_err(|error| format!("invalid JSON: {error}"))?;
    let Some(obj) = value.as_object() else {
        return Err("record is not a JSON object".to_string());
    };
    if obj.len() != 5 {
        return Err("record must have exactly seq, sender, project, time and text".to_string());
    }
    let Some(seq) = obj
        .get("seq")
        .and_then(serde_json::Value::as_u64)
        .filter(|&seq| seq >= 1)
    else {
        return Err("seq is missing or not a whole number from 1".to_string());
    };
    if seq <= last_seq {
        return Err("seq is not greater than the last".to_string());
    }
    let Some(sender) = required_text(obj, "sender") else {
        return Err("sender is missing or not one line".to_string());
    };
    let Some(project) = required_text(obj, "project") else {
        return Err("project is missing or not one line".to_string());
    };
    let Some(time) = required_text(obj, "time") else {
        return Err("time is missing or not one line".to_string());
    };
    let Some(text) = required_text(obj, "text") else {
        return Err("text is missing or not one line".to_string());
    };
    Ok(Message {
        seq,
        sender: sender.to_string(),
        project: project.to_string(),
        time: time.to_string(),
        text: text.to_string(),
    })
}

fn read_messages(path: &Path) -> Result<(Vec<u8>, Vec<Message>), ChannelError> {
    let raw = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()));
        }
        Err(error) => {
            return Err(ChannelError::Io(format!(
                "cannot read {}: {error}.",
                path.display()
            )));
        }
    };
    if raw.is_empty() {
        return Ok((raw, Vec::new()));
    }
    if !raw.ends_with(b"\n") {
        return Err(ChannelError::Malformed(
            path.to_path_buf(),
            "last line has no newline".to_string(),
        ));
    }
    let mut messages = Vec::new();
    let mut last_seq = 0u64;
    for line in raw.split(|byte| *byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let text = std::str::from_utf8(line).map_err(|_| {
            ChannelError::Malformed(path.to_path_buf(), "line is not UTF-8".to_string())
        })?;
        let message = parse_line(text, last_seq)
            .map_err(|reason| ChannelError::Malformed(path.to_path_buf(), reason))?;
        last_seq = message.seq;
        messages.push(message);
    }
    Ok((raw, messages))
}

fn read_cursor(path: &Path) -> u64 {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn write_cursor(path: &Path, value: u64) -> io::Result<()> {
    write_atomic(path, format!("{value}\n").as_bytes())
}

fn cursor_lock(path: &Path) -> io::Result<File> {
    let lock = path.with_extension("lock");
    if let Some(parent) = lock.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock)?;
    file.lock()?;
    Ok(file)
}

fn acquire_notes_scope(notes: &[u8]) -> Result<Scope, ChannelError> {
    let scope = Scope::notes(notes, None).map_err(|err| {
        ChannelError::Lock(format!(
            "cannot lock navigator notes at {}: {}.",
            err.path.display(),
            err.error
        ))
    })?;
    scope.recover_notes(None).map_err(|err| {
        ChannelError::Lock(format!(
            "cannot recover {} (journal {}): {}.",
            err.failure.path.display(),
            err.journal.display(),
            err.failure.error
        ))
    })?;
    Ok(scope)
}

fn sender_id(root: &Path) -> String {
    String::from_utf8_lossy(&canonical_bytes(root)).into_owned()
}

pub(crate) fn format_message(message: &Message) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(message.project.as_bytes());
    out.extend_from_slice(b" (");
    out.extend_from_slice(message.time.as_bytes());
    out.extend_from_slice(b"): ");
    out.extend_from_slice(message.text.as_bytes());
    out.push(b'\n');
    out
}

pub(super) fn say(notes: &[u8], root: &Path, text: &[u8]) -> Result<Message, ChannelError> {
    let text = std::str::from_utf8(text)
        .map_err(|_| ChannelError::Input("message is not valid UTF-8 text.".to_string()))?;
    if !single_line(text) {
        return Err(ChannelError::Input(
            "message must be one non-empty line without control characters.".to_string(),
        ));
    }
    let notes_bytes = canonical_notes_bytes(notes);
    let _scope = acquire_notes_scope(&notes_bytes)?;
    let path = channel_path(&notes_bytes);
    let (mut raw, messages) = read_messages(&path)?;
    let last_seq = messages.last().map_or(0, |item| item.seq);
    let seq = last_seq.checked_add(1).ok_or_else(|| {
        ChannelError::Input("channel message number is at its limit.".to_string())
    })?;
    let canonical_root = crate::paths::canonical(root).unwrap_or_else(|_| root.to_path_buf());
    let sender = sender_id(root);
    let project = canonical_root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/".to_string());
    let message = Message {
        seq,
        sender: sender.clone(),
        project,
        time: billet::clock::now_iso(),
        text: text.to_string(),
    };
    let value = serde_json::json!({
        "seq": message.seq,
        "sender": message.sender,
        "project": message.project,
        "time": message.time,
        "text": message.text,
    });
    let mut line = serde_json::to_vec(&value)
        .map_err(|error| ChannelError::Io(format!("cannot encode channel record: {error}.")))?;
    line.push(b'\n');
    raw.extend_from_slice(&line);
    write_atomic(&path, &raw)
        .map_err(|error| ChannelError::Io(format!("cannot write {}: {error}.", path.display())))?;
    let cursor = cursor_path(root, &notes_bytes);
    let _cursor_lock = cursor_lock(&cursor)
        .map_err(|error| ChannelError::Lock(format!("cannot lock channel cursor: {error}.")))?;
    let seen = read_cursor(&cursor);
    let has_unread_foreign_before = messages
        .iter()
        .any(|item| item.seq > seen && item.seq < message.seq && item.sender != sender);
    let next_cursor = if has_unread_foreign_before {
        seen
    } else {
        message.seq.max(seen)
    };
    write_cursor(&cursor, next_cursor)
        .map_err(|error| ChannelError::Io(format!("cannot write channel cursor: {error}.")))?;
    Ok(message)
}

pub(crate) fn has_unread(notes: &[u8], root: &Path) -> bool {
    let notes_bytes = canonical_notes_bytes(notes);
    let cursor = cursor_path(root, &notes_bytes);
    let seen = read_cursor(&cursor);
    let path = channel_path(&notes_bytes);
    let file = match fs::File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
        Err(_) => return true,
    };
    let sender = sender_id(root);
    let mut last_seq = 0u64;
    for line in BufReader::new(file).lines() {
        let Ok(line) = line else {
            return true;
        };
        if line.is_empty() {
            continue;
        }
        let Ok(message) = parse_line(&line, last_seq) else {
            return true;
        };
        last_seq = message.seq;
        if message.seq > seen && message.sender != sender {
            return true;
        }
    }
    false
}

pub(crate) fn with_unread<T>(
    notes: &[u8],
    root: &Path,
    emit: impl FnOnce(&[Message]) -> io::Result<T>,
) -> Result<(usize, T), ChannelError> {
    let notes_bytes = canonical_notes_bytes(notes);
    let _scope = acquire_notes_scope(&notes_bytes)?;
    let path = channel_path(&notes_bytes);
    let (_raw, messages) = read_messages(&path)?;
    let cursor = cursor_path(root, &notes_bytes);
    let _cursor_lock = cursor_lock(&cursor)
        .map_err(|error| ChannelError::Lock(format!("cannot lock channel cursor: {error}.")))?;
    let seen = read_cursor(&cursor);
    let sender = sender_id(root);
    let unread = messages
        .iter()
        .filter(|message| message.seq > seen && message.sender != sender)
        .cloned()
        .collect::<Vec<_>>();
    let high = messages
        .last()
        .map_or(seen, |message| message.seq)
        .max(seen);
    let count = unread.len();
    let result = emit(&unread)
        .map_err(|error| ChannelError::Io(format!("cannot write channel output: {error}.")))?;
    if high > seen {
        write_cursor(&cursor, high)
            .map_err(|error| ChannelError::Io(format!("cannot write channel cursor: {error}.")))?;
    }
    Ok((count, result))
}

pub(super) fn wait_unread(
    notes: &[u8],
    root: &Path,
    mut emit: impl FnMut(&[Message]) -> io::Result<()>,
) -> Result<(), ChannelError> {
    let (count, ()) = with_unread(notes, root, |messages| {
        if messages.is_empty() {
            Ok(())
        } else {
            emit(messages)
        }
    })?;
    if count > 0 {
        return Ok(());
    }
    loop {
        std::thread::sleep(Duration::from_millis(50));
        if !has_unread(notes, root) {
            continue;
        }
        let (count, ()) = with_unread(notes, root, |messages| {
            if messages.is_empty() {
                Ok(())
            } else {
                emit(messages)
            }
        })?;
        if count > 0 {
            return Ok(());
        }
    }
}

use crate::issue::{Issue, command, note_fields, value, verdict};
use serde_json::value::RawValue;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};

pub(crate) use billet::hold::pid_running;

#[derive(Clone, Debug, Default)]
pub(crate) struct SessionLimits {
    limits: std::collections::BTreeMap<String, usize>,
}

impl SessionLimits {
    pub(crate) fn parse(text: &str) -> SessionLimits {
        let mut limits = std::collections::BTreeMap::new();
        let Some(value) = crate::json::stream(text.as_bytes()).and_then(|mut items| items.pop())
        else {
            return SessionLimits { limits };
        };
        for (agent, count) in value.fields().unwrap_or_default() {
            if let Some(number) = count.num()
                && number >= 1.0
                && number == number.floor()
                && number <= 99.0
            {
                limits.insert(agent.clone(), number as usize);
            }
        }
        SessionLimits { limits }
    }

    pub(crate) fn limit(&self, agent: &str) -> Option<usize> {
        self.limits.get(agent).copied()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.limits.is_empty()
    }
}

pub(crate) fn project_lock(state: &SessionState) -> io::Result<std::fs::File> {
    let dir = state.dir.parent().unwrap_or(&state.dir);
    fs::create_dir_all(dir)?;
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("agents.lock"))?;
    file.lock()?;
    Ok(file)
}

pub(crate) fn session_active(dir: &Path) -> bool {
    session_running(dir)
}

fn session_agent(dir: &Path) -> Option<Option<String>> {
    match fs::read(dir.join("info")) {
        Ok(bytes) => {
            let found = crate::text::lines(&bytes)
                .rev()
                .find_map(|line| {
                    line.strip_prefix(b"agent=")
                        .map(|value| String::from_utf8_lossy(value).into_owned())
                })
                .filter(|found| !found.is_empty());
            Some(found)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(None),
    }
}

fn dir_has_files(dir: &Path) -> bool {
    match fs::read_dir(dir) {
        Ok(entries) => entries.flatten().next().is_some(),
        Err(_) => true,
    }
}

struct AgentScan {
    count: usize,
    matching: usize,
    unknown: bool,
    failed: bool,
}

fn scan_agent_sessions(state: &SessionState, agent: &str) -> AgentScan {
    let mut scan = AgentScan {
        count: 0,
        matching: 0,
        unknown: false,
        failed: false,
    };
    let Some(project) = state.dir.parent() else {
        scan.failed = true;
        return scan;
    };
    let issues = match fs::read_dir(project) {
        Ok(issues) => issues,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return scan,
        Err(_) => {
            scan.failed = true;
            return scan;
        }
    };
    for issue in issues {
        let Ok(issue) = issue else {
            scan.failed = true;
            continue;
        };
        if issue.file_name() == std::ffi::OsStr::new("navigator") {
            continue;
        }
        match issue.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(_) => {
                scan.failed = true;
                continue;
            }
        }
        let sessions = match fs::read_dir(issue.path().join("sessions")) {
            Ok(sessions) => sessions,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => {
                scan.failed = true;
                continue;
            }
        };
        for session in sessions {
            let Ok(session) = session else {
                scan.failed = true;
                continue;
            };
            match session.file_type() {
                Ok(kind) if kind.is_dir() => {}
                Ok(_) => continue,
                Err(_) => {
                    scan.failed = true;
                    continue;
                }
            }
            let dir = session.path();
            if !session_active(&dir) {
                continue;
            }
            match session_agent(&dir) {
                Some(Some(found)) => {
                    if found == agent {
                        scan.count += 1;
                        scan.matching += 1;
                    }
                }
                Some(None) => {
                    scan.count += 1;
                    scan.unknown = true;
                }
                None if dir.join("pid").exists() || dir_has_files(&dir) => {
                    scan.count += 1;
                    scan.unknown = true;
                }
                None => {}
            }
        }
    }
    scan
}

fn active_agent_sessions(state: &SessionState, agent: &str) -> Option<usize> {
    let scan = scan_agent_sessions(state, agent);
    (!scan.failed).then_some(scan.count)
}

pub(crate) enum AgentSessions {
    Running,
    NoRunning,
    Uncountable,
}

pub(crate) fn agent_sessions(state: &SessionState, agent: &str) -> AgentSessions {
    let scan = scan_agent_sessions(state, agent);
    if scan.matching > 0 {
        AgentSessions::Running
    } else if scan.failed || scan.unknown {
        AgentSessions::Uncountable
    } else {
        AgentSessions::NoRunning
    }
}

pub(crate) fn agent_has_room(state: &SessionState, limits: &SessionLimits, agent: &str) -> bool {
    match limits.limit(agent) {
        None => true,
        Some(max) => match active_agent_sessions(state, agent) {
            Some(count) => count < max,
            None => false,
        },
    }
}

pub(crate) fn state_root() -> PathBuf {
    match env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty()) {
        Some(base) => PathBuf::from(base),
        None => {
            let home = env::var_os("HOME").unwrap_or_default();
            let mut base = home;
            base.push("/.local/state");
            PathBuf::from(base)
        }
    }
}

pub(crate) fn root_hash(root: &Path) -> Option<String> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();
    let root = crate::paths::canonical(root).ok()?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let cached = cache
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&root)
        .cloned();
    if let Some(hash) = cached {
        return Some(hash);
    }
    let hash = root_hash_uncached(&root)?;
    cache
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(root, hash.clone());
    Some(hash)
}

fn root_hash_uncached(root: &Path) -> Option<String> {
    let mut child = command("git", root)
        .ok()?
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    {
        let mut stdin = child.stdin.take()?;
        match stdin.write_all(&crate::path_bytes(root)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
            Err(_) => return None,
        }
    }
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let prefix = text.get(..16)?;
    prefix
        .bytes()
        .all(|b| b.is_ascii_hexdigit())
        .then(|| prefix.to_string())
}

pub(crate) fn session_running(dir: &Path) -> bool {
    if session_held(dir) {
        return true;
    }
    session_process_running(dir)
}

pub(crate) fn session_process_running(dir: &Path) -> bool {
    if dir.join("exit").is_file() {
        return false;
    }
    let pid_path = dir.join("pid");
    let Ok(meta) = fs::metadata(&pid_path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    let Ok(pid) = fs::read(pid_path) else {
        return false;
    };
    let pid: Vec<u8> = pid
        .into_iter()
        .rev()
        .skip_while(|b| *b == b'\n')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    pid_running(&pid)
}

pub(crate) const REPORT_LOCK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

pub(crate) enum LiveLock {
    Free { _lock: fs::File },
    Missing,
    Held,
}

fn open_supervised(dir: &Path, write: bool) -> io::Result<fs::File> {
    let path = dir.join("supervised");
    let meta = fs::metadata(&path)?;
    if !meta.is_file() {
        return Err(io::Error::other("supervised is not a regular file"));
    }
    let file = fs::OpenOptions::new().read(true).write(write).open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("supervised is not a regular file"));
    }
    Ok(file)
}

pub(crate) fn session_held(dir: &Path) -> bool {
    let Ok(file) = open_supervised(dir, false) else {
        return false;
    };
    matches!(file.try_lock_shared(), Err(fs::TryLockError::WouldBlock))
}

pub(crate) fn lock_session_live(dir: &Path) -> io::Result<fs::File> {
    let file = open_supervised(dir, true)?;
    file.lock()?;
    Ok(file)
}

pub(crate) fn try_lock_session_live_shared(dir: &Path) -> io::Result<LiveLock> {
    let file = match open_supervised(dir, false) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(LiveLock::Missing),
        Err(error) => return Err(error),
    };
    match file.try_lock_shared() {
        Ok(()) => Ok(LiveLock::Free { _lock: file }),
        Err(fs::TryLockError::WouldBlock) => Ok(LiveLock::Held),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

pub(crate) fn try_lock_session_report(dir: &Path) -> io::Result<Option<fs::File>> {
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("report.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

pub(crate) fn try_lock_session_report_until(
    dir: &Path,
    timeout: std::time::Duration,
) -> io::Result<Option<fs::File>> {
    let started = std::time::Instant::now();
    loop {
        match try_lock_session_report(dir)? {
            Some(lock) => return Ok(Some(lock)),
            None => {
                let elapsed = started.elapsed();
                if elapsed >= timeout {
                    return Ok(None);
                }
                let remaining = timeout - elapsed;
                std::thread::sleep(remaining.min(std::time::Duration::from_millis(50)));
            }
        }
    }
}

pub(crate) fn write_exit_atomic(dir: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = dir.join("exit.loop-tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, dir.join("exit"))
}

pub(crate) fn join_session_live(dir: &Path) -> io::Result<Option<fs::File>> {
    match open_supervised(dir, true) {
        Ok(file) => {
            file.lock()?;
            Ok(Some(file))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(crate) fn session_failed_start(dir: &Path) -> bool {
    if dir.join("pid").exists() || dir.join("log").exists() {
        return false;
    }
    let exit = dir.join("exit");
    if !exit.exists() || !exit.is_file() {
        return true;
    }
    match fs::read(exit) {
        Ok(bytes) => {
            let end = bytes.iter().rposition(|&b| b != b'\n').map_or(0, |i| i + 1);
            let exit = &bytes[..end];
            exit.is_empty()
                || exit == b"1"
                || (!exit.iter().all(u8::is_ascii_digit) && exit != b"stopped" && exit != b"gone")
        }
        Err(_) => true,
    }
}

pub enum StartBlock {
    Running,
    ReportExists,
    AlreadyRan,
    AuditLimit,
}

#[cfg(unix)]
fn lock_write_dir(dir: &Path) -> io::Result<Option<fs::File>> {
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    Ok(Some(lock))
}

#[cfg(not(unix))]
fn lock_write_dir(_dir: &Path) -> io::Result<Option<fs::File>> {
    Ok(None)
}

pub(crate) fn lock_write_path(path: &Path) -> io::Result<Option<fs::File>> {
    lock_write_dir(path.parent().unwrap_or_else(|| Path::new(".")))
}

fn lock_write_paths<'a>(
    paths: impl IntoIterator<Item = &'a Path>,
) -> io::Result<Vec<Option<fs::File>>> {
    let mut dirs: Vec<&Path> = paths.into_iter().filter_map(Path::parent).collect();
    dirs.sort();
    dirs.dedup();
    let mut locks = Vec::with_capacity(dirs.len());
    for dir in dirs {
        locks.push(lock_write_dir(dir)?);
    }
    Ok(locks)
}

pub(crate) fn set_value(path: &Path, key: &str, value_str: &str) -> io::Result<()> {
    let _lock = lock_write_path(path)?;
    set_value_locked(path, key, value_str)
}

fn set_value_locked(path: &Path, key: &str, value_str: &str) -> io::Result<()> {
    let text = fs::read(path)?;
    let prefix = format!("{key}=");
    let mut out = Vec::new();
    for line in crate::text::lines(&text) {
        if !line.starts_with(prefix.as_bytes()) {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out.extend_from_slice(prefix.as_bytes());
    out.extend_from_slice(value_str.as_bytes());
    out.push(b'\n');
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".loop-tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, &out)?;
    fs::rename(&tmp, path)
}

pub(crate) fn cksum(data: &[u8]) -> String {
    let mut c: u32 = 0;
    let step = |byte: u8, c: &mut u32| {
        *c ^= u32::from(byte) << 24;
        for _ in 0..8 {
            *c = (*c << 1)
                ^ if *c & 0x8000_0000 != 0 {
                    0x04c1_1db7
                } else {
                    0
                };
        }
    };
    for &byte in data {
        step(byte, &mut c);
    }
    let mut length = data.len();
    while length != 0 {
        step((length & 0xff) as u8, &mut c);
        length >>= 8;
    }
    format!("{} {}", !c, data.len())
}

pub(crate) fn sessions_line(fields: &[(&str, &str)]) -> Vec<u8> {
    let mut out = b"{".to_vec();
    for (index, (key, text)) in fields.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(serde_json::to_string(key).unwrap_or_default().as_bytes());
        out.push(b':');
        out.extend_from_slice(serde_json::to_string(text).unwrap_or_default().as_bytes());
    }
    out.extend_from_slice(b"}\n");
    out
}

pub(crate) fn record_session(
    root: &Path,
    docs: &str,
    dir: &Path,
    exit_code: Option<&str>,
) -> io::Result<()> {
    let info = dir.join("info");
    let get = |key: &str| value(&info, key).unwrap_or_default();
    let exit = exit_code.map(String::from).unwrap_or_else(|| {
        fs::read(dir.join("exit"))
            .map(|bytes| {
                String::from_utf8_lossy(&bytes)
                    .trim_end_matches('\n')
                    .to_string()
            })
            .unwrap_or_default()
    });
    let line = sessions_line(&[
        ("role", &get("role")),
        ("round", &get("round")),
        ("auditor", &get("auditor")),
        ("agent", &get("agent")),
        ("model", &get("model")),
        ("effort", &get("effort")),
        ("session", &get("sid")),
        ("started", &get("started")),
        ("part_started", &get("part")),
        ("run", &get("run")),
        ("ended", &get("ended")),
        ("exit", &exit),
        ("question", &get("question")),
    ]);
    let file = root.join(docs).join("sessions.jsonl");
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    out.write_all(&line)
}

const COMBINED_MARKER: &[u8] = b"# state";

pub(crate) fn encode_profile_name(name: &str) -> String {
    if !name.chars().any(|ch| ch == '\\' || ch.is_control()) {
        return name.to_string();
    }
    let mut out = String::from("\\0");
    for ch in name.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{{{:x}}}", other as u32);
            }
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn decode_profile_name(text: &str) -> String {
    let Some(rest) = text.strip_prefix("\\0") else {
        return text.to_string();
    };
    let mut out = String::new();
    let mut chars = rest.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let mut hex = String::new();
                if chars.peek() == Some(&'{') {
                    chars.next();
                    for next in chars.by_ref() {
                        if next == '}' {
                            break;
                        }
                        hex.push(next);
                    }
                }
                if let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(found) = char::from_u32(code)
                {
                    out.push(found);
                }
            }
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

pub(crate) fn role_table_part(bytes: &[u8]) -> &[u8] {
    let mut start = 0usize;
    while start < bytes.len() {
        let end = bytes[start..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(bytes.len(), |offset| start + offset);
        if &bytes[start..end] == COMBINED_MARKER {
            return &bytes[..start];
        }
        start = end + 1;
    }
    bytes
}

pub(crate) fn has_combined(bytes: &[u8]) -> bool {
    role_table_part(bytes).len() != bytes.len()
        || bytes.starts_with(b"# state\n")
        || bytes == COMBINED_MARKER
}

pub(crate) fn combined_settings(bytes: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if !has_combined(bytes) {
        return out;
    }
    let mut after = false;
    for line in crate::text::lines(bytes) {
        if !after {
            if line == COMBINED_MARKER {
                after = true;
            }
            continue;
        }
        if let Some(pos) = line.iter().position(|byte| *byte == b'=') {
            out.push((
                String::from_utf8_lossy(&line[..pos]).into_owned(),
                String::from_utf8_lossy(&line[pos + 1..]).into_owned(),
            ));
        }
    }
    out
}

pub(crate) fn stored_setting(key: &str, value_str: &str) -> String {
    if key == "profile" {
        encode_profile_name(value_str)
    } else {
        value_str.to_string()
    }
}

pub(crate) fn decoded_setting(key: &str, value_str: &str) -> String {
    if key == "profile" {
        decode_profile_name(value_str)
    } else {
        value_str.to_string()
    }
}

pub(crate) fn put_setting(settings: &mut Vec<(String, String)>, key: &str, value_str: &str) {
    settings.retain(|(known, _)| known != key);
    settings.push((key.to_string(), stored_setting(key, value_str)));
}

pub(crate) fn setting_raw(settings: &[(String, String)], key: &str) -> Option<String> {
    settings
        .iter()
        .rev()
        .find(|(known, _)| known == key)
        .map(|(_, value)| value.clone())
}

pub(crate) fn setting_value_of(settings: &[(String, String)], key: &str) -> Option<String> {
    setting_raw(settings, key).map(|value| decoded_setting(key, &value))
}

pub(crate) fn build_combined(table: &[u8], settings: &[(String, String)]) -> Vec<u8> {
    let table = role_table_part(table);
    let mut out = table.to_vec();
    if !out.is_empty() && out.last() != Some(&b'\n') {
        out.push(b'\n');
    }
    out.extend_from_slice(COMBINED_MARKER);
    out.push(b'\n');
    for (key, value_str) in settings {
        out.extend_from_slice(key.as_bytes());
        out.push(b'=');
        out.extend_from_slice(value_str.as_bytes());
        out.push(b'\n');
    }
    out
}

pub(crate) enum WriteContent {
    Bytes(Vec<u8>),
    #[cfg(unix)]
    Symlink(PathBuf),
}

pub(crate) struct PendingWrite {
    pub path: PathBuf,
    pub temp: PathBuf,
    pub content: WriteContent,
}

enum OldFile {
    Missing,
    Bytes(Vec<u8>),
    #[cfg(unix)]
    Symlink(PathBuf),
}

fn snapshot_old(path: &Path) -> io::Result<OldFile> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(OldFile::Missing),
        Err(error) => Err(error),
        Ok(meta) => {
            #[cfg(unix)]
            if meta.file_type().is_symlink() {
                return Ok(OldFile::Symlink(fs::read_link(path)?));
            }
            if meta.is_file() {
                return Ok(OldFile::Bytes(fs::read(path)?));
            }
            Err(io::Error::other(format!(
                "{} is not a file",
                path.display()
            )))
        }
    }
}

fn restore_old(path: &Path, old: &OldFile) {
    let _ = fs::remove_file(path);
    match old {
        OldFile::Missing => {}
        OldFile::Bytes(bytes) => {
            let _ = fs::write(path, bytes);
        }
        #[cfg(unix)]
        OldFile::Symlink(target) => {
            let _ = std::os::unix::fs::symlink(target, path);
        }
    }
}

pub(crate) struct Aside {
    pub from: PathBuf,
    pub to: PathBuf,
}

pub(crate) fn aside_path(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".loop-old");
    PathBuf::from(value)
}

fn remove_path(path: &Path) {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            let _ = fs::remove_dir_all(path);
        }
        Ok(_) => {
            let _ = fs::remove_file(path);
        }
        Err(_) => {}
    }
}

fn put_back(moved: &[Aside]) {
    for item in moved.iter().rev() {
        let _ = fs::rename(&item.to, &item.from);
    }
}

pub(crate) fn drop_aside(moved: &[Aside]) {
    for item in moved {
        remove_path(&item.to);
    }
}

pub(crate) fn publish_writes(writes: &[PendingWrite], aside: &[PathBuf]) -> io::Result<Vec<Aside>> {
    let _locks = lock_write_paths(
        writes
            .iter()
            .flat_map(|item| [item.path.as_path(), item.temp.as_path()])
            .chain(aside.iter().map(PathBuf::as_path)),
    )?;
    publish_writes_locked(writes, aside)
}

fn publish_writes_locked(writes: &[PendingWrite], aside: &[PathBuf]) -> io::Result<Vec<Aside>> {
    for (staged, item) in writes.iter().enumerate() {
        let result = match &item.content {
            WriteContent::Bytes(bytes) => fs::write(&item.temp, bytes),
            #[cfg(unix)]
            WriteContent::Symlink(target) => {
                let removed = match fs::remove_file(&item.temp) {
                    Ok(()) => Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(error),
                };
                removed.and_then(|()| std::os::unix::fs::symlink(target, &item.temp))
            }
        };
        if let Err(error) = result {
            for done in &writes[..staged] {
                let _ = fs::remove_file(&done.temp);
            }
            return Err(error);
        }
    }
    let drop_temps = || {
        for item in writes {
            let _ = fs::remove_file(&item.temp);
        }
    };
    let mut old = Vec::with_capacity(writes.len());
    for item in writes {
        match snapshot_old(&item.path) {
            Ok(previous) => old.push(previous),
            Err(error) => {
                drop_temps();
                return Err(error);
            }
        }
    }
    let mut moved: Vec<Aside> = Vec::new();
    for path in aside {
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                put_back(&moved);
                drop_temps();
                return Err(error);
            }
            Ok(_) => {}
        }
        let to = aside_path(path);
        remove_path(&to);
        if let Err(error) = fs::rename(path, &to) {
            put_back(&moved);
            drop_temps();
            return Err(error);
        }
        moved.push(Aside {
            from: path.clone(),
            to,
        });
    }
    for index in 0..writes.len() {
        if let Err(error) = fs::rename(&writes[index].temp, &writes[index].path) {
            for back in (0..index).rev() {
                restore_old(&writes[back].path, &old[back]);
            }
            put_back(&moved);
            for rest in &writes[index..] {
                let _ = fs::remove_file(&rest.temp);
            }
            return Err(error);
        }
    }
    Ok(moved)
}

fn loop_tmp(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".loop-tmp");
    PathBuf::from(value)
}

pub(crate) fn state_write_plan(state: &SessionState, bytes: &[u8]) -> Vec<PendingWrite> {
    let mut out = vec![PendingWrite {
        path: state.run_file.clone(),
        temp: loop_tmp(&state.run_file),
        content: WriteContent::Bytes(bytes.to_vec()),
    }];
    #[cfg(unix)]
    {
        let name = state
            .run_file
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_default();
        let already = fs::symlink_metadata(&state.roles_file)
            .ok()
            .filter(|meta| meta.file_type().is_symlink())
            .and_then(|_| fs::read_link(&state.roles_file).ok())
            .is_some_and(|target| target == name);
        if !already {
            let mut temp = state.roles_file.as_os_str().to_os_string();
            temp.push(".loop-link");
            out.push(PendingWrite {
                path: state.roles_file.clone(),
                temp: PathBuf::from(temp),
                content: WriteContent::Symlink(name),
            });
        }
    }
    #[cfg(not(unix))]
    {
        let mut temp = state.roles_file.as_os_str().to_os_string();
        temp.push(".loop-mirror");
        out.push(PendingWrite {
            path: state.roles_file.clone(),
            temp: PathBuf::from(temp),
            content: WriteContent::Bytes(bytes.to_vec()),
        });
    }
    out
}

pub struct SessionState {
    pub dir: PathBuf,
    pub run_file: PathBuf,
    pub roles_file: PathBuf,
}

impl SessionState {
    pub fn new(issue: &Issue) -> SessionState {
        let dir = state_root()
            .join("blt-loop")
            .join(root_hash(&issue.root).unwrap_or_default())
            .join(&issue.key);
        SessionState {
            run_file: dir.join("run"),
            roles_file: dir.join("roles"),
            dir,
        }
    }

    pub fn session_dirs(&self) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = fs::read_dir(self.dir.join("sessions"))
            .map(|list| {
                list.filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| path.join("info").is_file())
                    .collect()
            })
            .unwrap_or_default();
        dirs.sort_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
        dirs
    }

    pub fn session_running(&self, dir: &Path) -> bool {
        session_running(dir)
    }

    pub fn session_name(&self, dir: &Path) -> String {
        format!(
            "{}-{}",
            value(&dir.join("info"), "round").unwrap_or_default(),
            value(&dir.join("info"), "role").unwrap_or_default()
        )
    }

    pub fn session_failed(&self, dir: &Path) -> bool {
        if self.session_running(dir) {
            return false;
        }
        if session_failed_start(dir) {
            return true;
        }
        let Ok(exit) = fs::read(dir.join("exit")) else {
            return false;
        };
        let end = exit.iter().rposition(|&b| b != b'\n').map_or(0, |i| i + 1);
        let exit = &exit[..end];
        !exit.is_empty() && exit != b"0" && exit.iter().all(u8::is_ascii_digit)
    }

    pub fn last_session(&self, name: &str) -> Option<PathBuf> {
        self.session_dirs()
            .into_iter()
            .filter(|dir| self.session_name(dir) == name)
            .max_by_key(|dir| {
                dir.file_name()
                    .map(|name| {
                        let name = name.as_encoded_bytes();
                        let name = &name[name.iter().take_while(|b| **b == b'0').count()..];
                        let digits = name.iter().take_while(|b| b.is_ascii_digit()).count();
                        std::str::from_utf8(&name[..digits])
                            .ok()
                            .and_then(|n| n.parse::<i64>().ok())
                            .unwrap_or(0)
                    })
                    .unwrap_or(0)
            })
    }

    pub fn report_key(&self, dir: &Path) -> String {
        let info = dir.join("info");
        format!(
            "{}|{}|{}",
            value(&info, "role").unwrap_or_default(),
            value(&info, "round").unwrap_or_default(),
            value(&info, "started").unwrap_or_default()
        )
    }

    pub fn combined_bytes(&self) -> Option<Vec<u8>> {
        let bytes = fs::read(&self.run_file).ok()?;
        has_combined(&bytes).then_some(bytes)
    }

    pub fn roles_bytes(&self) -> io::Result<Vec<u8>> {
        match self.combined_bytes() {
            Some(bytes) => Ok(bytes),
            None => fs::read(&self.roles_file),
        }
    }

    pub fn table_bytes(&self) -> Vec<u8> {
        let bytes = self.roles_bytes().unwrap_or_default();
        role_table_part(&bytes).to_vec()
    }

    pub fn settings(&self) -> Vec<(String, String)> {
        if let Some(bytes) = self.combined_bytes() {
            return combined_settings(&bytes);
        }
        let bytes = fs::read(&self.run_file).unwrap_or_default();
        let mut out = Vec::new();
        for line in crate::text::lines(&bytes) {
            if let Some(pos) = line.iter().position(|byte| *byte == b'=') {
                out.push((
                    String::from_utf8_lossy(&line[..pos]).into_owned(),
                    String::from_utf8_lossy(&line[pos + 1..]).into_owned(),
                ));
            }
        }
        out
    }

    pub fn run_value(&self, key: &str) -> Option<String> {
        if let Some(bytes) = self.combined_bytes() {
            let settings = combined_settings(&bytes);
            return setting_value_of(&settings, key);
        }
        value(&self.run_file, key)
    }

    pub fn set_run_value(&self, key: &str, value_str: &str) -> io::Result<()> {
        let _lock = lock_write_dir(&self.dir)?;
        if let Some(bytes) = self.combined_bytes() {
            let table = role_table_part(&bytes);
            let mut settings = combined_settings(&bytes);
            put_setting(&mut settings, key, value_str);
            let combined = build_combined(table, &settings);
            return self.write_state_bytes_locked(&combined);
        }
        set_value_locked(&self.run_file, key, value_str)
    }

    fn write_state_bytes_locked(&self, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let writes = state_write_plan(self, bytes);
        publish_writes_locked(&writes, &[]).map(|_| ())
    }

    pub fn run_state(&self) -> String {
        self.run_value("state").unwrap_or_default()
    }

    pub fn run_kind(&self) -> String {
        self.run_value("kind")
            .filter(|kind| !kind.is_empty())
            .unwrap_or_else(|| "work".to_string())
    }

    pub fn session_limits(&self) -> SessionLimits {
        let text = self.run_value("sessions").unwrap_or_default();
        SessionLimits::parse(&text)
    }

    pub fn run_limit(&self) -> i64 {
        let mut limit = self.run_value("audits").unwrap_or_default();
        if limit.is_empty() && self.run_kind() != "one" {
            limit = self.run_value("limit").unwrap_or_default();
        }
        if limit.is_empty() {
            3
        } else {
            limit.parse().unwrap_or(3)
        }
    }

    pub fn active_supervisor_run(&self) -> bool {
        self.run_state() == "running" && self.run_kind() != "one"
    }

    fn contract_verdict(&self, issue: &Issue) -> String {
        let file = issue.path("contract-audit.md");
        if file.is_file() {
            verdict(&file)
        } else {
            "none".to_string()
        }
    }

    pub fn contract_audit_decision(&self, issue: &Issue) -> String {
        let mut decision = "";
        for line in issue.notes.split_terminator('\n') {
            if let Some((_, who, text)) = note_fields(line) {
                match who {
                    "contract-auditor" if text.starts_with("contract audit: ") => decision = "",
                    "supervisor" | "navigator" if text.starts_with("contract audit: ") => {
                        let rest = &text["contract audit: ".len()..];
                        for (name, tag) in [
                            ("one more audit", "one more audit"),
                            ("go to dev", "go to dev"),
                        ] {
                            if let Some(after) = rest.strip_prefix(name)
                                && after.chars().next().is_none_or(|c| c == ':' || c == ' ')
                            {
                                decision = tag;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        decision.to_string()
    }

    pub fn contract_audit_count(&self, issue: &Issue) -> i64 {
        let notes_n = issue
            .notes
            .split_terminator('\n')
            .filter(|line| {
                note_fields(line).is_some_and(|(_, who, text)| {
                    who == "contract-auditor" && text.starts_with("contract audit: ")
                })
            })
            .count() as i64;
        let mut seen: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let Ok(bytes) = fs::read(issue.path("sessions.jsonl")) else {
            return notes_n;
        };
        for (index, line) in crate::text::lines(&bytes).enumerate() {
            let text = String::from_utf8_lossy(line);
            let Ok(row) =
                serde_json::from_str::<std::collections::BTreeMap<String, &RawValue>>(&text)
            else {
                continue;
            };
            let role = row
                .get("role")
                .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
            if role.as_deref() != Some("contract-audit") {
                continue;
            }
            let get = |key: &str| crate::jq_text::or_empty(row.get(key));
            let (session, started, question) = (get("session"), get("started"), get("question"));
            let format = |v: Option<&RawValue>| v.map(crate::jq_text::tostring).unwrap_or_default();
            let key = if session.is_none() && started.is_none() && question.is_none() {
                format!("line:{index}")
            } else {
                format!(
                    "{}\t{}\t{}",
                    format(session),
                    format(started),
                    format(question)
                )
            };
            seen.insert(key, format(get("exit")));
        }
        let sessions_n = seen.values().filter(|exit| *exit == "0").count() as i64;
        notes_n.max(sessions_n)
    }

    pub fn contract_audit_limit(&self, issue: &Issue) -> i64 {
        let extra = issue
            .notes
            .split_terminator('\n')
            .filter(|line| {
                note_fields(line).is_some_and(|(_, who, text)| {
                    matches!(who, "supervisor" | "navigator")
                        && text
                            .strip_prefix("contract audit: one more audit")
                            .is_some_and(|after| {
                                after.chars().next().is_none_or(|c| c == ':' || c == ' ')
                            })
                })
            })
            .count() as i64;
        self.run_limit() + extra
    }

    pub fn repeat_allowed(&self, issue: &Issue, round: &str, role: &str) -> bool {
        let mut since = false;
        for dir in self.session_dirs() {
            let info = dir.join("info");
            if value(&info, "round").as_deref() != Some(round) {
                continue;
            }
            let seen = value(&info, "role").unwrap_or_default();
            if seen == role {
                since = false;
            } else if !self.session_running(&dir) {
                match (role, seen.as_str()) {
                    ("contract-audit", "designer")
                    | ("contract-audit", "architect")
                    | ("designer", "contract-audit")
                    | ("architect", "contract-audit") => since = true,
                    _ => {}
                }
            }
        }
        match role {
            "contract-audit" => {
                since
                    || (issue.status == "open" && self.contract_verdict(issue) == "changes needed")
            }
            "designer" | "architect" => since && self.contract_verdict(issue) == "changes needed",
            _ => false,
        }
    }

    pub fn start_block(
        &self,
        issue: &Issue,
        round: &str,
        role: &str,
        extra_report: Option<&Path>,
    ) -> Option<StartBlock> {
        let name = format!("{round}-{role}");
        for dir in self.session_dirs() {
            if self.session_name(&dir) == name && self.session_running(&dir) {
                return Some(StartBlock::Running);
            }
        }
        let last = self.last_session(&name);
        let failed = last.as_ref().is_some_and(|dir| self.session_failed(dir));
        if extra_report.is_some_and(Path::exists) && !failed {
            return Some(StartBlock::ReportExists);
        }
        if last.is_some() && !failed && !self.repeat_allowed(issue, round, role) {
            return Some(StartBlock::AlreadyRan);
        }
        if role == "contract-audit" {
            let count = self.contract_audit_count(issue);
            if count >= self.contract_audit_limit(issue)
                || (count >= self.run_limit() && self.contract_audit_decision(issue) == "go to dev")
            {
                return Some(StartBlock::AuditLimit);
            }
        }
        None
    }

    pub fn no_extra_auditor_roles(&self) -> bool {
        let present = self.combined_bytes().is_some() || self.roles_file.is_file();
        present && !crate::text::lines(&self.table_bytes()).any(|line| line.starts_with(b"audit-"))
    }

    pub fn session_open_role_allowed(&self, issue: &Issue, role: &str) -> bool {
        let round = format!("{:02}", issue.rounds);
        let key = if role == "audit" {
            "contract-audit"
        } else {
            role
        };
        self.start_block(issue, &round, key, None).is_none()
    }

    pub(crate) fn question_pending(&self, root: &Path, dir: &Path) -> bool {
        question_pending(root, dir)
    }

    pub(crate) fn run_rounds(&self, issue: &Issue) -> Option<i64> {
        let base = self.run_value("base").filter(|base| !base.is_empty())?;
        Some(issue.rounds - base.parse::<i64>().unwrap_or_default())
    }

    pub(crate) fn closer_session_running_except(&self, own: Option<&Path>) -> bool {
        let own = own
            .map(PathBuf::from)
            .or_else(|| env::var_os("OWN_SESSION").map(PathBuf::from));
        for dir in self.session_dirs() {
            if Some(dir.as_path()) == own.as_deref() {
                continue;
            }
            if value(&dir.join("info"), "role").as_deref() != Some("closer") {
                continue;
            }
            if self.session_running(&dir) {
                return true;
            }
        }
        false
    }

    pub fn closer_session_running(&self) -> bool {
        self.closer_session_running_except(None)
    }
}

pub(crate) fn question_pending(root: &Path, dir: &Path) -> bool {
    let info = dir.join("info");
    let Some(question) = value(&info, "question") else {
        return false;
    };
    let path = root.join(&question);
    let Ok(data) = fs::read(&path) else {
        return false;
    };
    let answered = fs::read(dir.join("answered")).unwrap_or_default();
    let mut end = answered.len();
    while end > 0 && answered[end - 1] == b'\n' {
        end -= 1;
    }
    cksum(&data).as_bytes() != &answered[..end]
}

pub(crate) struct Waiting {
    pub(crate) id: String,
    pub(crate) question: String,
}

fn id_order(id: &str) -> (String, u64) {
    let digits = id.bytes().rev().take_while(u8::is_ascii_digit).count();
    let split = id.len() - digits;
    let number = id[split..].parse::<u64>().unwrap_or(u64::MAX);
    (id[..split].to_string(), number)
}

pub(crate) fn waiting_questions(root: &Path) -> Vec<Waiting> {
    let mut waiting = Vec::new();
    let hash = root_hash(root).unwrap_or_default();
    let base = state_root().join("blt-loop");
    let base = if hash.is_empty() {
        base
    } else {
        base.join(hash)
    };
    let Ok(keys) = fs::read_dir(&base) else {
        return waiting;
    };
    for key in keys.flatten() {
        let Ok(sessions) = fs::read_dir(key.path().join("sessions")) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = sessions
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|dir| dir.join("info").is_file())
            .collect();
        dirs.sort();
        for dir in dirs {
            if session_running(&dir) || !question_pending(root, &dir) {
                continue;
            }
            let info = dir.join("info");
            let Some(id) = value(&info, "id").filter(|id| !id.is_empty()) else {
                continue;
            };
            let Some(question) = value(&info, "question").filter(|question| !question.is_empty())
            else {
                continue;
            };
            waiting.push(Waiting { id, question });
        }
    }
    waiting.sort_by(|a, b| {
        id_order(&a.id)
            .cmp(&id_order(&b.id))
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.question.cmp(&b.question))
    });
    waiting.dedup_by(|a, b| a.id == b.id && a.question == b.question);
    waiting
}

#[cfg(test)]
mod tests {
    use super::{
        AgentSessions, Issue, SessionLimits, SessionState, StartBlock, active_agent_sessions,
        agent_has_room, agent_sessions, pid_running, root_hash, session_failed_start,
    };
    use crate::issue::TestDir;
    use std::fs;
    use std::io::Write;
    use std::path::Path;
    use std::process::Stdio;

    #[test]
    fn pid_running_sees_this_process_and_rejects_bad_input() {
        assert!(pid_running(std::process::id().to_string().as_bytes()));
        assert!(!pid_running(b""));
        assert!(!pid_running(b"not a pid"));
        assert!(!pid_running(b"12x"));
    }

    fn fixture(sand: &TestDir) -> (Issue, SessionState) {
        let issue = Issue {
            id: "B1".to_string(),
            key: "k".to_string(),
            status: "review".to_string(),
            title: String::new(),
            assignee: String::new(),
            deferred: String::new(),
            docs: "docs".to_string(),
            notes: String::new(),
            depends_on: Vec::new(),
            blockers: Vec::new(),
            history: String::new(),
            rounds: 1,
            reopen_rounds: 0,
            created_at: None,
            root: sand.0.clone(),
            blt_dir: None,
        };
        let dir = sand.0.join("state");
        let state = SessionState {
            run_file: dir.join("run"),
            roles_file: dir.join("roles"),
            dir,
        };
        (issue, state)
    }

    fn navigator_state(sand: &TestDir) -> (SessionState, std::path::PathBuf) {
        let project = sand.0.join("state");
        let state = SessionState {
            run_file: project.join("012345678a/run"),
            roles_file: project.join("012345678a/roles"),
            dir: project.join("012345678a"),
        };
        let navigator = project.join("navigator");
        fs::create_dir_all(&navigator).unwrap();
        fs::write(navigator.join("sessions"), "claude:nav\t/tmp/nav\n").unwrap();
        (state, project)
    }

    #[test]
    fn session_limit_ignores_the_navigator_sessions_file() {
        let sand = TestDir::new("navigator-sessions-free");
        let (state, _) = navigator_state(&sand);
        let limits = SessionLimits::parse(r#"{"claude": 1}"#);
        assert_eq!(active_agent_sessions(&state, "claude"), Some(0));
        assert!(agent_has_room(&state, &limits, "claude"));
    }

    #[test]
    fn session_limit_counts_running_issue_sessions_with_a_navigator_sessions_file() {
        let sand = TestDir::new("navigator-sessions-count");
        let (state, project) = navigator_state(&sand);
        let session = project.join("012345678b/sessions/01");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("info"), "agent=claude\n").unwrap();
        fs::write(session.join("pid"), std::process::id().to_string()).unwrap();
        let one = SessionLimits::parse(r#"{"claude": 1}"#);
        let two = SessionLimits::parse(r#"{"claude": 2}"#);
        assert_eq!(active_agent_sessions(&state, "claude"), Some(1));
        assert!(!agent_has_room(&state, &one, "claude"));
        assert!(agent_has_room(&state, &two, "claude"));
        assert!(matches!(
            agent_sessions(&state, "claude"),
            AgentSessions::Running
        ));
    }

    #[test]
    fn session_limit_gives_no_room_for_an_issue_with_a_sessions_file() {
        let sand = TestDir::new("navigator-sessions-file");
        let (state, project) = navigator_state(&sand);
        let issue = project.join("012345678b");
        fs::create_dir_all(&issue).unwrap();
        fs::write(issue.join("sessions"), "not a directory\n").unwrap();
        let limits = SessionLimits::parse(r#"{"claude": 1}"#);
        assert_eq!(active_agent_sessions(&state, "claude"), None);
        assert!(!agent_has_room(&state, &limits, "claude"));
        assert!(matches!(
            agent_sessions(&state, "claude"),
            AgentSessions::Uncountable
        ));
    }

    #[test]
    fn agent_sessions_distinguishes_running_other_and_none() {
        let sand = TestDir::new("agent-sessions-state");
        let (state, project) = navigator_state(&sand);
        assert!(matches!(
            agent_sessions(&state, "claude"),
            AgentSessions::NoRunning
        ));
        let session = project.join("012345678b/sessions/01");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("info"), "agent=codex\n").unwrap();
        fs::write(session.join("pid"), std::process::id().to_string()).unwrap();
        assert!(matches!(
            agent_sessions(&state, "claude"),
            AgentSessions::NoRunning
        ));
        assert!(matches!(
            agent_sessions(&state, "codex"),
            AgentSessions::Running
        ));
    }

    #[test]
    fn agent_sessions_marks_unknown_agent_sessions_uncountable() {
        let sand = TestDir::new("agent-sessions-unknown");
        let (state, project) = navigator_state(&sand);
        let session = project.join("012345678b/sessions/01");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("info"), "role=dev\n").unwrap();
        fs::write(session.join("pid"), std::process::id().to_string()).unwrap();
        assert!(matches!(
            agent_sessions(&state, "claude"),
            AgentSessions::Uncountable
        ));
    }

    #[cfg(unix)]
    #[test]
    fn session_limit_gives_no_room_for_an_issue_with_an_unreadable_sessions_dir() {
        use std::os::unix::fs::PermissionsExt;
        let sand = TestDir::new("navigator-sessions-dir");
        let (state, project) = navigator_state(&sand);
        let sessions = project.join("012345678b/sessions");
        let session = sessions.join("01");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("info"), "agent=claude\n").unwrap();
        fs::write(session.join("pid"), std::process::id().to_string()).unwrap();
        fs::set_permissions(&sessions, fs::Permissions::from_mode(0o000)).unwrap();
        let limits = SessionLimits::parse(r#"{"claude": 1}"#);
        assert_eq!(active_agent_sessions(&state, "claude"), None);
        assert!(!agent_has_room(&state, &limits, "claude"));
        fs::set_permissions(&sessions, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn failed_link_stage_removes_the_earlier_temp_file() {
        use super::{PendingWrite, WriteContent, publish_writes};

        let sand = TestDir::new("link-stage-cleanup");
        let run = sand.0.join("run");
        fs::write(&run, b"old run\n").unwrap();
        let first_temp = sand.0.join("run.loop-tmp");
        let link_temp = sand.0.join("roles.loop-link");
        fs::create_dir(&link_temp).unwrap();
        let writes = vec![
            PendingWrite {
                path: run.clone(),
                temp: first_temp.clone(),
                content: WriteContent::Bytes(
                    b"run
"
                    .to_vec(),
                ),
            },
            PendingWrite {
                path: sand.0.join("roles"),
                temp: link_temp,
                content: WriteContent::Symlink("run".into()),
            },
        ];
        assert!(publish_writes(&writes, &[]).is_err());
        assert!(!first_temp.exists());
        assert_eq!(fs::read(&run).unwrap(), b"old run\n");
    }

    #[test]
    fn start_block_ignores_an_extra_report_when_the_last_session_failed() {
        let sand = TestDir::new("start-block");
        let (issue, state) = fixture(&sand);
        let session = state.dir.join("sessions/003");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("info"), "round=01\nrole=lead\n").unwrap();
        fs::write(session.join("exit"), "1\n").unwrap();
        let report = sand.0.join("docs/review/round-01/audit-extra.md");
        fs::create_dir_all(report.parent().unwrap()).unwrap();
        fs::write(&report, "x").unwrap();
        assert!(
            state
                .start_block(&issue, "01", "lead", Some(&report))
                .is_none(),
            "a failed last session leaves the role open for retry"
        );
        fs::write(session.join("exit"), "0\n").unwrap();
        assert!(matches!(
            state.start_block(&issue, "01", "lead", Some(&report)),
            Some(StartBlock::ReportExists)
        ));
    }

    fn uncached_root_hash(root: &Path) -> String {
        let mut child = crate::issue::command("git", root)
            .unwrap()
            .args(["hash-object", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&crate::path_bytes(root))
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()[..16].to_string()
    }

    #[test]
    fn root_hash_matches_the_uncached_value_for_each_root() {
        let first = TestDir::new("root-hash-first");
        let second = TestDir::new("root-hash-second");
        let first_root = crate::paths::canonical(&first.0).unwrap();
        let second_root = crate::paths::canonical(&second.0).unwrap();
        let first_hash = root_hash(&first_root).unwrap();
        assert_eq!(first_hash, uncached_root_hash(&first_root));
        assert_eq!(root_hash(&first_root).unwrap(), first_hash);
        let second_hash = root_hash(&second_root).unwrap();
        assert_eq!(second_hash, uncached_root_hash(&second_root));
        assert_ne!(first_hash, second_hash);
        assert_eq!(root_hash(&first_root).unwrap(), first_hash);
    }

    #[test]
    fn no_extra_auditor_roles_needs_a_roles_file_without_audit_lines() {
        let sand = TestDir::new("roles-file");
        let (_, state) = fixture(&sand);
        assert!(!state.no_extra_auditor_roles());
        fs::create_dir_all(&state.dir).unwrap();
        fs::write(&state.roles_file, "lead\n").unwrap();
        assert!(state.no_extra_auditor_roles());
        fs::write(&state.roles_file, "lead\naudit-bug\n").unwrap();
        assert!(!state.no_extra_auditor_roles());
    }

    #[test]
    fn session_failed_start_rejects_bad_exit_text_and_keeps_valid_exits() {
        let sand = TestDir::new("failed-start-exit");
        let dir = sand.0.join("session");
        fs::create_dir_all(&dir).unwrap();
        assert!(session_failed_start(&dir));
        for bad in ["", "\n", "1", "1\n", "1\n\n", "incomplete\n", " \n", "-1\n"] {
            fs::write(dir.join("exit"), bad).unwrap();
            assert!(
                session_failed_start(&dir),
                "expected failed start for {bad:?}"
            );
        }
        for valid in ["0", "0\n", "2\n", "127\n", "stopped\n", "gone\n"] {
            fs::write(dir.join("exit"), valid).unwrap();
            assert!(
                !session_failed_start(&dir),
                "expected valid exit for {valid:?}"
            );
        }
        fs::write(dir.join("exit"), "incomplete\n").unwrap();
        fs::write(dir.join("log"), "").unwrap();
        assert!(!session_failed_start(&dir));
        fs::remove_file(dir.join("log")).unwrap();
        fs::write(dir.join("pid"), "123\n").unwrap();
        assert!(!session_failed_start(&dir));
    }
}

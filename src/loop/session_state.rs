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

fn active_agent_sessions(state: &SessionState, agent: &str) -> Option<usize> {
    let project = state.dir.parent()?;
    let issues = match fs::read_dir(project) {
        Ok(issues) => issues,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(0),
        Err(_) => return None,
    };
    let mut count = 0;
    for issue in issues {
        let Ok(issue) = issue else {
            return None;
        };
        match issue.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(_) => return None,
        }
        let sessions = match fs::read_dir(issue.path().join("sessions")) {
            Ok(sessions) => sessions,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        for session in sessions {
            let Ok(session) = session else {
                return None;
            };
            match session.file_type() {
                Ok(kind) if kind.is_dir() => {}
                Ok(_) => continue,
                Err(_) => return None,
            }
            let dir = session.path();
            if !session_active(&dir) {
                continue;
            }
            match session_agent(&dir) {
                Some(Some(found)) => {
                    if found == agent {
                        count += 1;
                    }
                }
                Some(None) => count += 1,
                None if dir.join("pid").exists() || dir_has_files(&dir) => count += 1,
                None => {}
            }
        }
    }
    Some(count)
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

struct RootHashEntry {
    store: Vec<u8>,
    hash: String,
}

pub(crate) fn root_hash(root: &Path) -> Option<String> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, RootHashEntry>>> = OnceLock::new();
    let root = crate::paths::canonical(root).ok()?;
    let store = git_store(&root);
    if let Some(store) = &store {
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let cached = cache
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .get(&root)
            .filter(|entry| entry.store == *store)
            .map(|entry| entry.hash.clone());
        if let Some(hash) = cached {
            return Some(hash);
        }
    }
    let hash = root_hash_uncached(&root)?;
    if let Some(store) = store {
        CACHE
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(
                root,
                RootHashEntry {
                    store,
                    hash: hash.clone(),
                },
            );
    }
    Some(hash)
}

enum GitPath {
    Missing,
    Known(PathBuf),
    Unknown,
}

fn git_store(root: &Path) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for name in [
        "GIT_DIR",
        "GIT_COMMON_DIR",
        "GIT_WORK_TREE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_DEFAULT_HASH",
        "GIT_CONFIG",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_NOSYSTEM",
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CEILING_DIRECTORIES",
        "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    ] {
        out.extend_from_slice(name.as_bytes());
        out.push(b'=');
        if let Some(value) = env::var_os(name) {
            out.extend_from_slice(value.as_os_str().as_encoded_bytes());
        }
        out.push(0);
    }
    if let Some(count) = env::var_os("GIT_CONFIG_COUNT")
        .and_then(|value| value.into_string().ok())
        .and_then(|value| value.parse::<usize>().ok())
    {
        for index in 0..count {
            for prefix in ["GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"] {
                let name = format!("{prefix}{index}");
                out.extend_from_slice(name.as_bytes());
                out.push(b'=');
                if let Some(value) = env::var_os(&name) {
                    out.extend_from_slice(value.as_os_str().as_encoded_bytes());
                }
                out.push(0);
            }
        }
    }
    if !append_git_config(&mut out, root) {
        return None;
    }
    match git_dir(root) {
        GitPath::Known(dir) => {
            if !append_store(&mut out, &dir) {
                return None;
            }
            match env_dir(root, "GIT_COMMON_DIR") {
                Some(common) => {
                    if !append_store(&mut out, &common) {
                        return None;
                    }
                }
                None => match common_dir(&dir) {
                    GitPath::Known(common) => {
                        if !append_store(&mut out, &common) {
                            return None;
                        }
                    }
                    GitPath::Missing => {}
                    GitPath::Unknown => return None,
                },
            }
        }
        GitPath::Missing => {
            out.extend_from_slice(b"no-store\0");
            if let Some(common) = env_dir(root, "GIT_COMMON_DIR")
                && !append_store(&mut out, &common)
            {
                return None;
            }
        }
        GitPath::Unknown => return None,
    }
    Some(out)
}

fn append_git_config(out: &mut Vec<u8>, root: &Path) -> bool {
    let path_from_env = |name: &str| {
        env::var_os(name).map(|value| {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        })
    };
    let mut ok = true;
    if let Some(global) = path_from_env("GIT_CONFIG_GLOBAL") {
        ok &= append_config_file(out, &global, &mut Vec::new(), 0);
    } else {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from));
        let xdg = env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|home| home.join(".config")));
        if let Some(xdg) = xdg {
            ok &= append_config_file(out, &xdg.join("git").join("config"), &mut Vec::new(), 0);
        }
        if let Some(home) = home {
            ok &= append_config_file(out, &home.join(".gitconfig"), &mut Vec::new(), 0);
        }
    }
    if let Some(system) = path_from_env("GIT_CONFIG_SYSTEM") {
        ok &= append_config_file(out, &system, &mut Vec::new(), 0);
    } else {
        for path in default_system_config() {
            ok &= append_config_file(out, &path, &mut Vec::new(), 0);
        }
    }
    if let Some(config) = path_from_env("GIT_CONFIG") {
        ok &= append_config_file(out, &config, &mut Vec::new(), 0);
    }
    ok
}

fn default_system_config() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let mut paths = Vec::new();
        for name in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = env::var_os(name) {
                let git = PathBuf::from(base).join("Git");
                paths.push(git.join("etc").join("gitconfig"));
                paths.push(git.join("mingw64").join("etc").join("gitconfig"));
            }
        }
        if let Some(base) = env::var_os("ProgramData") {
            paths.push(PathBuf::from(base).join("Git").join("config"));
        }
        paths
    }
    #[cfg(not(windows))]
    {
        vec![
            PathBuf::from("/etc/gitconfig"),
            PathBuf::from("/opt/homebrew/etc/gitconfig"),
            PathBuf::from("/usr/local/etc/gitconfig"),
            PathBuf::from("/opt/local/etc/gitconfig"),
        ]
    }
}

fn append_config_file(
    out: &mut Vec<u8>,
    path: &Path,
    active: &mut Vec<PathBuf>,
    depth: usize,
) -> bool {
    if depth > 10 || active.iter().any(|seen| seen == path) {
        return false;
    }
    out.extend_from_slice(b"config\0");
    out.extend_from_slice(&crate::path_bytes(path));
    out.push(0);
    let data = match fs::read(path) {
        Ok(data) => {
            out.push(b'f');
            out.extend_from_slice(&data.len().to_le_bytes());
            out.extend_from_slice(&data);
            data
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            out.push(b'm');
            return true;
        }
        Err(_) => return false,
    };
    let Some(includes) = config_include_paths(&data) else {
        return false;
    };
    active.push(path.to_path_buf());
    for raw in includes {
        let Some(include) = resolve_config_path(path, &raw) else {
            active.pop();
            return false;
        };
        if !append_config_file(out, &include, active, depth + 1) {
            active.pop();
            return false;
        }
    }
    active.pop();
    true
}

fn resolve_config_path(config: &Path, raw: &[u8]) -> Option<PathBuf> {
    if raw.windows(2).any(|bytes| bytes == b"%(") {
        return None;
    }
    if raw.starts_with(b"~/") {
        let home = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE"))?;
        return Some(PathBuf::from(home).join(path_from_bytes(&raw[2..])?));
    }
    if raw.first() == Some(&b'~') {
        if raw.len() == 1 {
            let home = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE"))?;
            return Some(PathBuf::from(home));
        }
        return None;
    }
    let path = path_from_bytes(raw)?;
    Some(if path.is_absolute() {
        path
    } else {
        config.parent()?.join(path)
    })
}

fn config_include_paths(data: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut paths = Vec::new();
    let mut section: Option<Vec<u8>> = None;
    let mut current = Vec::new();
    let mut index = 0;
    while index < data.len() {
        let end = data[index..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(data.len(), |offset| index + offset);
        let mut line = &data[index..end];
        if line.last() == Some(&b'\r') {
            line = &line[..line.len() - 1];
        }
        index = if end < data.len() {
            end + 1
        } else {
            data.len()
        };
        let trailing = line.iter().rev().take_while(|byte| **byte == b'\\').count();
        if trailing % 2 == 1 {
            current.extend_from_slice(&line[..line.len() - 1]);
            continue;
        }
        current.extend_from_slice(line);
        parse_config_line(&current, &mut section, &mut paths)?;
        current.clear();
    }
    if !current.is_empty() {
        parse_config_line(&current, &mut section, &mut paths)?;
    }
    Some(paths)
}

fn parse_config_line(
    line: &[u8],
    section: &mut Option<Vec<u8>>,
    paths: &mut Vec<Vec<u8>>,
) -> Option<()> {
    let mut pos = 0;
    while pos < line.len() && line[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if pos == line.len() || line[pos] == b'#' || line[pos] == b';' {
        return Some(());
    }
    if line[pos] == b'[' {
        let mut end = pos + 1;
        let mut quoted = false;
        let mut escaped = false;
        while end < line.len() {
            let byte = line[end];
            if escaped {
                escaped = false;
            } else if quoted && byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted = !quoted;
            } else if byte == b']' && !quoted {
                break;
            }
            end += 1;
        }
        if end >= line.len() {
            return Some(());
        }
        let mut name_end = pos + 1;
        while name_end < end && !line[name_end].is_ascii_whitespace() && line[name_end] != b'"' {
            name_end += 1;
        }
        *section = Some(
            line[pos + 1..name_end]
                .iter()
                .map(u8::to_ascii_lowercase)
                .collect(),
        );
        pos = end + 1;
        while pos < line.len() && line[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos == line.len() || line[pos] == b'#' || line[pos] == b';' {
            return Some(());
        }
    }
    let include = matches!(
        section.as_deref(),
        Some(name) if name == b"include" || name == b"includeif"
    );
    if !include {
        return Some(());
    }
    let key_start = pos;
    while pos < line.len() && (line[pos].is_ascii_alphanumeric() || line[pos] == b'-') {
        pos += 1;
    }
    if !line[key_start..pos].eq_ignore_ascii_case(b"path") {
        return Some(());
    }
    while pos < line.len() && line[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if pos >= line.len() || line[pos] != b'=' {
        return None;
    }
    pos += 1;
    while pos < line.len() && line[pos].is_ascii_whitespace() {
        pos += 1;
    }
    let value = parse_config_value(&line[pos..])?;
    if value.is_empty() {
        return None;
    }
    paths.push(value);
    Some(())
}

fn parse_config_value(bytes: &[u8]) -> Option<Vec<u8>> {
    let escape = |byte: u8| match byte {
        b'n' => Some(b'\n'),
        b't' => Some(b'\t'),
        b'b' => Some(0x08),
        b'r' => Some(b'\r'),
        b'\\' => Some(b'\\'),
        b'"' => Some(b'"'),
        other => Some(other),
    };
    let mut out = Vec::new();
    let mut pos = 0;
    if bytes.first() == Some(&b'"') {
        pos = 1;
        while pos < bytes.len() {
            let byte = bytes[pos];
            if byte == b'"' {
                pos += 1;
                while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                    pos += 1;
                }
                if pos < bytes.len() && bytes[pos] != b'#' && bytes[pos] != b';' {
                    return None;
                }
                return Some(out);
            }
            if byte == b'\\' {
                pos += 1;
                out.push(escape(*bytes.get(pos)?)?);
                pos += 1;
            } else {
                out.push(byte);
                pos += 1;
            }
        }
        return None;
    }
    while pos < bytes.len() {
        let byte = bytes[pos];
        if byte == b'#' || byte == b';' {
            break;
        }
        if byte == b'\\' {
            pos += 1;
            out.push(escape(*bytes.get(pos)?)?);
            pos += 1;
        } else {
            out.push(byte);
            pos += 1;
        }
    }
    while out.last().is_some_and(u8::is_ascii_whitespace) {
        out.pop();
    }
    Some(out)
}

fn env_dir(root: &Path, name: &str) -> Option<PathBuf> {
    let value = env::var_os(name).filter(|value| !value.is_empty())?;
    let path = PathBuf::from(value);
    Some(if path.is_absolute() {
        path
    } else {
        root.join(path)
    })
}

fn git_dir(root: &Path) -> GitPath {
    if let Some(dir) = env_dir(root, "GIT_DIR") {
        let dir = if fs::metadata(&dir).is_ok_and(|meta| meta.is_file()) {
            match git_link(&dir) {
                GitPath::Known(target) => target,
                _ => return GitPath::Unknown,
            }
        } else {
            dir
        };
        return if valid_git_dir(root, &dir) {
            GitPath::Known(dir)
        } else {
            GitPath::Unknown
        };
    }
    for dir in root.ancestors() {
        let dot = dir.join(".git");
        match fs::symlink_metadata(&dot) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if valid_git_dir(root, dir) {
                    return GitPath::Known(dir.to_path_buf());
                }
                continue;
            }
            Err(_) => return GitPath::Unknown,
            Ok(_) => {}
        }
        let meta = match fs::metadata(&dot) {
            Ok(meta) => meta,
            Err(_) => return GitPath::Unknown,
        };
        if meta.is_dir() {
            return if valid_git_dir(root, &dot) {
                GitPath::Known(dot)
            } else {
                GitPath::Unknown
            };
        }
        if meta.is_file() {
            return match git_link(&dot) {
                GitPath::Known(target) if valid_git_dir(root, &target) => GitPath::Known(target),
                _ => GitPath::Unknown,
            };
        }
        return GitPath::Unknown;
    }
    GitPath::Missing
}

fn valid_head(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return fs::read_link(path)
            .is_ok_and(|target| crate::path_bytes(&target).starts_with(b"refs/"));
    }
    if !meta.is_file() {
        return false;
    }
    let Ok(data) = fs::read(path) else {
        return false;
    };
    if let Some(target) = data.strip_prefix(b"ref:") {
        return target
            .split(|byte| byte.is_ascii_whitespace())
            .find(|part| !part.is_empty())
            .is_some_and(|target| target.starts_with(b"refs/"));
    }
    data.split(|byte| byte.is_ascii_whitespace())
        .find(|part| !part.is_empty())
        .is_some_and(|token| {
            (token.len() == 40 || token.len() == 64) && token.iter().all(u8::is_ascii_hexdigit)
        })
}

fn valid_git_dir(root: &Path, dir: &Path) -> bool {
    if !valid_head(&dir.join("HEAD")) {
        return false;
    }
    let common = match env_dir(root, "GIT_COMMON_DIR") {
        Some(common) => common,
        None => match common_dir(dir) {
            GitPath::Missing => dir.to_path_buf(),
            GitPath::Known(common) => common,
            GitPath::Unknown => return false,
        },
    };
    let objects = match env_dir(root, "GIT_OBJECT_DIRECTORY") {
        Some(objects) => objects,
        None => common.join("objects"),
    };
    fs::metadata(&objects).is_ok_and(|meta| meta.is_dir())
        && fs::metadata(common.join("refs")).is_ok_and(|meta| meta.is_dir())
}

fn trim_line_end(mut bytes: &[u8]) -> &[u8] {
    while let Some((&last, rest)) = bytes.split_last() {
        if last == b'\r' || last == b'\n' {
            bytes = rest;
        } else {
            break;
        }
    }
    bytes
}

fn path_from_bytes(bytes: &[u8]) -> Option<PathBuf> {
    if bytes.is_empty() || bytes.contains(&0) {
        return None;
    }
    #[cfg(not(unix))]
    if std::str::from_utf8(bytes).is_err() {
        return None;
    }
    Some(PathBuf::from(crate::os_from_bytes(bytes)))
}

fn git_link(path: &Path) -> GitPath {
    let Ok(data) = fs::read(path) else {
        return GitPath::Unknown;
    };
    let Some(target) = data.strip_prefix(b"gitdir: ") else {
        return GitPath::Unknown;
    };
    let Some(target) = path_from_bytes(trim_line_end(target)) else {
        return GitPath::Unknown;
    };
    GitPath::Known(if target.is_absolute() {
        target
    } else {
        let Some(parent) = path.parent() else {
            return GitPath::Unknown;
        };
        parent.join(target)
    })
}

fn common_dir(git_dir: &Path) -> GitPath {
    let data = match fs::read(git_dir.join("commondir")) {
        Ok(data) => data,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return GitPath::Missing,
        Err(_) => return GitPath::Unknown,
    };
    let Some(target) = path_from_bytes(trim_line_end(&data)) else {
        return GitPath::Unknown;
    };
    GitPath::Known(if target.is_absolute() {
        target
    } else {
        git_dir.join(target)
    })
}

fn append_store(out: &mut Vec<u8>, dir: &Path) -> bool {
    out.extend_from_slice(b"store\0");
    out.extend_from_slice(&crate::path_bytes(dir));
    out.push(0);
    match fs::metadata(dir) {
        Ok(meta) => {
            out.push(if meta.is_dir() { b'd' } else { b'f' });
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                out.extend_from_slice(&meta.dev().to_le_bytes());
                out.extend_from_slice(&meta.ino().to_le_bytes());
            }
            #[cfg(not(unix))]
            if let Ok(created) = meta.created()
                && let Ok(time) = created.duration_since(std::time::UNIX_EPOCH)
            {
                out.extend_from_slice(&time.as_secs().to_le_bytes());
                out.extend_from_slice(&time.subsec_nanos().to_le_bytes());
            }
            out.push(0);
        }
        Err(_) => out.extend_from_slice(b"missing\0"),
    }
    for name in ["config", "config.worktree"] {
        out.push(b'c');
        if !append_config_file(out, &dir.join(name), &mut Vec::new(), 0) {
            return false;
        }
        out.push(0);
    }
    true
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
    if dir.join("exit").is_file() {
        return false;
    }
    let Ok(pid) = fs::read(dir.join("pid")) else {
        return true;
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

pub enum StartBlock {
    Running,
    ReportExists,
    AlreadyRan,
    AuditLimit,
}

pub(crate) fn set_value(path: &Path, key: &str, value_str: &str) -> io::Result<()> {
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

    pub fn run_state(&self) -> String {
        value(&self.run_file, "state").unwrap_or_default()
    }

    pub fn run_kind(&self) -> String {
        value(&self.run_file, "kind")
            .filter(|kind| !kind.is_empty())
            .unwrap_or_else(|| "work".to_string())
    }

    pub fn session_limits(&self) -> SessionLimits {
        let text = value(&self.run_file, "sessions").unwrap_or_default();
        SessionLimits::parse(&text)
    }

    pub fn run_limit(&self) -> i64 {
        let mut limit = value(&self.run_file, "audits").unwrap_or_default();
        if limit.is_empty() && self.run_kind() != "one" {
            limit = value(&self.run_file, "limit").unwrap_or_default();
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
        self.roles_file.is_file()
            && fs::read(&self.roles_file)
                .map(|text| !crate::text::lines(&text).any(|line| line.starts_with(b"audit-")))
                .unwrap_or(false)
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
        let base = value(&self.run_file, "base").filter(|base| !base.is_empty())?;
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
    use super::{Issue, SessionState, StartBlock, pid_running, root_hash};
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

    fn fresh_root_hash(root: &Path) -> String {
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
    fn root_hash_follows_a_replaced_git_store() {
        let sand = TestDir::new("root-hash-store");
        let old = TestDir::new("root-hash-old");
        let git = |args: &[&str]| {
            let out = crate::issue::command("git", &sand.0)
                .unwrap()
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q", "--object-format=sha1"]);
        let root = crate::paths::canonical(&sand.0).unwrap();
        let before = root_hash(&root).unwrap();
        assert_eq!(before, fresh_root_hash(&root));
        fs::rename(sand.0.join(".git"), old.0.join(".git")).unwrap();
        git(&["init", "-q", "--object-format=sha256"]);
        let after = root_hash(&root).unwrap();
        assert_eq!(after, fresh_root_hash(&root));
        assert_ne!(before, after);
    }

    #[test]
    fn root_hash_follows_a_parent_store_after_inner_head_removed() {
        let outer = TestDir::new("root-hash-parent-store");
        let inner = outer.0.join("inner");
        fs::create_dir(&inner).unwrap();
        let init = |dir: &Path, format: &str| {
            let out = crate::issue::command("git", dir)
                .unwrap()
                .args(["init", "-q", &format!("--object-format={format}")])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git init {format}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        init(&outer.0, "sha1");
        init(&inner, "sha256");
        let root = crate::paths::canonical(&inner).unwrap();
        let before = root_hash(&root).unwrap();
        assert_eq!(before, fresh_root_hash(&root));
        fs::rename(root.join(".git/HEAD"), root.join(".git/HEAD.saved")).unwrap();
        let after = root_hash(&root).unwrap();
        assert_eq!(after, fresh_root_hash(&root));
        assert_ne!(before, after);
    }

    #[test]
    fn root_hash_follows_a_bare_store_inside_a_worktree() {
        let outer = TestDir::new("root-hash-bare-worktree");
        let bare = outer.0.join("bare");
        fs::create_dir(&bare).unwrap();
        let init = |dir: &Path, args: &[&str]| {
            let out = crate::issue::command("git", dir)
                .unwrap()
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        init(&outer.0, &["init", "-q", "--object-format=sha1"]);
        init(&bare, &["init", "-q", "--bare", "--object-format=sha256"]);
        let root = crate::paths::canonical(&bare).unwrap();
        let before = root_hash(&root).unwrap();
        assert_eq!(before, fresh_root_hash(&root));
        fs::rename(bare.join("HEAD"), bare.join("HEAD.saved")).unwrap();
        let after = root_hash(&root).unwrap();
        assert_eq!(after, fresh_root_hash(&root));
        assert_ne!(before, after);
    }

    #[test]
    fn root_hash_follows_a_global_config_change() {
        if let Some(root) = std::env::var_os("BLT_TEST_GLOBAL_ROOT") {
            let root = std::path::PathBuf::from(root);
            let config =
                std::path::PathBuf::from(std::env::var_os("BLT_TEST_GLOBAL_CONFIG").unwrap());
            let before = root_hash(&root).unwrap();
            assert_eq!(before, fresh_root_hash(&root));
            fs::write(&config, "[safe]\n\tbareRepository = explicit\n").unwrap();
            let after = root_hash(&root).unwrap();
            assert_eq!(after, fresh_root_hash(&root));
            assert_ne!(before, after);
            return;
        }
        let sand = TestDir::new("root-hash-global-config");
        let bare = sand.0.join("bare");
        fs::create_dir(&bare).unwrap();
        let out = crate::issue::command("git", &bare)
            .unwrap()
            .args(["init", "-q", "--bare", "--object-format=sha256"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git init: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let config = sand.0.join("gitconfig");
        fs::write(&config, "[safe]\n\tbareRepository = all\n").unwrap();
        let root = crate::paths::canonical(&bare).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "session_state::tests::root_hash_follows_a_global_config_change",
            ])
            .env("BLT_TEST_GLOBAL_ROOT", &root)
            .env("BLT_TEST_GLOBAL_CONFIG", &config)
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_CONFIG")
            .env_remove("GIT_CONFIG_COUNT")
            .env_remove("GIT_CONFIG_PARAMETERS")
            .env_remove("GIT_CONFIG_SYSTEM")
            .env_remove("GIT_DIR")
            .env_remove("GIT_COMMON_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
            .env_remove("GIT_DEFAULT_HASH")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child test failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn root_hash_follows_an_in_place_config_change() {
        let sand = TestDir::new("root-hash-config");
        let out = crate::issue::command("git", &sand.0)
            .unwrap()
            .args(["init", "-q", "--object-format=sha1"])
            .output()
            .unwrap();
        assert!(out.status.success());
        let root = crate::paths::canonical(&sand.0).unwrap();
        let before = root_hash(&root).unwrap();
        assert_eq!(before, fresh_root_hash(&root));
        fs::write(
            root.join(".git/config"),
            "[core]\n\trepositoryformatversion = 1\n\tbare = false\n[extensions]\n\tobjectformat = sha256\n",
        )
        .unwrap();
        let after = root_hash(&root).unwrap();
        assert_eq!(after, fresh_root_hash(&root));
        assert_ne!(before, after);
    }

    #[test]
    fn root_hash_follows_a_common_dir_config_change() {
        if let Some(root) = std::env::var_os("BLT_TEST_COMMON_ROOT") {
            let root = std::path::PathBuf::from(root);
            let common = std::path::PathBuf::from(std::env::var_os("BLT_TEST_COMMON_DIR").unwrap());
            let before = root_hash(&root).unwrap();
            assert_eq!(before, fresh_root_hash(&root));
            fs::write(
                common.join("config"),
                "[core]\n\trepositoryformatversion = 1\n\tbare = false\n[extensions]\n\tobjectformat = sha256\n",
            )
            .unwrap();
            let after = root_hash(&root).unwrap();
            assert_eq!(after, fresh_root_hash(&root));
            assert_ne!(before, after);
            return;
        }
        let work = TestDir::new("root-hash-common-work");
        let store = TestDir::new("root-hash-common-store");
        for dir in [&work.0, &store.0] {
            let out = crate::issue::command("git", dir)
                .unwrap()
                .args(["init", "-q", "--object-format=sha1"])
                .output()
                .unwrap();
            assert!(out.status.success());
        }
        let root = crate::paths::canonical(&work.0).unwrap();
        let common = crate::paths::canonical(&store.0).unwrap().join(".git");
        fs::write(
            common.join("config"),
            "[core]\n\trepositoryformatversion = 0\n\tbare = false\n",
        )
        .unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "session_state::tests::root_hash_follows_a_common_dir_config_change",
            ])
            .env("BLT_TEST_COMMON_ROOT", &root)
            .env("BLT_TEST_COMMON_DIR", &common)
            .env("GIT_DIR", root.join(".git"))
            .env("GIT_COMMON_DIR", &common)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child test failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn root_hash_follows_a_git_file_in_git_dir() {
        if let Some(root) = std::env::var_os("BLT_TEST_GITFILE_ROOT") {
            let root = std::path::PathBuf::from(root);
            let file = std::path::PathBuf::from(std::env::var_os("BLT_TEST_GITFILE_PATH").unwrap());
            let sha256 =
                std::path::PathBuf::from(std::env::var_os("BLT_TEST_GITFILE_SHA256").unwrap());
            let before = root_hash(&root).unwrap();
            assert_eq!(before, fresh_root_hash(&root));
            fs::write(&file, format!("gitdir: {}\n", sha256.display())).unwrap();
            let after = root_hash(&root).unwrap();
            assert_eq!(after, fresh_root_hash(&root));
            assert_ne!(before, after);
            return;
        }
        let work = TestDir::new("root-hash-gitfile-work");
        let sha1 = TestDir::new("root-hash-gitfile-sha1");
        let sha256 = TestDir::new("root-hash-gitfile-sha256");
        for (dir, format) in [(&sha1.0, "sha1"), (&sha256.0, "sha256")] {
            let out = crate::issue::command("git", dir)
                .unwrap()
                .arg("init")
                .arg("-q")
                .arg(format!("--object-format={format}"))
                .output()
                .unwrap();
            assert!(out.status.success());
        }
        let root = crate::paths::canonical(&work.0).unwrap();
        let sha1 = crate::paths::canonical(&sha1.0).unwrap().join(".git");
        let sha256 = crate::paths::canonical(&sha256.0).unwrap().join(".git");
        let file = root.join("gitfile");
        fs::write(&file, format!("gitdir: {}\n", sha1.display())).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "session_state::tests::root_hash_follows_a_git_file_in_git_dir",
            ])
            .env("BLT_TEST_GITFILE_ROOT", &root)
            .env("BLT_TEST_GITFILE_PATH", &file)
            .env("BLT_TEST_GITFILE_SHA256", &sha256)
            .env("GIT_DIR", &file)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child test failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[cfg(not(windows))]
    fn write_gitfile(path: &Path, target: &Path) {
        let mut data = b"gitdir: ".to_vec();
        data.extend_from_slice(&crate::path_bytes(target));
        data.push(b'\n');
        fs::write(path, data).unwrap();
    }

    #[cfg(not(windows))]
    fn init_bare(dir: &Path, format: &str) {
        fs::create_dir_all(dir).unwrap();
        let object_format = format!("--object-format={format}");
        let out = crate::issue::command("git", dir)
            .unwrap()
            .args(["init", "-q", "--bare", &object_format])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git init {format}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    #[cfg(not(windows))]
    fn root_hash_follows_a_git_file_with_trailing_spaces() {
        if let Some(root) = std::env::var_os("BLT_TEST_GITFILE_SPACE_ROOT") {
            let root = std::path::PathBuf::from(root);
            let file =
                std::path::PathBuf::from(std::env::var_os("BLT_TEST_GITFILE_SPACE_FILE").unwrap());
            let sha256 = std::path::PathBuf::from(
                std::env::var_os("BLT_TEST_GITFILE_SPACE_SHA256").unwrap(),
            );
            let before = root_hash(&root).unwrap();
            assert_eq!(before, fresh_root_hash(&root));
            write_gitfile(&file, &sha256);
            let after = root_hash(&root).unwrap();
            assert_eq!(after, fresh_root_hash(&root));
            assert_ne!(before, after);
            return;
        }
        let sand = TestDir::new("root-hash-gitfile-space");
        let base = crate::paths::canonical(&sand.0).unwrap();
        let work = base.join("work");
        fs::create_dir(&work).unwrap();
        let sha1 = base.join("store ");
        let sha256 = base.join("store  ");
        init_bare(&sha1, "sha1");
        init_bare(&sha256, "sha256");
        let root = crate::paths::canonical(&work).unwrap();
        let file = root.join("gitfile");
        write_gitfile(&file, &sha1);
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "session_state::tests::root_hash_follows_a_git_file_with_trailing_spaces",
            ])
            .env("BLT_TEST_GITFILE_SPACE_ROOT", &root)
            .env("BLT_TEST_GITFILE_SPACE_FILE", &file)
            .env("BLT_TEST_GITFILE_SPACE_SHA256", &sha256)
            .env("GIT_DIR", &file)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child test failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    #[cfg(unix)]
    fn root_hash_follows_a_git_file_with_non_utf8_target() {
        if let Some(root) = std::env::var_os("BLT_TEST_GITFILE_BYTES_ROOT") {
            let root = std::path::PathBuf::from(root);
            let file =
                std::path::PathBuf::from(std::env::var_os("BLT_TEST_GITFILE_BYTES_FILE").unwrap());
            let sha256 = std::path::PathBuf::from(
                std::env::var_os("BLT_TEST_GITFILE_BYTES_SHA256").unwrap(),
            );
            let before = root_hash(&root).unwrap();
            assert_eq!(before, fresh_root_hash(&root));
            write_gitfile(&file, &sha256);
            let after = root_hash(&root).unwrap();
            assert_eq!(after, fresh_root_hash(&root));
            assert_ne!(before, after);
            return;
        }
        let sand = TestDir::new("root-hash-gitfile-bytes");
        let base = crate::paths::canonical(&sand.0).unwrap();
        let probe = base.join(std::path::PathBuf::from(crate::os_from_bytes(b"probe\xff")));
        if fs::create_dir(&probe).is_err() {
            return;
        }
        fs::remove_dir(&probe).unwrap();
        let work = base.join("work");
        fs::create_dir(&work).unwrap();
        let sha1 = base.join(std::path::PathBuf::from(crate::os_from_bytes(b"store\xff")));
        let sha256 = base.join(std::path::PathBuf::from(crate::os_from_bytes(b"store\xfe")));
        init_bare(&sha1, "sha1");
        init_bare(&sha256, "sha256");
        let root = crate::paths::canonical(&work).unwrap();
        let file = root.join("gitfile");
        write_gitfile(&file, &sha1);
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "session_state::tests::root_hash_follows_a_git_file_with_non_utf8_target",
            ])
            .env("BLT_TEST_GITFILE_BYTES_ROOT", &root)
            .env("BLT_TEST_GITFILE_BYTES_FILE", &file)
            .env("BLT_TEST_GITFILE_BYTES_SHA256", &sha256)
            .env("GIT_DIR", &file)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "child test failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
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
}

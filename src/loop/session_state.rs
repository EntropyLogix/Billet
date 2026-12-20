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
}

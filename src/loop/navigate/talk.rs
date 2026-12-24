use super::transcripts;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Session {
    pub(crate) agent: String,
    pub(crate) sid: String,
    pub(crate) path: PathBuf,
}

impl Session {
    pub(crate) fn key(&self) -> String {
        format!("{}:{}", self.agent, self.sid)
    }

    pub(crate) fn file_name(&self) -> String {
        format!("{}-{}", self.agent, safe_name(&self.sid))
    }

    fn file_end(&self) -> String {
        format!("-{}.md", self.file_name())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Written,
    NoReader,
    Missing,
    Unreadable(String),
}

pub(crate) struct Refresh {
    pub(crate) status: Vec<Status>,
    pub(crate) write_errors: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Person,
    Navigator(Option<&'static str>),
    Work,
    Note,
    Other,
}

struct Entry {
    epoch: Option<i64>,
    line: usize,
    part: usize,
    kind: Kind,
    text: String,
}

#[derive(Default)]
struct Reader {
    entries: Vec<Entry>,
    line: usize,
    part: usize,
    epoch: Option<i64>,
    turn: Option<&'static str>,
    running: bool,
    questions: HashMap<String, Vec<String>>,
}

const NOTE_LIMIT: usize = 2_000;
const IMAGE: &str = "[image]";

impl Reader {
    fn push(&mut self, kind: Kind, text: String) {
        self.part += 1;
        self.entries.push(Entry {
            epoch: self.epoch,
            line: self.line,
            part: self.part,
            kind,
            text,
        });
    }

    fn person(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }
        self.turn = None;
        self.running = true;
        self.push(Kind::Person, text);
    }

    fn navigator(&mut self, text: String) {
        if !text.trim().is_empty() {
            self.push(Kind::Navigator(self.turn), text);
        }
    }

    fn work(&mut self, text: String) {
        if !text.trim().is_empty() {
            self.push(Kind::Work, text);
        }
    }

    fn note(&mut self, text: &str) {
        if !text.trim().is_empty() && text.chars().count() <= NOTE_LIMIT {
            self.push(Kind::Note, text.to_string());
        }
    }

    fn start_turn(&mut self, kind: &'static str) {
        self.turn = Some(kind);
        self.running = true;
    }

    fn person_turn(&mut self) {
        self.turn = None;
        self.running = true;
    }

    fn queued_notice(&mut self, kind: &'static str) {
        if !self.running {
            self.start_turn(kind);
        }
    }

    fn end_turn(&mut self) {
        self.running = false;
    }
}

const CLAUDE_BLOCKS: &[&str] = &[
    "system-reminder",
    "task-notification",
    "local-command-stdout",
    "local-command-stderr",
    "local-command-caveat",
    "bash-stdout",
    "bash-stderr",
    "agent-message",
];

const CODEX_BLOCKS: &[&str] = &[
    "environment_context",
    "turn_aborted",
    "skill",
    "codex_internal_context",
    "user_instructions",
    "user_shell_command",
];

const CLAUDE_TEXTS: &[&str] = &[
    "[Request interrupted by user]",
    "[Request interrupted by user for tool use]",
];

const FILE_KEYS: &[&str] = &[
    "file_path",
    "notebook_path",
    "path",
    "AbsolutePath",
    "Path",
    "TargetFile",
];

fn safe_name(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

pub(crate) fn private_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(crate) fn write_private(path: &Path, text: &[u8]) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.tmp.{}", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let written = options.open(&tmp).and_then(|mut file| file.write_all(text));
    #[cfg(unix)]
    let written = written.and_then(|()| {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))
    });
    let done = written.and_then(|()| fs::rename(&tmp, path));
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

fn session_of(key: &[u8], path: &[u8]) -> Option<Session> {
    let key = std::str::from_utf8(key).ok()?;
    let (agent, sid) = key.split_once(':')?;
    (!agent.is_empty() && !sid.is_empty()).then(|| Session {
        agent: agent.to_string(),
        sid: sid.to_string(),
        path: path_of(path),
    })
}

#[cfg(unix)]
pub(super) fn path_of(raw: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(raw))
}

#[cfg(not(unix))]
pub(super) fn path_of(raw: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(raw).into_owned())
}

#[cfg(unix)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn path_bytes(path: &Path) -> Vec<u8> {
    path.to_string_lossy().into_owned().into_bytes()
}

pub(crate) fn registered(dir: &Path) -> io::Result<Vec<Session>> {
    let file = dir.join("sessions");
    let raw = match fs::read(&file) {
        Ok(raw) => raw,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            return Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", file.display()),
            ));
        }
    };
    let mut out: Vec<Session> = Vec::new();
    for line in raw.split(|byte| *byte == b'\n') {
        let mut parts = line.splitn(2, |byte| *byte == b'\t');
        let key = parts.next().unwrap_or_default();
        let path = parts.next().unwrap_or_default();
        if let Some(session) = session_of(key, path)
            && !out.iter().any(|item| item.key() == session.key())
        {
            out.push(session);
        }
    }
    if let Ok(text) = fs::read_to_string(dir.join("started"))
        && let Some(session) = session_of(text.trim().as_bytes(), b"")
        && !out.iter().any(|item| item.key() == session.key())
    {
        out.insert(0, session);
    }
    Ok(out)
}

pub(crate) fn register(dir: &Path, current: &Session) -> io::Result<()> {
    let mut rows = registered(dir)?;
    match rows.iter_mut().find(|row| row.key() == current.key()) {
        Some(row) if !current.path.as_os_str().is_empty() => row.path = current.path.clone(),
        Some(_) => {}
        None => rows.push(current.clone()),
    }
    let mut text = Vec::new();
    for row in &rows {
        text.extend_from_slice(row.key().as_bytes());
        text.push(b'\t');
        text.extend(path_bytes(&row.path));
        text.push(b'\n');
    }
    fs::create_dir_all(dir)?;
    write_private(&dir.join("sessions"), &text)
}

pub(crate) fn transcript(session: &Session) -> Option<PathBuf> {
    let path = if session.path.is_file() {
        session.path.clone()
    } else {
        transcripts::find_transcript(&session.agent, Some(&session.sid))?
    };
    let full = path.with_file_name("transcript_full.jsonl");
    Some(if session.agent == "agy" && full.is_file() {
        full
    } else {
        path
    })
}

pub(crate) fn has_reader(agent: &str) -> bool {
    matches!(agent, "claude" | "codex" | "agy")
}

pub(crate) fn refresh(dir: &Path, sessions: &[Session]) -> Refresh {
    build(dir, sessions, true).0
}

pub(crate) fn fresh_texts(dir: &Path, sessions: &[Session]) -> Vec<(PathBuf, String)> {
    build(dir, sessions, false).1
}

fn build(dir: &Path, sessions: &[Session], write: bool) -> (Refresh, Vec<(PathBuf, String)>) {
    let talks = dir.join("talks");
    let mut texts = Vec::new();
    let mut seen = HashSet::new();
    let mut out = Refresh {
        status: Vec::new(),
        write_errors: Vec::new(),
    };
    let mut talks_ready = None;
    for session in sessions {
        if !has_reader(&session.agent) {
            out.status.push(Status::NoReader);
            continue;
        }
        let Some(path) = transcript(session) else {
            out.status.push(Status::Missing);
            continue;
        };
        let entries = match read(&path, &session.agent, &mut seen) {
            Ok(entries) => entries,
            Err(error) => {
                out.status
                    .push(Status::Unreadable(format!("{}: {error}", path.display())));
                continue;
            }
        };
        out.status.push(Status::Written);
        if write
            && let Err(error) =
                talks_ready.get_or_insert_with(|| private_dir(&talks).map_err(|e| e.to_string()))
        {
            let line = format!("cannot write {}: {error}", talks.display());
            if !out.write_errors.contains(&line) {
                out.write_errors.push(line);
            }
            continue;
        }
        let fallback = fs::metadata(&path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |time| time.as_secs() as i64);
        let header = format!(
            "Agent: {}\nSession: {}\nTranscript: {}\n",
            session.agent,
            session.sid,
            path.display()
        );
        for (day, text) in days(entries, fallback, &header) {
            let file = talks.join(format!("{day}{}", session.file_end()));
            let text = match fs::read_to_string(&file) {
                Ok(old) => with_old_words(&old, &text),
                Err(error) if error.kind() == io::ErrorKind::NotFound => text,
                Err(error) => {
                    out.write_errors.push(format!(
                        "cannot write {}: cannot read the old file: {error}",
                        file.display()
                    ));
                    continue;
                }
            };
            if !write {
                texts.push((file, text));
            } else if let Err(error) = write_private(&file, text.as_bytes()) {
                out.write_errors
                    .push(format!("cannot write {}: {error}", file.display()));
            }
        }
    }
    (out, texts)
}

fn records(path: &Path, mut each: impl FnMut(usize, Value)) -> io::Result<()> {
    for (index, raw) in BufReader::new(fs::File::open(path)?)
        .split(b'\n')
        .enumerate()
    {
        let raw = raw?;
        if let Ok(record) = serde_json::from_slice::<Value>(&raw) {
            each(index, record);
        }
    }
    Ok(())
}

fn read(path: &Path, agent: &str, seen: &mut HashSet<String>) -> io::Result<Vec<Entry>> {
    let mut reader = Reader::default();
    records(path, |index, record| {
        if record["isSidechain"] == true {
            return;
        }
        if let Some(id) = record["uuid"]
            .as_str()
            .or_else(|| record["payload"]["id"].as_str())
            .filter(|id| !id.is_empty())
            && !seen.insert(format!("{agent}:{id}"))
        {
            return;
        }
        reader.line = index;
        reader.part = 0;
        reader.epoch = record["timestamp"]
            .as_str()
            .or_else(|| record["created_at"].as_str())
            .and_then(epoch_of);
        match agent {
            "claude" => claude(&record, &mut reader),
            "codex" => codex(&record, &mut reader),
            _ => agy(&record, &mut reader),
        }
    })?;
    Ok(reader.entries)
}

pub(crate) fn compactions(agent: &str, path: &Path) -> usize {
    let mut count = 0;
    let _ = records(path, |_, record| {
        let found = match agent {
            "claude" => record["type"] == "system" && record["subtype"] == "compact_boundary",
            "codex" => record["type"] == "compacted",
            "agy" => record["type"] == "CHECKPOINT",
            _ => false,
        };
        count += usize::from(found);
    });
    count
}

fn only_blocks(text: &str, names: &[&str]) -> bool {
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some(name) = names.iter().find(|name| {
            rest.strip_prefix('<')
                .and_then(|after| after.strip_prefix(**name))
                .is_some_and(|after| after.starts_with(['>', ' ']))
        }) else {
            return false;
        };
        let close = format!("</{name}>");
        let Some(end) = rest.find(&close) else {
            return false;
        };
        rest = rest[end + close.len()..].trim_start();
    }
    !text.trim().is_empty()
}

fn claude_text(text: &str) -> String {
    if only_blocks(text, CLAUDE_BLOCKS) || CLAUDE_TEXTS.contains(&text.trim()) {
        return String::new();
    }
    slash(text).unwrap_or_else(|| text.to_string())
}

fn codex_text(text: &str) -> String {
    let instructions = text.trim_start().starts_with("# AGENTS.md instructions")
        && text.trim_end().ends_with("</INSTRUCTIONS>");
    if instructions || only_blocks(text, CODEX_BLOCKS) {
        return String::new();
    }
    text.to_string()
}

fn texts(value: &Value) -> Vec<&str> {
    if let Some(text) = value.as_str() {
        return vec![text];
    }
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect()
}

fn wrapped<'a>(text: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    let after = text.strip_prefix(&format!("<{name}>"))?;
    let close = format!("</{name}>");
    let end = after.find(&close)?;
    Some((&after[..end], after[end + close.len()..].trim_start()))
}

fn slash(text: &str) -> Option<String> {
    let mut rest = text.trim();
    let mut name = None;
    let mut args = "";
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<command-args>") {
            args = after.strip_suffix("</command-args>")?;
            break;
        }
        if let Some((value, after)) = wrapped(rest, "command-name") {
            name = Some(value.trim().trim_start_matches('/'));
            rest = after;
        } else {
            rest = wrapped(rest, "command-message")?.1;
        }
    }
    let name = name?;
    Some(if args.trim().is_empty() {
        format!("/{name}")
    } else {
        format!("/{name} {args}")
    })
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn work_line(name: &str, input: &Value) -> String {
    if let Some(text) = ["description", "toolSummary", "Description"]
        .into_iter()
        .find_map(|key| input[key].as_str().filter(|text| !text.trim().is_empty()))
    {
        return one_line(text);
    }
    let base = |path: &str| {
        Path::new(path.trim())
            .file_name()
            .map_or_else(|| path.to_string(), |name| name.to_string_lossy().into())
    };
    let mut parts = vec![name.to_string()];
    parts.extend(
        FILE_KEYS
            .iter()
            .find_map(|key| input[*key].as_str())
            .map(base),
    );
    let patch = input
        .as_str()
        .or_else(|| input["input"].as_str())
        .unwrap_or("");
    parts.extend(patch.lines().filter_map(|line| {
        ["*** Add File: ", "*** Update File: ", "*** Delete File: "]
            .into_iter()
            .find_map(|start| line.strip_prefix(start))
            .map(base)
    }));
    one_line(&parts.join(" "))
}

fn question_text(list: &Value) -> String {
    let mut out = Vec::new();
    for question in list.as_array().into_iter().flatten() {
        if let Some(text) = question["question"].as_str() {
            out.push(text.to_string());
        }
        for option in question["options"].as_array().into_iter().flatten() {
            let label = option["label"].as_str().or(option.as_str()).unwrap_or("");
            match option["description"]
                .as_str()
                .filter(|text| !text.is_empty())
            {
                Some(about) => out.push(format!("- {label}: {about}")),
                None => out.push(format!("- {label}")),
            }
        }
    }
    out.join("\n")
}

fn answer_text(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| answer_text(item, out)),
        Value::Object(map) => map.values().for_each(|item| answer_text(item, out)),
        _ => {}
    }
}

fn answers_in_order(answers: &Value, order: &[String]) -> String {
    let Some(map) = answers.as_object() else {
        return String::new();
    };
    let mut keys: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|key| map.contains_key(*key))
        .collect();
    keys.extend(
        map.keys()
            .map(String::as_str)
            .filter(|key| !order.iter().any(|item| item == key)),
    );
    let mut out = Vec::new();
    for key in keys {
        answer_text(&map[key], &mut out);
    }
    out.join("\n")
}

fn origin_turn(kind: &str) -> Option<&'static str> {
    match kind {
        "human" | "" => None,
        "task-notification" => Some("task"),
        "peer" | "channel" => Some("channel"),
        _ => Some("other"),
    }
}

fn notice_turn(text: &str) -> Option<&'static str> {
    if only_blocks(text, &["task-notification"]) {
        Some("task")
    } else if only_blocks(text, &["channel"]) {
        Some("channel")
    } else {
        None
    }
}

fn queued_notice_turn(item: &Value) -> Option<&'static str> {
    if item["commandMode"] == "task-notification" {
        return Some("task");
    }
    let prompt = &item["prompt"];
    let only_text = prompt
        .as_array()
        .is_none_or(|blocks| blocks.iter().all(|block| block["type"] == "text"));
    let kinds: Vec<_> = texts(prompt).into_iter().map(notice_turn).collect();
    match kinds.first() {
        Some(Some(kind)) if only_text && kinds.iter().all(Option::is_some) => Some(kind),
        _ => None,
    }
}

fn claude_user_text(text: &str, out: &mut Reader) {
    match notice_turn(text) {
        Some(kind) => out.start_turn(kind),
        None => out.person(claude_text(text)),
    }
}

fn claude(record: &Value, out: &mut Reader) {
    let origin = record["origin"]["kind"].as_str().and_then(origin_turn);
    match record["type"].as_str().unwrap_or("") {
        "attachment" => {
            let item = &record["attachment"];
            if item["type"] != "queued_command" || item["isMeta"] == true {
                return;
            }
            if let Some(kind) = queued_notice_turn(item) {
                out.queued_notice(kind);
                return;
            }
            out.person_turn();
            if let Some(text) = item["prompt"].as_str()
                && notice_turn(text).is_none()
            {
                out.person(claude_text(text));
            }
            for block in item["prompt"].as_array().into_iter().flatten() {
                if block["type"] == "image" {
                    out.person(IMAGE.to_string());
                } else if let Some(text) = block["text"].as_str()
                    && notice_turn(text).is_none()
                {
                    out.person(claude_text(text));
                }
            }
        }
        "system" if record["subtype"] == "turn_duration" => out.end_turn(),
        "user" if record["isMeta"] == true || record["isCompactSummary"] == true => {
            if let Some(kind) = origin {
                out.start_turn(kind);
            }
        }
        "user" => {
            if let Some(kind) = origin {
                out.start_turn(kind);
                return;
            }
            let content = &record["message"]["content"];
            let tool_result = content
                .as_array()
                .into_iter()
                .flatten()
                .any(|block| block["type"] == "tool_result");
            if !tool_result {
                out.person_turn();
            }
            if let Some(text) = content.as_str() {
                claude_user_text(text, out);
            }
            let mut answered = false;
            for block in content.as_array().into_iter().flatten() {
                match block["type"].as_str() {
                    Some("text") => {
                        claude_user_text(block["text"].as_str().unwrap_or_default(), out)
                    }
                    Some("image") if !tool_result => out.person(IMAGE.to_string()),
                    Some("tool_result") if !answered => {
                        answered = true;
                        let result = &record["toolUseResult"];
                        let order: Vec<String> = result["questions"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|item| item["question"].as_str().map(str::to_string))
                            .collect();
                        out.person(answers_in_order(&result["answers"], &order));
                    }
                    _ => {}
                }
            }
        }
        "assistant" => {
            let content = &record["message"]["content"];
            if let Some(text) = content.as_str() {
                out.navigator(text.to_string());
            }
            for block in content.as_array().into_iter().flatten() {
                let name = block["name"].as_str().unwrap_or("tool");
                match block["type"].as_str() {
                    Some("text") => {
                        out.navigator(block["text"].as_str().unwrap_or_default().to_string())
                    }
                    Some("thinking") => out.note(block["thinking"].as_str().unwrap_or_default()),
                    Some("tool_use") if name == "AskUserQuestion" => {
                        out.navigator(question_text(&block["input"]["questions"]))
                    }
                    Some("tool_use") => out.work(work_line(name, &block["input"])),
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn parsed(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| value.clone())
}

fn codex(record: &Value, out: &mut Reader) {
    if record["type"] != "response_item" {
        return;
    }
    let payload = &record["payload"];
    let call = payload["call_id"].as_str().unwrap_or_default().to_string();
    match payload["type"].as_str().unwrap_or("") {
        "message" => match payload["role"].as_str() {
            Some("user") => {
                if let Some(text) = payload["content"].as_str() {
                    out.person(codex_text(text));
                }
                for block in payload["content"].as_array().into_iter().flatten() {
                    if block["type"] == "input_image" {
                        out.person(IMAGE.to_string());
                    } else if let Some(text) = block["text"].as_str() {
                        out.person(codex_text(text));
                    }
                }
            }
            Some("assistant") => {
                for text in texts(&payload["content"]) {
                    out.navigator(text.to_string());
                }
            }
            _ => {}
        },
        "reasoning" => {
            for text in texts(&payload["summary"]) {
                out.note(text);
            }
        }
        "function_call" | "custom_tool_call" => {
            let name = payload["name"].as_str().unwrap_or("tool");
            let input = if payload["arguments"].is_null() {
                parsed(&payload["input"])
            } else {
                parsed(&payload["arguments"])
            };
            if name == "request_user_input" {
                let ids = input["questions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|item| item["id"].as_str().map(str::to_string))
                    .collect();
                out.questions.insert(call, ids);
                out.navigator(question_text(&input["questions"]));
            } else {
                out.work(work_line(name, &input));
            }
        }
        "function_call_output" | "custom_tool_call_output" => {
            if let Some(order) = out.questions.remove(&call) {
                let output = parsed(&payload["output"]);
                out.person(answers_in_order(&output["answers"], &order));
            }
        }
        _ => {}
    }
}

fn agy_request(content: &str) -> &str {
    let Some(body) = content.strip_prefix("<USER_REQUEST>") else {
        return content;
    };
    let end = body
        .match_indices("</USER_REQUEST>")
        .find_map(|(at, close)| {
            let after = body[at + close.len()..].trim_start();
            (after.is_empty() || after.starts_with("<ADDITIONAL_METADATA>")).then_some(at)
        });
    let Some(end) = end else {
        return content;
    };
    let body = &body[..end];
    let body = body.strip_prefix('\n').unwrap_or(body);
    body.strip_suffix('\n').unwrap_or(body)
}

fn agy(record: &Value, out: &mut Reader) {
    let content = record["content"].as_str().unwrap_or_default();
    match record["type"].as_str().unwrap_or("") {
        "USER_INPUT" => {
            out.person(agy_request(content).to_string());
        }
        "PLANNER_RESPONSE" => {
            out.note(record["thinking"].as_str().unwrap_or_default());
            out.navigator(content.to_string());
            for call in record["tool_calls"].as_array().into_iter().flatten() {
                let name = call["name"].as_str().unwrap_or("tool");
                out.work(work_line(name, &parsed(&call["args"])));
            }
        }
        _ => {}
    }
}

pub(super) fn epoch_of(raw: &str) -> Option<i64> {
    let raw = raw.trim();
    let base = billet::clock::parse_unix(&format!("{}Z", raw.get(..19)?))?;
    let rest = &raw[19..];
    let Some(at) = rest.find(['+', '-']) else {
        return Some(base);
    };
    let zone: String = rest[at + 1..]
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    let hours: i64 = zone.get(..2)?.parse().ok()?;
    let minutes: i64 = zone.get(2..4).unwrap_or("00").parse().ok()?;
    let sign = if rest.as_bytes()[at] == b'-' { -1 } else { 1 };
    Some(base - sign * (hours * 3_600 + minutes * 60))
}

#[cfg(unix)]
pub(super) fn local(epoch: i64) -> (String, String) {
    use std::ffi::{c_char, c_int, c_long};
    #[repr(C)]
    struct Tm {
        sec: c_int,
        min: c_int,
        hour: c_int,
        mday: c_int,
        mon: c_int,
        year: c_int,
        wday: c_int,
        yday: c_int,
        isdst: c_int,
        gmtoff: c_long,
        zone: *const c_char,
    }
    unsafe extern "C" {
        fn tzset();
        fn localtime_r(time: *const i64, result: *mut Tm) -> *mut Tm;
    }
    let mut tm = Tm {
        sec: 0,
        min: 0,
        hour: 0,
        mday: 0,
        mon: 0,
        year: 0,
        wday: 0,
        yday: 0,
        isdst: 0,
        gmtoff: 0,
        zone: std::ptr::null(),
    };
    unsafe { tzset() };
    if unsafe { localtime_r(&epoch, &mut tm) }.is_null() {
        return utc(epoch);
    }
    (
        format!("{:04}-{:02}-{:02}", tm.year + 1900, tm.mon + 1, tm.mday),
        format!("{:02}:{:02}", tm.hour, tm.min),
    )
}

#[cfg(windows)]
pub(super) fn local(epoch: i64) -> (String, String) {
    use std::ffi::c_int;
    #[repr(C)]
    struct Tm {
        sec: c_int,
        min: c_int,
        hour: c_int,
        mday: c_int,
        mon: c_int,
        year: c_int,
        wday: c_int,
        yday: c_int,
        isdst: c_int,
    }
    unsafe extern "C" {
        fn _localtime64_s(result: *mut Tm, time: *const i64) -> c_int;
    }
    let mut tm = Tm {
        sec: 0,
        min: 0,
        hour: 0,
        mday: 0,
        mon: 0,
        year: 0,
        wday: 0,
        yday: 0,
        isdst: 0,
    };
    if unsafe { _localtime64_s(&mut tm, &epoch) } != 0 {
        return utc(epoch);
    }
    (
        format!("{:04}-{:02}-{:02}", tm.year + 1900, tm.mon + 1, tm.mday),
        format!("{:02}:{:02}", tm.hour, tm.min),
    )
}

#[cfg(not(any(unix, windows)))]
pub(super) fn local(epoch: i64) -> (String, String) {
    utc(epoch)
}

fn utc(epoch: i64) -> (String, String) {
    let (year, month, day) = billet::clock::civil_from_days(epoch.div_euclid(86_400));
    let rest = epoch.rem_euclid(86_400);
    (
        format!("{year:04}-{month:02}-{day:02}"),
        format!("{:02}:{:02}", rest / 3_600, rest % 3_600 / 60),
    )
}

pub(crate) fn kind_name(kind: Kind) -> String {
    match kind {
        Kind::Person => "person".to_string(),
        Kind::Navigator(None) => "navigator".to_string(),
        Kind::Navigator(Some(turn)) => format!("navigator, turn: {turn}"),
        Kind::Note => "note".to_string(),
        Kind::Work | Kind::Other => "work".to_string(),
    }
}

fn heading_line(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() >= 9
        && bytes.starts_with(b"## ")
        && bytes[3].is_ascii_digit()
        && bytes[4].is_ascii_digit()
        && bytes[5] == b':'
        && bytes[6].is_ascii_digit()
        && bytes[7].is_ascii_digit()
        && bytes[8] == b' '
}

pub(crate) fn part_text(time: &str, kind: Kind, text: &str) -> String {
    let name = kind_name(kind);
    if text.split('\n').any(heading_line) {
        let lines = text.split('\n').count();
        format!("## {time} {name}, lines: {lines}\n{text}\n")
    } else {
        format!("## {time} {name}\n{text}\n")
    }
}

fn sorted(mut entries: Vec<Entry>, fallback: i64) -> Vec<Entry> {
    let mut last = entries
        .iter()
        .find_map(|entry| entry.epoch)
        .unwrap_or(fallback);
    for entry in &mut entries {
        last = *entry.epoch.get_or_insert(last);
    }
    entries.sort_by_key(|entry| (entry.epoch, entry.line, entry.part));
    entries
}

fn days(entries: Vec<Entry>, fallback: i64, header: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_work = false;
    for entry in sorted(entries, fallback) {
        let (day, time) = local(entry.epoch.unwrap_or(fallback));
        if out.last().is_none_or(|(last, _)| *last != day) {
            out.push((day.clone(), format!("# {day}\n{header}")));
            in_work = false;
        }
        let Some((_, text)) = out.last_mut() else {
            continue;
        };
        if entry.kind == Kind::Work && in_work {
            text.pop();
            text.push_str(&format!("; {}\n", entry.text));
        } else if entry.kind == Kind::Work {
            text.push_str(&format!("\n## {time} work: {}\n", entry.text));
        } else {
            text.push('\n');
            text.push_str(&part_text(&time, entry.kind, &entry.text));
        }
        in_work = entry.kind == Kind::Work;
    }
    out
}

fn words_of<'a>(part: &Part<'a>) -> Option<(bool, &'a str)> {
    let words = part.raw.split_once('\n').map_or("", |(_, words)| words);
    match part.kind {
        Kind::Person => Some((true, words)),
        Kind::Navigator(_) => Some((false, words)),
        _ => None,
    }
}

fn with_old_words(old: &str, new: &str) -> String {
    let fresh = parse(new);
    let mut counts: HashMap<(bool, &str), usize> = HashMap::new();
    for key in fresh.parts.iter().filter_map(words_of) {
        *counts.entry(key).or_default() += 1;
    }
    let old = parse(old);
    let sure_borders = old.header.iter().any(|line| line.starts_with("Agent: "));
    let in_fresh = |words: &str| {
        fresh
            .parts
            .iter()
            .filter_map(words_of)
            .any(|(_, fresh_words)| fresh_words.contains(words))
    };
    let mut lost: Vec<(usize, &str)> = Vec::new();
    for part in old.parts {
        let Some(key) = words_of(&part) else {
            continue;
        };
        match counts.get_mut(&key) {
            Some(count) if *count > 0 => *count -= 1,
            _ if !sure_borders && in_fresh(key.1) => {}
            _ => {
                let place = fresh
                    .parts
                    .iter()
                    .position(|item| item.time > part.time)
                    .unwrap_or(fresh.parts.len());
                lost.push((place, part.raw));
            }
        }
    }
    if lost.is_empty() {
        return new.to_string();
    }
    let starts: Vec<usize> = fresh
        .parts
        .iter()
        .map(|part| part.raw.as_ptr() as usize - new.as_ptr() as usize)
        .collect();
    let mut out = String::new();
    let mut from = 0;
    for (index, start) in starts.iter().chain([&new.len()]).enumerate() {
        out.push_str(&new[from..*start]);
        from = *start;
        for (_, raw) in lost.iter().filter(|(place, _)| *place == index) {
            if index == starts.len() {
                out.push('\n');
            }
            out.push_str(raw);
            if !raw.ends_with('\n') {
                out.push('\n');
            }
            if index < starts.len() {
                out.push('\n');
            }
        }
    }
    out
}

pub(crate) struct Exchange {
    pub(crate) time: String,
    pub(crate) kind: Kind,
    pub(crate) text: String,
}

pub(crate) fn exchanges(path: &Path) -> io::Result<Vec<Exchange>> {
    let entries = read(path, "claude", &mut HashSet::new())?;
    Ok(sorted(entries, 0)
        .into_iter()
        .filter(|entry| matches!(entry.kind, Kind::Person | Kind::Navigator(None)))
        .map(|entry| Exchange {
            time: local(entry.epoch.unwrap_or(0)).1,
            kind: entry.kind,
            text: entry.text,
        })
        .collect())
}

pub(crate) struct Part<'a> {
    pub(crate) time: &'a str,
    pub(crate) kind: Kind,
    pub(crate) raw: &'a str,
}

pub(crate) struct Parsed<'a> {
    pub(crate) header: Vec<&'a str>,
    pub(crate) parts: Vec<Part<'a>>,
}

fn heading_of(line: &str) -> (&str, Kind, Option<usize>) {
    let line = line.trim_end_matches('\n');
    let time = &line[3..8];
    let rest = &line[9..];
    if rest == "work" || rest.starts_with("work: ") {
        return (time, Kind::Work, None);
    }
    let (name, count) = match rest.rsplit_once(", lines: ") {
        Some((name, digits))
            if !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            (name, digits.parse().ok())
        }
        _ => (rest, None),
    };
    let kind = match name {
        "person" => Kind::Person,
        "navigator" => Kind::Navigator(None),
        "navigator, turn: task" => Kind::Navigator(Some("task")),
        "navigator, turn: channel" => Kind::Navigator(Some("channel")),
        name if name.starts_with("navigator, turn: ") => Kind::Navigator(Some("other")),
        "note" => Kind::Note,
        _ => Kind::Other,
    };
    (time, kind, count)
}

pub(crate) fn parse(text: &str) -> Parsed<'_> {
    let lines: Vec<(usize, &str)> = text
        .split_inclusive('\n')
        .scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line))
        })
        .collect();
    let mut header = Vec::new();
    let mut parts = Vec::new();
    let mut index = 0;
    while index < lines.len() && !heading_line(lines[index].1) {
        let line = lines[index].1.trim_end_matches(['\n', '\r']);
        if index > 0 && !line.is_empty() {
            header.push(line);
        }
        index += 1;
    }
    while index < lines.len() {
        let (start, line) = lines[index];
        let (time, kind, count) = heading_of(line);
        index += 1;
        let end = match count {
            Some(count) => {
                index = (index + count).min(lines.len());
                let end = lines.get(index).map_or(text.len(), |(at, _)| *at);
                while index < lines.len() && !heading_line(lines[index].1) {
                    index += 1;
                }
                end
            }
            None => {
                while index < lines.len() && !heading_line(lines[index].1) {
                    index += 1;
                }
                let end = lines.get(index).map_or(text.len(), |(at, _)| *at);
                if index < lines.len() && index > 0 && lines[index - 1].1 == "\n" {
                    end - 1
                } else {
                    end
                }
            }
        };
        parts.push(Part {
            time,
            kind,
            raw: &text[start..end.max(start + line.len())],
        });
    }
    Parsed { header, parts }
}

pub(crate) struct DayFile {
    pub(crate) day: String,
    first: String,
    pub(crate) sid: String,
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    pub(crate) text: String,
}

#[cfg(test)]
pub(crate) fn test_day_file(day: &str, sid: &str, text: &str) -> DayFile {
    DayFile {
        day: day.to_string(),
        first: String::new(),
        sid: sid.to_string(),
        key: format!("claude:{sid}"),
        path: PathBuf::from(format!("/state/talks/{day}-claude-{sid}.md")),
        text: text.to_string(),
    }
}

pub(crate) fn day_files(dir: &Path, sessions: &[Session]) -> Vec<DayFile> {
    day_files_with(dir, sessions, &[])
}

pub(crate) fn day_files_with(
    dir: &Path,
    sessions: &[Session],
    fresh: &[(PathBuf, String)],
) -> Vec<DayFile> {
    let mut found: Vec<(PathBuf, Option<String>)> = fs::read_dir(dir.join("talks"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| (entry.path(), None))
        .collect();
    for (path, text) in fresh {
        match found.iter_mut().find(|(known, _)| known == path) {
            Some(item) => item.1 = Some(text.clone()),
            None => found.push((path.clone(), Some(text.clone()))),
        }
    }
    let mut files = Vec::new();
    for (path, fresh) in found {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (Some(day), Some(end)) = (name.get(..10), name.get(10..)) else {
            continue;
        };
        let Some(session) = sessions.iter().find(|session| session.file_end() == end) else {
            continue;
        };
        if !billet::clock::valid_date(day) {
            continue;
        }
        let Some(text) = fresh.or_else(|| fs::read_to_string(&path).ok()) else {
            continue;
        };
        let first = text
            .lines()
            .find(|line| heading_line(line))
            .and_then(|line| line.get(3..8))
            .unwrap_or_default()
            .to_string();
        files.push(DayFile {
            day: day.to_string(),
            first,
            sid: session.sid.clone(),
            key: session.key(),
            path,
            text,
        });
    }
    files.sort_by(|a, b| (&a.day, &a.first, &a.sid).cmp(&(&b.day, &b.first, &b.sid)));
    files
}

fn is_report(kind: Kind) -> bool {
    matches!(kind, Kind::Navigator(Some(_)))
}

pub(crate) fn has_talk(file: &DayFile) -> bool {
    parse(&file.text)
        .parts
        .iter()
        .any(|part| matches!(part.kind, Kind::Person | Kind::Navigator(_)))
}

pub(crate) struct Kept {
    pub(crate) kind: Kind,
    pub(crate) raw: String,
}

pub(crate) struct Piece {
    pub(crate) text: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) kept: Option<Kept>,
}

pub(crate) struct Pieces {
    pub(crate) head: String,
    pub(crate) items: Vec<Piece>,
}

#[cfg(test)]
impl Pieces {
    pub(crate) fn text(&self) -> String {
        if self.items.is_empty() {
            return String::new();
        }
        let mut out = self.head.clone();
        for item in &self.items {
            out.push_str(&item.text);
        }
        out
    }
}

pub(crate) fn pieces(file: &DayFile) -> Pieces {
    let parsed = parse(&file.text);
    let parts = &parsed.parts;
    let mut kept: Vec<bool> = parts
        .iter()
        .map(|part| matches!(part.kind, Kind::Person | Kind::Navigator(None)))
        .collect();
    let mut last_report = None;
    for (index, part) in parts.iter().enumerate() {
        if part.kind == Kind::Person
            && let Some(report) = last_report
        {
            kept[report] = true;
        }
        if is_report(part.kind) {
            last_report = Some(index);
        }
    }
    if let Some(report) = last_report {
        kept[report] = true;
    }
    let mut head = format!("Day file: {}\n", file.path.display());
    if kept.iter().any(|keep| *keep) {
        for line in &parsed.header {
            head.push_str(line);
            head.push('\n');
        }
    }
    let mut items = Vec::new();
    let mut index = 0;
    while index < parts.len() {
        if kept[index] {
            let part = &parts[index];
            let mut text = format!("\n{}", part.raw);
            if !part.raw.ends_with('\n') {
                text.push('\n');
            }
            items.push(Piece {
                text,
                from: part.time.to_string(),
                to: part.time.to_string(),
                kept: Some(Kept {
                    kind: part.kind,
                    raw: part.raw.to_string(),
                }),
            });
            index += 1;
            continue;
        }
        let start = index;
        while index < parts.len() && !kept[index] {
            index += 1;
        }
        let run = &parts[start..index];
        let reports = run.iter().filter(|part| is_report(part.kind)).count();
        let work = run.iter().filter(|part| part.kind == Kind::Work).count();
        let counts = [(reports, "reports"), (work, "work lines")]
            .iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, name)| format!("{count} {name}"))
            .collect::<Vec<_>>()
            .join(", ");
        let counts = if counts.is_empty() {
            String::new()
        } else {
            format!(": {counts}")
        };
        let from = run[0].time.to_string();
        let to = run[run.len() - 1].time.to_string();
        items.push(Piece {
            text: format!("\n({from}-{to}{counts})\n"),
            from,
            to,
            kept: None,
        });
    }
    Pieces { head, items }
}

#[cfg(test)]
pub(crate) fn reduced(file: &DayFile) -> String {
    pieces(file).text()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let number = NEXT.fetch_add(1, Ordering::SeqCst);
            let dir =
                std::env::temp_dir().join(format!("blt-loop-talk-{}-{number}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        fn file(&self, name: &str, lines: &[Value]) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
            fs::write(&path, text).unwrap();
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                for entry in fs::read_dir(&self.0).into_iter().flatten().flatten() {
                    let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o700));
                }
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn talk(agent: &str, lines: &[Value]) -> String {
        let scratch = Scratch::new();
        let path = scratch.file("t.jsonl", lines);
        let entries = read(&path, agent, &mut HashSet::new()).unwrap();
        days(entries, 0, "")
            .into_iter()
            .map(|(_, text)| text)
            .collect()
    }

    fn at(minute: u32) -> String {
        format!("2026-01-02T12:{minute:02}:00Z")
    }

    fn order(text: &str, parts: &[&str]) {
        let mut from = 0;
        for part in parts {
            let found = text[from..]
                .find(part)
                .unwrap_or_else(|| panic!("{part:?} not found after byte {from} in:\n{text}"));
            from += found + part.len();
        }
    }

    fn absent(text: &str, parts: &[&str]) {
        for part in parts {
            assert!(!text.contains(part), "{part:?} is in:\n{text}");
        }
    }

    fn user(id: &str, time: &str, content: Value) -> Value {
        json!({"type": "user", "uuid": id, "timestamp": time,
               "message": {"role": "user", "content": content}})
    }

    fn assistant(id: &str, time: &str, content: Value) -> Value {
        json!({"type": "assistant", "uuid": id, "timestamp": time,
               "message": {"role": "assistant", "content": content}})
    }

    fn item(time: &str, payload: Value) -> Value {
        json!({"timestamp": time, "type": "response_item", "payload": payload})
    }

    fn session(agent: &str, sid: &str, path: &Path) -> Session {
        Session {
            agent: agent.to_string(),
            sid: sid.to_string(),
            path: path.to_path_buf(),
        }
    }

    fn talk_file(dir: &Path, agent: &str, sid: &str) -> String {
        let end = format!("-{agent}-{sid}.md");
        let mut text = String::new();
        let mut names: Vec<PathBuf> = fs::read_dir(dir.join("talks"))
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.to_string_lossy().ends_with(&end))
            .collect();
        names.sort();
        for name in names {
            text.push_str(&fs::read_to_string(name).unwrap());
        }
        text
    }

    #[test]
    fn claude_words_stay_byte_for_byte() {
        let paste = format!(
            "look at this:\n{}\n  end  ",
            "line of a long paste\n".repeat(300)
        );
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!("Hello  there, żółw!\n\n  indented")),
                assistant(
                    "a1",
                    &at(2),
                    json!([{"type": "thinking", "thinking": "short thinking"},
                           {"type": "thinking", "thinking": format!("LONG{}", "y".repeat(1997)), "signature": "s"},
                           {"type": "thinking", "thinking": "  \n", "signature": "s"},
                           {"type": "text", "text": "Reply *one*\n- a\n- b  "}]),
                ),
                user("u2", &at(3), json!([{"type": "text", "text": paste}])),
                assistant("a2", &at(4), json!("plain string reply")),
            ],
        );
        order(
            &text,
            &[
                " person\nHello  there, żółw!\n\n  indented\n",
                " note\nshort thinking\n",
                " navigator\nReply *one*\n- a\n- b  \n",
                &format!(" person\n{paste}\n"),
                " navigator\nplain string reply\n",
            ],
        );
        absent(&text, &["LONG", " note\n  \n"]);
        let edge = talk(
            "claude",
            &[assistant(
                "a1",
                &at(2),
                json!([{"type": "thinking", "thinking": "ż".repeat(2000)}]),
            )],
        );
        assert!(
            edge.contains(&format!(" note\n{}\n", "ż".repeat(2000))),
            "{edge}"
        );
    }

    #[test]
    fn claude_queued_message_is_kept_once() {
        let queued = |id: &str, mode: &str, prompt: Value| {
            json!({"type": "attachment", "uuid": id, "timestamp": at(1),
                   "attachment": {"type": "queued_command", "commandMode": mode, "prompt": prompt}})
        };
        let text = talk(
            "claude",
            &[
                json!({"type": "queue-operation", "operation": "enqueue", "timestamp": at(1),
                       "content": "sent while working"}),
                queued("q1", "prompt", json!("sent while working")),
                json!({"type": "queue-operation", "operation": "dequeue", "timestamp": at(2)}),
                json!({"type": "queue-operation", "operation": "enqueue", "timestamp": at(2),
                       "content": "only in the queue log"}),
                queued(
                    "q2",
                    "prompt",
                    json!([{"type": "text", "text": "list prompt"},
                           {"type": "image", "source": {}}]),
                ),
                queued(
                    "q3",
                    "task-notification",
                    json!("<task-notification>done</task-notification>"),
                ),
                json!({"type": "attachment", "uuid": "q4", "timestamp": at(3),
                       "attachment": {"type": "queued_command", "commandMode": "prompt",
                                      "isMeta": true, "prompt": "<agent-message>peer</agent-message>"}}),
                user("u1", &at(4), json!("later message")),
            ],
        );
        assert_eq!(text.matches("sent while working").count(), 1, "{text}");
        order(
            &text,
            &[
                " person\nsent while working\n",
                " person\nlist prompt\n",
                " person\nlater message\n",
            ],
        );
        absent(
            &text,
            &["only in the queue log", "task-notification", "peer"],
        );
        let alone = talk("claude", &[queued("q1", "prompt", json!("sent alone"))]);
        assert!(alone.contains(" person\nsent alone\n"), "{alone}");
        let log = talk(
            "claude",
            &[
                json!({"type": "queue-operation", "operation": "enqueue", "timestamp": at(1),
                     "content": "log only"}),
            ],
        );
        assert_eq!(log, "");
    }

    #[test]
    fn claude_compaction_drops_the_summary_and_keeps_the_text_before() {
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!("before the compaction")),
                assistant(
                    "a1",
                    &at(2),
                    json!([{"type": "text", "text": "answer before"}]),
                ),
                json!({"type": "system", "subtype": "compact_boundary", "uuid": "b1",
                       "timestamp": at(3), "content": "Conversation compacted"}),
                json!({"type": "user", "uuid": "s1", "timestamp": at(3), "isCompactSummary": true,
                       "isVisibleInTranscriptOnly": true,
                       "message": {"role": "user", "content": "This session is being continued from a previous conversation. SUMMARY ONE"}}),
                json!({"type": "user", "uuid": "s2", "timestamp": at(3), "isCompactSummary": true,
                       "message": {"role": "user", "content": [{"type": "text", "text": "SUMMARY TWO"}]}}),
                user("u2", &at(4), json!("after the compaction")),
            ],
        );
        order(
            &text,
            &[
                " person\nbefore the compaction\n",
                " navigator\nanswer before\n",
                " person\nafter the compaction\n",
            ],
        );
        absent(&text, &["SUMMARY", "compacted"]);
    }

    #[test]
    fn claude_dialog_keeps_question_options_then_answers() {
        let text = talk(
            "claude",
            &[
                assistant(
                    "a1",
                    &at(5),
                    json!([{"type": "text", "text": "I ask you."},
                           {"type": "tool_use", "id": "t1", "name": "AskUserQuestion", "input": {"questions": [
                               {"question": "Which way?", "header": "Way", "multiSelect": false,
                                "options": [{"label": "Left", "description": "the short way"},
                                            {"label": "Right", "description": ""}]},
                               {"question": "Now?", "options": [{"label": "Yes"}, {"label": "No"}]}]}}]),
                ),
                json!({"type": "user", "uuid": "u1", "timestamp": at(5),
                       "message": {"role": "user", "content": [
                           {"type": "tool_result", "tool_use_id": "t1", "content": "User answered: SECRET RESULT"}]},
                       "toolUseResult": {"questions": [{"question": "Which way?"}, {"question": "Now?"}],
                                         "answers": {"Now?": "No", "Which way?": "Left, but slow"},
                                         "annotations": {}}}),
                assistant(
                    "a2",
                    &at(5),
                    json!([{"type": "text", "text": "Thank you."}]),
                ),
            ],
        );
        order(
            &text,
            &[
                " navigator\nI ask you.\n",
                " navigator\nWhich way?\n- Left: the short way\n- Right\nNow?\n- Yes\n- No\n",
                " person\nLeft, but slow\nNo\n",
                " navigator\nThank you.\n",
            ],
        );
        absent(&text, &["SECRET", "work"]);
    }

    #[test]
    fn equal_times_keep_the_order_of_the_file() {
        let text = talk(
            "claude",
            &[
                assistant(
                    "a1",
                    &at(5),
                    json!([{"type": "tool_use", "name": "Bash", "input": {"description": "first"}}]),
                ),
                user("u1", &at(5), json!("second")),
                assistant(
                    "a2",
                    &at(5),
                    json!([{"type": "text", "text": "third"},
                                               {"type": "tool_use", "name": "Bash", "input": {"description": "fourth"}}]),
                ),
                user("u2", &at(5), json!("fifth")),
            ],
        );
        order(
            &text,
            &[
                " work: first\n",
                " person\nsecond\n",
                " navigator\nthird\n",
                " work: fourth\n",
                " person\nfifth\n",
            ],
        );
    }

    #[test]
    fn claude_slash_command_keeps_its_arguments() {
        let text = talk(
            "claude",
            &[
                user(
                    "u1",
                    &at(1),
                    json!(
                        "<command-message>blt-loop</command-message>\n<command-name>/blt-loop</command-name>\n<command-args>dev B286 --rounds 2</command-args>"
                    ),
                ),
                json!({"type": "user", "uuid": "u2", "timestamp": at(1), "isMeta": true,
                       "message": {"role": "user", "content": [{"type": "text", "text": "Base directory for this skill: /x\nSKILL TEXT"}]}}),
                user(
                    "u3",
                    &at(2),
                    json!("Base directory for this skill: /y\nmy own words"),
                ),
                user(
                    "u4",
                    &at(2),
                    json!(
                        "<command-name>/clear</command-name>\n<command-message>clear</command-message>\n<command-args></command-args>"
                    ),
                ),
                user(
                    "u5",
                    &at(3),
                    json!("<local-command-stdout>LOCAL OUTPUT</local-command-stdout>"),
                ),
            ],
        );
        order(
            &text,
            &[
                " person\n/blt-loop dev B286 --rounds 2\n",
                " person\nBase directory for this skill: /y\nmy own words\n",
                " person\n/clear\n",
            ],
        );
        absent(&text, &["SKILL", "LOCAL OUTPUT", "command-"]);
    }

    #[test]
    fn claude_record_ids_edits_and_partial_replies() {
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!("first version")),
                user("u1", &at(1), json!("copy with the same id")),
                user("u2", &at(2), json!("first version")),
                user("u3", &at(3), json!("edited version")),
                assistant(
                    "a1",
                    &at(4),
                    json!([{"type": "text", "text": "partial rep"}]),
                ),
                user(
                    "u4",
                    &at(4),
                    json!([{"type": "text", "text": "[Request interrupted by user]"}]),
                ),
                json!({"type": "user", "timestamp": at(5), "message": {"role": "user", "content": "no id one"}}),
                json!({"type": "user", "timestamp": at(5), "message": {"role": "user", "content": "no id one"}}),
                json!({"type": "user", "message": {"role": "user", "content": "no time"}}),
            ],
        );
        assert_eq!(text.matches("first version").count(), 2, "{text}");
        assert_eq!(text.matches("no id one").count(), 2, "{text}");
        order(
            &text,
            &[
                "first version",
                "first version",
                "edited version",
                " navigator\npartial rep\n",
                "no id one",
                "no id one",
                " person\nno time\n",
            ],
        );
        absent(&text, &["copy with the same id", "Request interrupted"]);
    }

    #[test]
    fn claude_tool_run_is_one_work_line() {
        let long = "x".repeat(5000);
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!("go")),
                assistant(
                    "a1",
                    &at(2),
                    json!([{"type": "tool_use", "id": "t1", "name": "Bash",
                            "input": {"command": long, "description": "List project files"}}]),
                ),
                user(
                    "r1",
                    &at(2),
                    json!([{"type": "tool_result", "tool_use_id": "t1", "content": "OUT1"}]),
                ),
                assistant(
                    "a2",
                    &at(3),
                    json!([{"type": "tool_use", "id": "t2", "name": "Read", "input": {"file_path": "/p/src/main.rs"}},
                           {"type": "tool_use", "id": "t3", "name": "Bash", "input": {"command": "ls -la\n| wc"}}]),
                ),
                user(
                    "r2",
                    &at(3),
                    json!([{"type": "tool_result", "tool_use_id": "t2", "content": [{"type": "text", "text": "OUT2"}]}]),
                ),
                assistant(
                    "a3",
                    &at(4),
                    json!([{"type": "text", "text": "done"},
                           {"type": "tool_use", "id": "t4", "name": "Agent",
                            "input": {"description": "Find the\nreader", "prompt": "PROMPT TEXT"}}]),
                ),
            ],
        );
        order(
            &text,
            &[
                " person\ngo\n",
                " work: List project files; Read main.rs; Bash\n",
                " navigator\ndone\n",
                " work: Find the reader\n",
            ],
        );
        absent(&text, &["xxxx", "OUT", "PROMPT", "ls -la"]);
        assert_eq!(text.matches(" work: ").count(), 2, "{text}");
    }

    #[test]
    fn claude_drops_results_system_texts_and_side_chains() {
        let text = talk(
            "claude",
            &[
                user(
                    "u1",
                    &at(1),
                    json!([{"type": "tool_result", "tool_use_id": "t", "content": [{"type": "text", "text": "ARRAY RESULT"}]},
                           {"type": "tool_result", "tool_use_id": "t2", "content": "STRING RESULT"}]),
                ),
                user(
                    "u2",
                    &at(2),
                    json!([{"type": "text", "text": "<system-reminder>REMINDER</system-reminder>"}]),
                ),
                user(
                    "u3",
                    &at(3),
                    json!([{"type": "text", "text": "kept words"},
                           {"type": "text", "text": "\n<system-reminder>\nREMINDER TWO\n</system-reminder>\n"}]),
                ),
                user(
                    "u4",
                    &at(4),
                    json!("<task-notification>\n<task-id>1</task-id>NOTE</task-notification>"),
                ),
                json!({"type": "system", "uuid": "s1", "timestamp": at(5), "subtype": "informational", "content": "SYSTEM TEXT"}),
                json!({"type": "attachment", "uuid": "h1", "timestamp": at(5),
                       "attachment": {"type": "hook_additional_context", "content": ["HOOK TEXT"]}}),
                json!({"type": "user", "uuid": "m1", "timestamp": at(6), "isMeta": true,
                       "message": {"role": "user", "content": "META TEXT"}}),
                json!({"type": "assistant", "uuid": "c1", "timestamp": at(6), "isSidechain": true,
                       "message": {"role": "assistant", "content": [{"type": "text", "text": "SIDE CHAIN"}]}}),
                json!({"type": "user", "uuid": "c2", "timestamp": at(6), "isSidechain": true,
                       "message": {"role": "user", "content": "SIDE PROMPT"}}),
                user(
                    "u5",
                    &at(7),
                    json!([{"type": "image", "source": {"data": "IMAGEDATA"}}]),
                ),
            ],
        );
        assert!(text.contains(" person\nkept words\n"), "{text}");
        absent(
            &text,
            &[
                "RESULT",
                "REMINDER",
                "NOTE",
                "SYSTEM",
                "HOOK",
                "META",
                "SIDE",
                "IMAGEDATA",
            ],
        );
    }

    #[test]
    fn a_talk_file_read_in_a_session_is_not_in_its_talk() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let first = scratch.file(
            "a.jsonl",
            &[user("u1", &at(1), json!("unique words of the day before"))],
        );
        let one = session("claude", "s1", &first);
        refresh(&dir, std::slice::from_ref(&one));
        let old = talk_file(&dir, "claude", "s1");
        assert!(old.contains("unique words of the day before"), "{old}");
        let file = fs::read_dir(dir.join("talks"))
            .unwrap()
            .flatten()
            .next()
            .unwrap()
            .path();
        let file = file.to_string_lossy();
        let second = scratch.file(
            "b.jsonl",
            &[
                user("v1", &at(2), json!("read the talk")),
                assistant(
                    "w1",
                    &at(3),
                    json!([{"type": "tool_use", "id": "t1", "name": "Read", "input": {"file_path": file}},
                           {"type": "tool_use", "id": "t2", "name": "Bash", "input": {"command": format!("cat {file}")}}]),
                ),
                user(
                    "v2",
                    &at(3),
                    json!([{"type": "tool_result", "tool_use_id": "t1", "content": old},
                           {"type": "tool_result", "tool_use_id": "t2", "content": [{"type": "text", "text": old}]}]),
                ),
                assistant("w2", &at(4), json!([{"type": "text", "text": "I read it."}])),
            ],
        );
        refresh(&dir, &[one, session("claude", "s2", &second)]);
        let new = talk_file(&dir, "claude", "s2");
        order(
            &new,
            &[
                " person\nread the talk\n",
                " work: Read ",
                " navigator\nI read it.\n",
            ],
        );
        absent(&new, &["unique words of the day before"]);
    }

    #[test]
    fn codex_keeps_one_copy_of_each_message() {
        let event = |time: &str, payload: Value| json!({"timestamp": time, "type": "event_msg", "payload": payload});
        let text = talk(
            "codex",
            &[
                json!({"timestamp": at(0), "type": "session_meta", "payload": {"id": "x", "cwd": "/p"}}),
                item(
                    &at(1),
                    json!({"type": "message", "role": "user", "content": [
                    {"type": "input_text", "text": "# AGENTS.md instructions for /p\n\n<INSTRUCTIONS>\nAGENTS TEXT\n</INSTRUCTIONS>"}]}),
                ),
                item(
                    &at(1),
                    json!({"type": "message", "role": "user", "content": [
                    {"type": "input_text", "text": "<environment_context>\nENV</environment_context>"}]}),
                ),
                item(
                    &at(2),
                    json!({"type": "message", "role": "user", "content": [
                    {"type": "input_text", "text": "codex person one  \n"}]}),
                ),
                event(
                    &at(2),
                    json!({"type": "user_message", "message": "codex person one  \n", "images": []}),
                ),
                item(
                    &at(3),
                    json!({"type": "reasoning", "id": "rs1", "summary": [{"type": "summary_text", "text": "THINKING"}, {"type": "summary_text", "text": "LONG".repeat(501)}]}),
                ),
                item(
                    &at(3),
                    json!({"type": "message", "id": "m1", "role": "assistant", "phase": "final_answer",
                                    "content": [{"type": "output_text", "text": "codex reply"}]}),
                ),
                event(
                    &at(3),
                    json!({"type": "agent_message", "message": "codex reply"}),
                ),
                item(
                    &at(3),
                    json!({"type": "message", "id": "m1", "role": "assistant",
                                    "content": [{"type": "output_text", "text": "codex reply"}]}),
                ),
                item(
                    &at(4),
                    json!({"type": "message", "role": "developer", "content": [
                    {"type": "input_text", "text": "DEVELOPER"}]}),
                ),
            ],
        );
        assert_eq!(text.matches("codex person one").count(), 1, "{text}");
        assert_eq!(text.matches("codex reply").count(), 1, "{text}");
        order(
            &text,
            &[
                " person\ncodex person one  \n\n",
                " note\nTHINKING\n",
                " navigator\ncodex reply\n",
            ],
        );
        absent(&text, &["AGENTS", "ENV", "LONG", "DEVELOPER"]);
    }

    #[test]
    fn codex_dialog_keeps_question_options_then_answers() {
        let args = json!({"questions": [
            {"id": "way", "header": "Way", "question": "Which way?",
             "options": [{"label": "Left", "description": "short"}, {"label": "Right", "description": "long"}]},
            {"id": "now", "header": "Now", "question": "Now?",
             "options": [{"label": "Yes", "description": "at once"}]}]})
        .to_string();
        let output = json!({"answers": {"now": {"answers": ["Yes"]},
                                        "way": {"answers": ["Right", "user_note: take care"]}},
                            "other": "SECRET"})
        .to_string();
        let text = talk(
            "codex",
            &[
                item(
                    &at(1),
                    json!({"type": "function_call", "id": "fc1", "name": "request_user_input",
                                    "arguments": args, "call_id": "call1"}),
                ),
                item(
                    &at(1),
                    json!({"type": "function_call_output", "call_id": "call1", "output": output}),
                ),
                item(
                    &at(2),
                    json!({"type": "function_call", "id": "fc2", "name": "exec_command",
                                    "arguments": json!({"cmd": "cat x"}).to_string(), "call_id": "call2"}),
                ),
                item(
                    &at(2),
                    json!({"type": "function_call_output", "call_id": "call2",
                                    "output": "{\"answers\": {\"a\": \"NOT AN ANSWER\"}}"}),
                ),
            ],
        );
        order(
            &text,
            &[
                " navigator\nWhich way?\n- Left: short\n- Right: long\nNow?\n- Yes: at once\n",
                " person\nRight\nuser_note: take care\nYes\n",
                " work: exec_command\n",
            ],
        );
        absent(&text, &["SECRET", "NOT AN ANSWER", "cat x"]);
    }

    #[test]
    fn codex_tool_run_is_one_work_line() {
        let long = "y".repeat(5000);
        let text = talk(
            "codex",
            &[
                item(
                    &at(1),
                    json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "go"}]}),
                ),
                item(
                    &at(2),
                    json!({"type": "function_call", "name": "exec_command", "call_id": "c1",
                                    "arguments": json!({"cmd": long, "workdir": "/p"}).to_string()}),
                ),
                item(
                    &at(2),
                    json!({"type": "function_call_output", "call_id": "c1", "output": "OUT"}),
                ),
                item(
                    &at(3),
                    json!({"type": "custom_tool_call", "name": "apply_patch", "call_id": "c2",
                                    "input": "*** Begin Patch\n*** Update File: /p/src/a.rs\n@@\n-x\n+y\n*** Add File: b.md\n+z\n*** End Patch"}),
                ),
                item(
                    &at(3),
                    json!({"type": "custom_tool_call_output", "call_id": "c2", "output": "OUT"}),
                ),
                item(
                    &at(4),
                    json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "done"}]}),
                ),
            ],
        );
        order(
            &text,
            &[
                " person\ngo\n",
                " work: exec_command; apply_patch a.rs b.md\n",
                " navigator\ndone\n",
            ],
        );
        absent(&text, &["yyyy", "OUT", "+y"]);
    }

    #[test]
    fn claude_person_text_with_tags_stays_byte_for_byte() {
        let kept = [
            "Make sure <system-reminder> blocks go away and KEEP THIS IMPORTANT END",
            "Why does Claude wrap <command-name>/help</command-name> in XML? KEEP MY QUESTION",
            "  see <system-reminder>pasted</system-reminder>  and my words  ",
            "<system-reminder>pasted</system-reminder> then my words",
            "<task-notification>pasted</task-notification> my note",
            "<command-name>/x</command-name> words after the wrapper",
            "Caveat: I mean this",
            "This session is being continued from a previous conversation, I said.",
            "[Request interrupted by user] and then more",
            "<skill>a pasted skill</skill>",
            "<environment_context>pasted</environment_context>",
        ];
        let mut lines: Vec<Value> = kept
            .iter()
            .enumerate()
            .map(|(index, text)| user(&format!("u{index}"), &at(1), json!(text)))
            .collect();
        lines.push(user(
            "b1",
            &at(2),
            json!([{"type": "text", "text": "<bash-stdout>x</bash-stdout> is what I saw"}]),
        ));
        lines.push(json!({"type": "attachment", "uuid": "q1", "timestamp": at(2),
            "attachment": {"type": "queued_command", "commandMode": "prompt",
                           "prompt": [{"type": "text", "text": "queued <system-reminder> text"},
                                      {"type": "text", "text": "<system-reminder>QUEUED REMINDER</system-reminder>"}]}}));
        lines.push(user(
            "c1",
            &at(3),
            json!("<command-message>x</command-message>\n<command-name>/x</command-name>\n<command-args>use <command-name>y</command-name> and </command-args> here</command-args>"),
        ));
        lines.push(user(
            "c2",
            &at(3),
            json!("<bash-stdout>BASH OUT</bash-stdout><bash-stderr></bash-stderr>"),
        ));
        lines.push(user(
            "c3",
            &at(3),
            json!(" <system-reminder>A</system-reminder>\n<system-reminder>B</system-reminder> "),
        ));
        let text = talk("claude", &lines);
        let mut parts: Vec<String> = kept
            .iter()
            .map(|text| format!(" person\n{text}\n"))
            .collect();
        parts.push(" person\n<bash-stdout>x</bash-stdout> is what I saw\n".to_string());
        parts.push(" person\nqueued <system-reminder> text\n".to_string());
        parts.push(
            " person\n/x use <command-name>y</command-name> and </command-args> here\n".to_string(),
        );
        order(&text, &parts.iter().map(String::as_str).collect::<Vec<_>>());
        absent(&text, &["QUEUED REMINDER", "BASH OUT", ">A<", ">B<"]);
    }

    #[test]
    fn codex_blocks_are_filtered_one_by_one() {
        let message = |time: &str, blocks: &[&str]| {
            let content: Vec<Value> = blocks
                .iter()
                .map(|text| json!({"type": "input_text", "text": text}))
                .collect();
            item(
                time,
                json!({"type": "message", "role": "user", "content": content}),
            )
        };
        let text = talk(
            "codex",
            &[
                message(
                    &at(1),
                    &["first person words", "<skill>\nSKILL BODY\n</skill>"],
                ),
                message(
                    &at(2),
                    &[
                        "<environment_context>\nENV\n</environment_context>",
                        "second person words",
                    ],
                ),
                message(
                    &at(3),
                    &[
                        "# AGENTS.md instructions for /p\n\n<INSTRUCTIONS>\nAGENTS\n</INSTRUCTIONS>",
                        "<environment_context>ENV2</environment_context>",
                    ],
                ),
                message(&at(4), &["see <skill>inline</skill> here"]),
                message(
                    &at(5),
                    &["<environment_context>pasted</environment_context> and words"],
                ),
                message(
                    &at(6),
                    &["<system-reminder>codex has none</system-reminder>"],
                ),
                message(&at(7), &["# AGENTS.md instructions are what I want"]),
            ],
        );
        order(
            &text,
            &[
                " person\nfirst person words\n",
                " person\nsecond person words\n",
                " person\nsee <skill>inline</skill> here\n",
                " person\n<environment_context>pasted</environment_context> and words\n",
                " person\n<system-reminder>codex has none</system-reminder>\n",
                " person\n# AGENTS.md instructions are what I want\n",
            ],
        );
        absent(&text, &["SKILL BODY", "ENV\n", "ENV2", "AGENTS\n"]);
        assert_eq!(text.matches(" person\n").count(), 6, "{text}");
    }

    #[test]
    fn antigravity_request_ends_at_its_own_close_tag() {
        let text = talk(
            "agy",
            &[
                json!({"type": "USER_INPUT", "step_index": 0, "created_at": at(1),
                       "content": "<USER_REQUEST>\n\nwrite </USER_REQUEST> in the docs\n\n</USER_REQUEST>\n<ADDITIONAL_METADATA>\nMETA\n</ADDITIONAL_METADATA>"}),
                json!({"type": "USER_INPUT", "step_index": 1, "created_at": at(2),
                       "content": "<USER_REQUEST>\ncut record with no end"}),
                json!({"type": "USER_INPUT", "step_index": 2, "created_at": at(3),
                       "content": "plain <USER_REQUEST> text"}),
            ],
        );
        order(
            &text,
            &[
                " person\n\nwrite </USER_REQUEST> in the docs\n\n\n",
                " person\n<USER_REQUEST>\ncut record with no end\n",
                " person\nplain <USER_REQUEST> text\n",
            ],
        );
        absent(&text, &["META"]);
    }

    #[test]
    fn antigravity_keeps_words_and_one_work_line() {
        let long = "z".repeat(5000);
        let text = talk(
            "agy",
            &[
                json!({"type": "USER_INPUT", "step_index": 0, "created_at": at(1),
                       "content": "<USER_REQUEST>\nagy person  words\n</USER_REQUEST>\n<ADDITIONAL_METADATA>META</ADDITIONAL_METADATA>"}),
                json!({"type": "PLANNER_RESPONSE", "step_index": 1, "created_at": at(2), "thinking": "THINK",
                       "tool_calls": [{"name": "run_command", "args": {"CommandLine": long, "toolSummary": "List agy files"}},
                                      {"name": "view_file", "args": json!({"AbsolutePath": "/p/src/lib.rs"}).to_string()}]}),
                json!({"type": "GENERIC", "step_index": 2, "created_at": at(2), "content": "TOOL OUTPUT"}),
                json!({"type": "PLANNER_RESPONSE", "step_index": 3, "created_at": at(3), "content": "agy reply", "thinking": "LONG".repeat(501)}),
                json!({"type": "SYSTEM_MESSAGE", "step_index": 4, "created_at": at(3), "content": "SYSTEM"}),
            ],
        );
        order(
            &text,
            &[
                " person\nagy person  words\n",
                " note\nTHINK\n",
                " work: List agy files; view_file lib.rs\n",
                " navigator\nagy reply\n",
            ],
        );
        absent(&text, &["META", "LONG", "zzzz", "TOOL OUTPUT", "SYSTEM"]);
    }

    #[test]
    fn antigravity_reads_the_full_transcript() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let line = |text: &str| json!({"type": "PLANNER_RESPONSE", "step_index": 1, "created_at": at(1), "content": text});
        let short = scratch.file("brain/g1/logs/transcript.jsonl", &[line("cut reply…")]);
        scratch.file(
            "brain/g1/logs/transcript_full.jsonl",
            &[line("whole reply, not cut")],
        );
        refresh(&dir, &[session("agy", "g1", &short)]);
        let text = talk_file(&dir, "agy", "g1");
        assert!(
            text.contains(" navigator\nwhole reply, not cut\n"),
            "{text}"
        );
        absent(&text, &["cut reply"]);
    }

    #[test]
    fn times_with_offsets_and_days() {
        let utc = epoch_of("2026-03-08T06:30:00Z");
        assert!(utc.is_some());
        assert_eq!(epoch_of("2026-03-08T01:30:00-05:00"), utc);
        assert_eq!(epoch_of("2026-03-08T06:30:00.123Z"), utc);
        assert_eq!(epoch_of("2026-03-08T08:00:00+0130"), utc);
        assert_eq!(epoch_of("2026-03-08T08:00:00.5+01:30"), utc);
        assert_eq!(epoch_of("bad"), None);
        let text: Vec<(String, String)> = days(
            vec![
                Entry {
                    epoch: epoch_of("2026-01-04T12:00:00Z"),
                    line: 1,
                    part: 1,
                    kind: Kind::Person,
                    text: "later".into(),
                },
                Entry {
                    epoch: epoch_of("2026-01-02T12:00:00Z"),
                    line: 0,
                    part: 1,
                    kind: Kind::Person,
                    text: "first".into(),
                },
            ],
            0,
            "",
        );
        assert_eq!(text.len(), 2);
        assert!(
            text[0].1.starts_with(&format!("# {}\n", text[0].0)),
            "{text:?}"
        );
        assert!(
            text[0].1.contains("first") && text[1].1.contains("later"),
            "{text:?}"
        );
    }

    #[test]
    fn register_seeds_started_and_replaces_paths_in_place() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("started"), "claude:c2\n").unwrap();
        let keys = |dir: &Path| {
            registered(dir)
                .unwrap()
                .iter()
                .map(Session::key)
                .collect::<Vec<_>>()
        };
        assert_eq!(keys(&dir), ["claude:c2"]);
        register(&dir, &session("claude", "c3", Path::new("/t/c3"))).unwrap();
        register(&dir, &session("codex", "x1", Path::new("/t/x1"))).unwrap();
        register(&dir, &session("claude", "c3", Path::new("/t/moved"))).unwrap();
        register(&dir, &session("codex", "x1", Path::new(""))).unwrap();
        register(&dir, &session("opencode", "o1", Path::new(""))).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("sessions")).unwrap(),
            "claude:c2\t\nclaude:c3\t/t/moved\ncodex:x1\t/t/x1\nopencode:o1\t\n"
        );
        fs::write(dir.join("started"), "codex:x1\n").unwrap();
        assert_eq!(
            keys(&dir),
            ["claude:c2", "claude:c3", "codex:x1", "opencode:o1"]
        );
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            names.iter().all(|name| !name.contains(".tmp.")),
            "{names:?}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.join("sessions"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn register_puts_an_unlisted_started_session_first() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("sessions"), "claude:a\t/t/a\ncodex:b\t/t/b\n").unwrap();
        fs::write(dir.join("started"), "claude:new\n").unwrap();
        let keys: Vec<String> = registered(&dir).unwrap().iter().map(Session::key).collect();
        assert_eq!(keys, ["claude:new", "claude:a", "codex:b"]);
        register(&dir, &session("claude", "c", Path::new("/t/c"))).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("sessions")).unwrap(),
            "claude:new\t\nclaude:a\t/t/a\ncodex:b\t/t/b\nclaude:c\t/t/c\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn register_keeps_path_bytes_that_are_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        fs::create_dir_all(&dir).unwrap();
        let old = b"claude:a\t/t/caf\xe9.jsonl\n".to_vec();
        fs::write(dir.join("sessions"), &old).unwrap();
        let rows = registered(&dir).unwrap();
        assert_eq!(rows[0].path.as_os_str().as_bytes(), b"/t/caf\xe9.jsonl");
        register(&dir, &session("codex", "b", Path::new("/t/b"))).unwrap();
        let mut both = old;
        both.extend_from_slice(b"codex:b\t/t/b\n");
        assert_eq!(fs::read(dir.join("sessions")).unwrap(), both);
    }

    #[cfg(unix)]
    #[test]
    fn register_does_not_replace_a_file_it_cannot_read() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sessions");
        fs::write(&file, "claude:a\t/t/a\ncodex:b\t/t/b\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        let readable = fs::read(&file).is_ok();
        let listed = registered(&dir);
        let added = register(&dir, &session("claude", "c", Path::new("/t/c")));
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        if !readable {
            let error = listed.unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            assert!(error.to_string().contains("sessions"), "{error}");
            assert!(added.is_err());
            assert_eq!(
                fs::read_to_string(&file).unwrap(),
                "claude:a\t/t/a\ncodex:b\t/t/b\n"
            );
        }
        fs::remove_file(&file).unwrap();
        assert_eq!(registered(&dir).unwrap(), Vec::new());
    }

    #[test]
    fn refresh_keeps_a_copied_record_in_the_first_session_only() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let a = scratch.file(
            "a.jsonl",
            &[
                user("shared-1", &at(1), json!("shared old")),
                user("a1", &at(2), json!("a own")),
            ],
        );
        let b = scratch.file(
            "b.jsonl",
            &[
                user("shared-1", &at(1), json!("shared old")),
                user("b1", &at(3), json!("b own")),
            ],
        );
        refresh(
            &dir,
            &[session("claude", "sa", &a), session("claude", "sb", &b)],
        );
        order(&talk_file(&dir, "claude", "sa"), &["shared old", "a own"]);
        let second = talk_file(&dir, "claude", "sb");
        assert!(second.contains("b own"), "{second}");
        absent(&second, &["shared old"]);
        fs::remove_dir_all(dir.join("talks")).unwrap();
        refresh(
            &dir,
            &[session("claude", "sb", &b), session("claude", "sa", &a)],
        );
        assert!(talk_file(&dir, "claude", "sb").contains("shared old"));
        absent(&talk_file(&dir, "claude", "sa"), &["shared old"]);
    }

    #[cfg(unix)]
    #[test]
    fn refresh_goes_on_after_missing_unreadable_and_no_reader() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let bad = scratch.file("bad.jsonl", &[user("x1", &at(1), json!("bad words"))]);
        fs::set_permissions(&bad, fs::Permissions::from_mode(0o000)).unwrap();
        let good = scratch.file("good.jsonl", &[user("g1", &at(1), json!("good words"))]);
        let gone = "gone-b286-unit";
        let sessions = [
            session("claude", "bad", &bad),
            session("agy", gone, &scratch.0.join("none.jsonl")),
            session("opencode", "o1", Path::new("")),
            session("claude", "good", &good),
        ];
        let done = refresh(&dir, &sessions);
        assert!(done.write_errors.is_empty(), "{:?}", done.write_errors);
        if fs::File::open(&bad).is_ok() {
            return;
        }
        assert!(
            matches!(&done.status[0], Status::Unreadable(error) if error.contains("bad.jsonl")),
            "{:?}",
            done.status
        );
        assert_eq!(
            done.status[1..],
            [Status::Missing, Status::NoReader, Status::Written]
        );
        assert!(talk_file(&dir, "claude", "good").contains("good words"));
    }

    fn parts_of(text: &str) -> Vec<(String, String)> {
        parse(text)
            .parts
            .iter()
            .map(|part| {
                let (head, body) = part.raw.split_once('\n').unwrap_or((part.raw, ""));
                let name = head[9..].to_string();
                (name, body.strip_suffix('\n').unwrap_or(body).to_string())
            })
            .collect()
    }

    fn expect(text: &str, wanted: &[(&str, &str)]) {
        let got = parts_of(text);
        let wanted: Vec<(String, String)> = wanted
            .iter()
            .map(|(name, body)| (name.to_string(), body.to_string()))
            .collect();
        assert_eq!(got, wanted, "{text}");
    }

    fn long_paste() -> String {
        format!("{}end of paste  ", "a long pasted line, żółw\n".repeat(400))
    }

    #[test]
    fn claude_words_go_to_day_files_byte_for_byte() {
        let paste = long_paste();
        let queued = json!({"type": "attachment", "uuid": "q1", "timestamp": at(9),
            "attachment": {"type": "queued_command", "commandMode": "prompt",
                           "prompt": [{"type": "text", "text": "queued one "}, {"type": "text", "text": " queued two"}]}});
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!("plain words")),
                user("u2", &at(2), json!("  spaces at both ends  ")),
                user("u3", &at(3), json!("żółw 日本 🐢")),
                user("u4", &at(4), json!(paste)),
                user(
                    "u5",
                    &at(5),
                    json!([{"type": "text", "text": "block one"}, {"type": "text", "text": "block two\n"}]),
                ),
                user(
                    "u6",
                    &at(6),
                    json!(
                        "<command-message>forge</command-message>\n<command-name>/forge</command-name>\n<command-args>dev  B1 </command-args>"
                    ),
                ),
                user(
                    "u7",
                    &at(7),
                    json!("<system-reminder>r</system-reminder>\nwords after a block"),
                ),
                user(
                    "u8",
                    &at(8),
                    json!("<system-reminder>only a block</system-reminder>"),
                ),
                user("u9", &at(8), json!("")),
                user("u10", &at(8), json!([{"type": "text", "text": "   "}])),
                queued,
                assistant(
                    "a1",
                    &at(10),
                    json!([{"type": "text", "text": " nav one"}, {"type": "text", "text": "nav two \n"}]),
                ),
                assistant("a2", &at(11), json!("nav string")),
            ],
        );
        expect(
            &text,
            &[
                ("person", "plain words"),
                ("person", "  spaces at both ends  "),
                ("person", "żółw 日本 🐢"),
                ("person", &paste),
                ("person", "block one"),
                ("person", "block two\n"),
                ("person", "/forge dev  B1 "),
                (
                    "person",
                    "<system-reminder>r</system-reminder>\nwords after a block",
                ),
                ("person", "queued one "),
                ("person", " queued two"),
                ("navigator", " nav one"),
                ("navigator", "nav two \n"),
                ("navigator", "nav string"),
            ],
        );
        absent(&text, &["only a block"]);
    }

    #[test]
    fn codex_words_go_to_day_files_byte_for_byte() {
        let paste = long_paste();
        let said = |time: &str, role: &str, blocks: Value| {
            item(
                time,
                json!({"type": "message", "role": role, "content": blocks}),
            )
        };
        let text = talk(
            "codex",
            &[
                said(
                    &at(1),
                    "user",
                    json!([{"type": "input_text", "text": "plain words"}]),
                ),
                said(
                    &at(2),
                    "user",
                    json!([{"type": "input_text", "text": "  spaces at both ends  "}]),
                ),
                said(
                    &at(3),
                    "user",
                    json!([{"type": "input_text", "text": "żółw 日本 🐢"}]),
                ),
                said(
                    &at(4),
                    "user",
                    json!([{"type": "input_text", "text": paste}]),
                ),
                said(
                    &at(5),
                    "user",
                    json!([{"type": "input_text", "text": "block one"}, {"type": "input_text", "text": "block two\n"}]),
                ),
                said(
                    &at(6),
                    "user",
                    json!([{"type": "input_text", "text": "<command-name>/x</command-name> args"}]),
                ),
                said(
                    &at(7),
                    "user",
                    json!([{"type": "input_text", "text": "<environment_context>e</environment_context>\nwords after a block"}]),
                ),
                said(
                    &at(8),
                    "user",
                    json!([{"type": "input_text", "text": "<environment_context>only a block</environment_context>"}]),
                ),
                said(&at(8), "user", json!([{"type": "input_text", "text": ""}])),
                said(
                    &at(9),
                    "assistant",
                    json!([{"type": "output_text", "text": " nav one"}, {"type": "output_text", "text": "nav two \n"}]),
                ),
            ],
        );
        expect(
            &text,
            &[
                ("person", "plain words"),
                ("person", "  spaces at both ends  "),
                ("person", "żółw 日本 🐢"),
                ("person", &paste),
                ("person", "block one"),
                ("person", "block two\n"),
                ("person", "<command-name>/x</command-name> args"),
                (
                    "person",
                    "<environment_context>e</environment_context>\nwords after a block",
                ),
                ("navigator", " nav one"),
                ("navigator", "nav two \n"),
            ],
        );
        absent(&text, &["only a block"]);
    }

    #[test]
    fn antigravity_words_go_to_day_files_byte_for_byte() {
        let paste = long_paste();
        let asked = |time: &str, words: &str| {
            json!({"type": "USER_INPUT", "created_at": time,
                   "content": format!("<USER_REQUEST>\n{words}\n</USER_REQUEST>\n<ADDITIONAL_METADATA>M</ADDITIONAL_METADATA>")})
        };
        let text = talk(
            "agy",
            &[
                asked(&at(1), "plain words"),
                asked(&at(2), "  spaces at both ends  "),
                asked(&at(3), "żółw 日本 🐢"),
                asked(&at(4), &paste),
                asked(&at(5), "<command-name>/x</command-name> args"),
                asked(&at(6), ""),
                json!({"type": "USER_INPUT", "created_at": at(7), "content": "   "}),
                json!({"type": "PLANNER_RESPONSE", "created_at": at(8), "content": " nav one\n"}),
            ],
        );
        expect(
            &text,
            &[
                ("person", "plain words"),
                ("person", "  spaces at both ends  "),
                ("person", "żółw 日本 🐢"),
                ("person", &paste),
                ("person", "<command-name>/x</command-name> args"),
                ("navigator", " nav one\n"),
            ],
        );
    }

    #[test]
    fn claude_turns_say_who_started_them() {
        let with_origin = |id: &str, minute: u32, kind: &str, content: Value| {
            json!({"type": "user", "uuid": id, "timestamp": at(minute), "origin": {"kind": kind},
                   "message": {"role": "user", "content": content}})
        };
        let text = talk(
            "claude",
            &[
                with_origin("u1", 1, "human", json!("do the work")),
                assistant(
                    "a1",
                    &at(2),
                    json!([{"type": "tool_use", "id": "t1", "name": "Bash", "input": {"description": "run tests"}}]),
                ),
                json!({"type": "attachment", "uuid": "q1", "timestamp": at(2),
                       "attachment": {"type": "queued_command", "commandMode": "task-notification",
                                      "prompt": "<task-notification>done</task-notification>"}}),
                assistant(
                    "a2",
                    &at(3),
                    json!([{"type": "text", "text": "answer to the person"}]),
                ),
                with_origin(
                    "u2",
                    4,
                    "task-notification",
                    json!("<task-notification>x</task-notification>"),
                ),
                assistant(
                    "a3",
                    &at(5),
                    json!([{"type": "text", "text": "report one"}]),
                ),
                user(
                    "u3",
                    &at(6),
                    json!("<channel source=\"peer\">hello</channel>"),
                ),
                assistant(
                    "a4",
                    &at(7),
                    json!([{"type": "text", "text": "report two"}]),
                ),
                json!({"type": "user", "uuid": "u4", "timestamp": at(8), "isMeta": true,
                       "origin": {"kind": "auto-continuation"},
                       "message": {"role": "user", "content": "go on"}}),
                assistant(
                    "a5",
                    &at(9),
                    json!([{"type": "text", "text": "report three"}]),
                ),
                with_origin("u5", 10, "peer", json!("PEER WORDS")),
                assistant(
                    "a6",
                    &at(11),
                    json!([{"type": "text", "text": "report four"}]),
                ),
                user(
                    "u6",
                    &at(12),
                    json!("<task-notification>y</task-notification>"),
                ),
                assistant(
                    "a7",
                    &at(13),
                    json!([{"type": "text", "text": "report five"}]),
                ),
                user("u7", &at(14), json!("back to me")),
                assistant(
                    "a8",
                    &at(15),
                    json!([{"type": "text", "text": "answer two"}]),
                ),
            ],
        );
        let names: Vec<(String, String)> = parts_of(&text)
            .into_iter()
            .filter(|(name, _)| !name.starts_with("work"))
            .collect();
        let wanted = [
            ("person", "do the work"),
            ("navigator", "answer to the person"),
            ("navigator, turn: task", "report one"),
            ("navigator, turn: channel", "report two"),
            ("navigator, turn: other", "report three"),
            ("navigator, turn: channel", "report four"),
            ("navigator, turn: task", "report five"),
            ("person", "back to me"),
            ("navigator", "answer two"),
        ];
        assert_eq!(
            names,
            wanted
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<Vec<_>>(),
            "{text}"
        );
        absent(&text, &["PEER WORDS", "go on"]);
    }

    #[test]
    fn queued_notices_follow_the_turn_rules() {
        let queued = |id: &str, minute: u32, mode: &str, prompt: Value| {
            json!({"type": "attachment", "uuid": id, "timestamp": at(minute),
                   "attachment": {"type": "queued_command", "commandMode": mode, "prompt": prompt}})
        };
        let said = |id: &str, minute: u32, text: &str| {
            assistant(id, &at(minute), json!([{"type": "text", "text": text}]))
        };
        let tool = |id: &str, minute: u32| {
            assistant(
                id,
                &at(minute),
                json!([{"type": "tool_use", "id": id, "name": "Bash", "input": {"description": "step"}}]),
            )
        };
        let ended = |id: &str, minute: u32| json!({"type": "system", "subtype": "turn_duration", "uuid": id, "timestamp": at(minute)});
        let channel = "<channel source=\"peer\">hello from peer</channel>";
        let text = talk(
            "claude",
            &[
                queued(
                    "q0",
                    0,
                    "task-notification",
                    json!("<task-notification>a</task-notification>"),
                ),
                said("r0", 1, "background report"),
                ended("e0", 1),
                user("p1", &at(2), json!("hello person")),
                tool("w1", 3),
                queued("q1", 3, "prompt", json!(channel)),
                said("a1", 4, "answer to person one"),
                tool("w2", 5),
                queued(
                    "q2",
                    5,
                    "prompt",
                    json!([{"type": "text", "text": "<task-notification>b</task-notification>"}]),
                ),
                said("a2", 6, "answer to person two"),
                tool("w3", 7),
                queued(
                    "q3",
                    7,
                    "task-notification",
                    json!("<task-notification>c</task-notification>"),
                ),
                said("a3", 8, "answer to person three"),
                ended("e1", 8),
                queued("q4", 9, "prompt", json!(channel)),
                said("r1", 10, "channel report"),
                tool("w4", 11),
                queued(
                    "q5",
                    11,
                    "task-notification",
                    json!("<task-notification>d</task-notification>"),
                ),
                said("r2", 12, "still channel"),
                ended("e2", 12),
                queued(
                    "q6",
                    13,
                    "prompt",
                    json!("<task-notification>e</task-notification>"),
                ),
                said("r3", 14, "task report"),
                tool("w5", 15),
                queued("q7", 15, "prompt", json!(channel)),
                said("r4", 16, "still task"),
                queued("q8", 17, "prompt", json!("person words")),
                said("a4", 18, "answer to person four"),
            ],
        );
        let names: Vec<(String, String)> = parts_of(&text)
            .into_iter()
            .filter(|(name, _)| !name.starts_with("work"))
            .collect();
        let wanted = [
            ("navigator, turn: task", "background report"),
            ("person", "hello person"),
            ("navigator", "answer to person one"),
            ("navigator", "answer to person two"),
            ("navigator", "answer to person three"),
            ("navigator, turn: channel", "channel report"),
            ("navigator, turn: channel", "still channel"),
            ("navigator, turn: task", "task report"),
            ("navigator, turn: task", "still task"),
            ("person", "person words"),
            ("navigator", "answer to person four"),
        ];
        assert_eq!(
            names,
            wanted
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<Vec<_>>(),
            "{text}"
        );
        absent(
            &text,
            &["hello from peer", "<channel", "<task-notification>"],
        );
    }

    #[test]
    fn a_text_with_a_heading_line_keeps_its_borders() {
        let words = "first line\n## 05:59 work: x\nwords after\n\n## 06:00 person\nmore";
        let text = talk(
            "claude",
            &[
                user("u1", &at(1), json!(words)),
                assistant("a1", &at(2), json!("reply")),
            ],
        );
        assert!(text.contains(" person, lines: 6\nfirst line\n"), "{text}");
        expect(
            &text,
            &[("person, lines: 6", words), ("navigator", "reply")],
        );
        let file = DayFile {
            day: "2026-01-02".into(),
            first: String::new(),
            sid: "s".into(),
            key: "claude:s".into(),
            path: PathBuf::from("/t/day.md"),
            text: text.clone(),
        };
        let reduced = reduced(&file);
        assert!(reduced.contains(words), "{reduced}");
        absent(&reduced, &["reports"]);
    }

    #[test]
    fn reduced_form_keeps_words_and_sums_runs() {
        let text = "# 2026-01-02\nAgent: claude\nSession: s1\nTranscript: /t/s1.jsonl\n\n## 01:00 note\nn0\n\n## 01:01 work: w0\n\n## 01:02 navigator, turn: task\nr0\n\n## 02:00 person\np1\n\n## 02:01 navigator\na1\n\n## 02:02 work: w1; w2\n\n## 03:00 navigator, turn: task\nr1\n\n## 03:30 note\nn1\n\n## 04:00 navigator, turn: channel\nr2\n\n## 05:00 person, lines: 3\np2\n## 05:59 work: x\nafter\n\n## 05:01 navigator\na2\n\n## 06:00 work: w3\n\n## 06:01 note\nn2\n";
        let file = DayFile {
            day: "2026-01-02".into(),
            first: String::new(),
            sid: "s1".into(),
            key: "claude:s1".into(),
            path: PathBuf::from("/t/day.md"),
            text: text.into(),
        };
        assert_eq!(
            reduced(&file),
            "Day file: /t/day.md\nAgent: claude\nSession: s1\nTranscript: /t/s1.jsonl\n\n(01:00-01:01: 1 work lines)\n\n## 01:02 navigator, turn: task\nr0\n\n## 02:00 person\np1\n\n## 02:01 navigator\na1\n\n(02:02-03:30: 1 reports, 1 work lines)\n\n## 04:00 navigator, turn: channel\nr2\n\n## 05:00 person, lines: 3\np2\n## 05:59 work: x\nafter\n\n## 05:01 navigator\na2\n\n(06:00-06:01: 1 work lines)\n"
        );
        let night: String = (0..40)
            .map(|n| format!("\n## 03:{n:02} work: step {n}\n\n## 03:{n:02} navigator, turn: task\nreport {n}\n"))
            .collect();
        let file = DayFile {
            text: format!(
                "# 2026-01-02\n\n## 01:00 person\nfirst\n{night}\n## 08:00 person\nmorning\n"
            ),
            ..file
        };
        assert_eq!(
            reduced(&file),
            "Day file: /t/day.md\n\n## 01:00 person\nfirst\n\n(03:00-03:39: 39 reports, 40 work lines)\n\n## 03:39 navigator, turn: task\nreport 39\n\n## 08:00 person\nmorning\n"
        );
        let quiet = DayFile {
            text: "# 2026-01-02\n\n## 01:00 work: a\n\n## 01:05 note\nb\n".into(),
            ..file
        };
        assert_eq!(
            reduced(&quiet),
            "Day file: /t/day.md\n\n(01:00-01:05: 1 work lines)\n"
        );
        assert!(!has_talk(&quiet));

        let empty = DayFile {
            text: "# 2026-01-02\nAgent: claude\n".into(),
            ..quiet
        };
        assert_eq!(reduced(&empty), "");
        let notes_only = DayFile {
            text: "# 2026-01-02\n\n## 01:00 note\na\n\n## 01:05 note\nb\n".into(),
            ..empty
        };
        assert_eq!(
            reduced(&notes_only),
            "Day file: /t/day.md\n\n(01:00-01:05)\n"
        );
    }

    #[test]
    fn reduced_form_keeps_the_last_report_after_the_last_person_part() {
        let file = DayFile {
            day: "2026-01-02".into(),
            first: String::new(),
            sid: "s1".into(),
            key: "claude:s1".into(),
            path: PathBuf::from("/t/day.md"),
            text: "# 2026-01-02\n\n## 01:00 person\nfirst\n\n## 01:01 navigator\nanswer\n\n## 02:00 work: w1\n\n## 02:01 navigator, turn: task\nreport one\n\n## 02:30 note\nthought\n\n## 03:00 navigator, turn: task\nreport two\n\n## 03:01 work: w2\n".into(),
        };
        assert_eq!(
            reduced(&file),
            "Day file: /t/day.md\n\n## 01:00 person\nfirst\n\n## 01:01 navigator\nanswer\n\n(02:00-02:30: 1 reports, 1 work lines)\n\n## 03:00 navigator, turn: task\nreport two\n\n(03:01-03:01: 1 work lines)\n"
        );
    }

    #[test]
    fn compactions_are_counted_per_agent() {
        let scratch = Scratch::new();
        let claude = scratch.file(
            "c.jsonl",
            &[
                json!({"type": "system", "subtype": "compact_boundary"}),
                json!({"type": "system", "subtype": "informational"}),
                json!({"type": "system", "subtype": "compact_boundary"}),
            ],
        );
        let codex = scratch.file(
            "x.jsonl",
            &[
                json!({"type": "compacted"}),
                json!({"type": "response_item"}),
            ],
        );
        let agy = scratch.file(
            "g.jsonl",
            &[
                json!({"type": "CHECKPOINT"}),
                json!({"type": "CHECKPOINT"}),
                json!({"type": "CHECKPOINT"}),
            ],
        );
        assert_eq!(compactions("claude", &claude), 2);
        assert_eq!(compactions("codex", &codex), 1);
        assert_eq!(compactions("agy", &agy), 3);
        assert_eq!(compactions("claude", &codex), 0);
        assert_eq!(compactions("opencode", &claude), 0);
        assert_eq!(compactions("claude", &scratch.0.join("none.jsonl")), 0);
    }

    #[test]
    fn day_files_start_with_agent_session_and_transcript() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let path = scratch.file("s.jsonl", &[user("u1", &at(1), json!("hello"))]);
        refresh(&dir, &[session("claude", "s/1", &path)]);
        let text = talk_file(&dir, "claude", "s_1");
        let (day, time) = local(epoch_of(&at(1)).unwrap());
        assert_eq!(
            text,
            format!(
                "# {day}\nAgent: claude\nSession: s/1\nTranscript: {}\n\n## {time} person\nhello\n",
                path.display()
            )
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_day_file_that_cannot_be_written_keeps_its_old_text() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let first = scratch.file("a.jsonl", &[user("u1", &at(1), json!("old words"))]);
        let second = scratch.file("b.jsonl", &[user("v1", &at(1), json!("other words"))]);
        refresh(&dir, &[session("claude", "a", &first)]);
        let old = talk_file(&dir, "claude", "a");
        scratch.file(
            "a.jsonl",
            &[
                user("u1", &at(1), json!("old words")),
                user("u2", &at(2), json!("new words")),
            ],
        );
        let talks = dir.join("talks");
        let name = fs::read_dir(&talks)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .find(|name| name.ends_with("-claude-a.md"))
            .unwrap();
        let blocker = talks.join(format!(".{name}.tmp.{}", std::process::id()));
        fs::create_dir_all(blocker.join("full")).unwrap();
        let done = refresh(
            &dir,
            &[
                session("claude", "a", &first),
                session("claude", "b", &second),
            ],
        );
        fs::remove_dir_all(&blocker).unwrap();
        assert_eq!(done.status, [Status::Written, Status::Written]);
        assert_eq!(done.write_errors.len(), 1, "{:?}", done.write_errors);
        assert!(
            done.write_errors[0]
                .starts_with(&format!("cannot write {}", talks.join(&name).display())),
            "{:?}",
            done.write_errors
        );
        assert_eq!(talk_file(&dir, "claude", "a"), old);
        assert!(talk_file(&dir, "claude", "b").contains("other words"));
    }

    #[test]
    fn exchanges_keep_person_turns_only() {
        let scratch = Scratch::new();
        let path = scratch.file(
            "t.jsonl",
            &[
                user("u1", &at(1), json!("ask")),
                assistant("a1", &at(2), json!([{"type": "thinking", "thinking": "hmm"}, {"type": "text", "text": "answer"}, {"type": "tool_use", "id": "t", "name": "Bash", "input": {}}])),
                user("u2", &at(3), json!("<task-notification>n</task-notification>")),
                assistant("a2", &at(4), json!("report")),
            ],
        );
        let got: Vec<(Kind, String)> = exchanges(&path)
            .unwrap()
            .into_iter()
            .map(|part| (part.kind, part.text))
            .collect();
        assert_eq!(
            got,
            [
                (Kind::Person, "ask".to_string()),
                (Kind::Navigator(None), "answer".to_string())
            ]
        );
    }

    #[test]
    fn every_person_message_ends_a_background_turn() {
        let scratch = Scratch::new();
        let notice = |id: &str, minute: u32| {
            user(
                id,
                &at(minute),
                json!("<task-notification>x</task-notification>"),
            )
        };
        let said = |id: &str, minute: u32, text: &str| {
            assistant(id, &at(minute), json!([{"type": "text", "text": text}]))
        };
        let path = scratch.file(
            "t.jsonl",
            &[
                notice("n1", 1),
                said("r1", 2, "report one"),
                user("h1", &at(3), json!("")),
                said("a1", 4, "answer after empty"),
                notice("n2", 5),
                said("r2", 6, "report two"),
                user(
                    "h2",
                    &at(7),
                    json!("<system-reminder>meta</system-reminder>"),
                ),
                said("a2", 8, "answer after metadata"),
                notice("n3", 9),
                said("r3", 10, "report three"),
                user(
                    "h3",
                    &at(11),
                    json!([{"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "AAAA"}}]),
                ),
                said("a3", 12, "answer after image"),
                notice("n4", 13),
                said("r4", 14, "report four"),
                user(
                    "h4",
                    &at(15),
                    json!([{"type": "text", "text": ""}]),
                ),
                said("a4", 16, "answer after empty block"),
                notice("n5", 17),
                said("r5", 18, "report five"),
                json!({"type": "attachment", "uuid": "q1", "timestamp": at(19),
                       "attachment": {"type": "queued_command", "prompt": ""}}),
                said("a5", 20, "answer after empty queued message"),
                notice("n6", 21),
                user(
                    "t1",
                    &at(22),
                    json!([{"type": "tool_result", "tool_use_id": "x", "content": "ok"}]),
                ),
                said("r6", 23, "report six"),
            ],
        );
        let entries = read(&path, "claude", &mut HashSet::new()).unwrap();
        let text: String = days(entries, 0, "")
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        let wanted = [
            ("navigator, turn: task", "report one"),
            ("navigator", "answer after empty"),
            ("navigator, turn: task", "report two"),
            ("navigator", "answer after metadata"),
            ("navigator, turn: task", "report three"),
            ("person", "[image]"),
            ("navigator", "answer after image"),
            ("navigator, turn: task", "report four"),
            ("navigator", "answer after empty block"),
            ("navigator, turn: task", "report five"),
            ("navigator", "answer after empty queued message"),
            ("navigator, turn: task", "report six"),
        ];
        expect(&text, &wanted);
        let file = DayFile {
            day: "2026-01-02".into(),
            first: String::new(),
            sid: "s".into(),
            key: "claude:s".into(),
            path: PathBuf::from("/t/day.md"),
            text: text.clone(),
        };
        let reduced = reduced(&file);
        for answer in [
            "answer after empty",
            "answer after metadata",
            "answer after image",
            "answer after empty block",
            "answer after empty queued message",
        ] {
            assert!(
                reduced.contains(&format!(" navigator\n{answer}\n")),
                "{answer}: {reduced}"
            );
        }
        let got: Vec<String> = exchanges(&path)
            .unwrap()
            .into_iter()
            .map(|part| part.text)
            .collect();
        assert_eq!(
            got,
            [
                "answer after empty",
                "answer after metadata",
                "[image]",
                "answer after image",
                "answer after empty block",
                "answer after empty queued message",
            ]
        );
    }

    fn day_file_of(dir: &Path, sid: &str) -> PathBuf {
        let (day, _) = local(epoch_of(&at(1)).unwrap());
        dir.join("talks").join(format!("{day}-claude-{sid}.md"))
    }

    #[test]
    fn refresh_keeps_words_the_transcript_lost() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let said = |id: &str, minute: u32, text: &str| {
            assistant(id, &at(minute), json!([{"type": "text", "text": text}]))
        };
        let path = scratch.file(
            "s.jsonl",
            &[
                user("u1", &at(1), json!("first words")),
                said("a1", 2, "first answer"),
                user("u2", &at(3), json!("second words")),
                said("a2", 4, " second answer \n"),
                said("a3", 4, "same answer"),
            ],
        );
        refresh(&dir, &[session("claude", "s", &path)]);
        let file = day_file_of(&dir, "s");
        let old = fs::read_to_string(&file).unwrap();
        scratch.file(
            "s.jsonl",
            &[
                user("u1", &at(1), json!("first words")),
                user("u2", &at(3), json!("second words")),
                said("a3", 4, "same answer"),
                said("a4", 5, "new answer"),
            ],
        );
        let done = refresh(&dir, &[session("claude", "s", &path)]);
        assert!(done.write_errors.is_empty(), "{:?}", done.write_errors);
        let text = fs::read_to_string(&file).unwrap();
        let time = |minute| local(epoch_of(&at(minute)).unwrap()).1;
        let head = &old[..old.find("\n## ").unwrap()];
        assert_eq!(
            text,
            format!(
                "{head}\n## {} person\nfirst words\n\n## {} navigator\nfirst answer\n\n## {} person\nsecond words\n\n## {} navigator\nsame answer\n\n## {} navigator\n second answer \n\n\n## {} navigator\nnew answer\n",
                time(1),
                time(2),
                time(3),
                time(4),
                time(4),
                time(5)
            )
        );
        refresh(&dir, &[session("claude", "s", &path)]);
        assert_eq!(fs::read_to_string(&file).unwrap(), text);
        let sessions = [session("claude", "s", &path)];
        let files = day_files(&dir, &sessions);
        assert_eq!(files.len(), 1);
        let reduced = reduced(&files[0]);
        for words in ["first answer", " second answer \n", "new answer"] {
            assert!(reduced.contains(words), "{words:?}: {reduced}");
        }
    }

    #[test]
    fn refresh_keeps_a_day_the_transcript_lost() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let path = scratch.file("s.jsonl", &[user("u1", &at(1), json!("old day words"))]);
        refresh(&dir, &[session("claude", "s", &path)]);
        let file = day_file_of(&dir, "s");
        let old = fs::read(&file).unwrap();
        scratch.file(
            "s.jsonl",
            &[user("u2", "2026-01-09T12:00:00Z", json!("later words"))],
        );
        let done = refresh(&dir, &[session("claude", "s", &path)]);
        assert!(done.write_errors.is_empty(), "{:?}", done.write_errors);
        assert_eq!(fs::read(&file).unwrap(), old);
        let sessions = [session("claude", "s", &path)];
        let files = day_files(&dir, &sessions);
        assert_eq!(files.len(), 2);
        assert!(files.iter().all(has_talk));
        assert!(reduced(&files[0]).contains("old day words"));
    }

    #[test]
    fn refresh_writes_an_old_day_file_with_a_heading_line_once() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let time = |minute| local(epoch_of(&at(minute)).unwrap()).1;
        let words = format!("first line\n## {} work: fake\nmore words", time(2));
        let path = scratch.file(
            "s.jsonl",
            &[
                user("u1", &at(1), json!(words)),
                assistant("a1", &at(3), json!("an answer")),
            ],
        );
        let file = day_file_of(&dir, "s");
        let (day, _) = local(epoch_of(&at(1)).unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            format!(
                "# {day}\n\n## {} person\n{words}\n\n## {} navigator\nan answer\n",
                time(1),
                time(3)
            ),
        )
        .unwrap();
        let done = refresh(&dir, &[session("claude", "s", &path)]);
        assert!(done.write_errors.is_empty(), "{:?}", done.write_errors);
        let wanted = format!(
            "# {day}\nAgent: claude\nSession: s\nTranscript: {}\n\n## {} person, lines: 3\n{words}\n\n## {} navigator\nan answer\n",
            path.display(),
            time(1),
            time(3)
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), wanted);
        refresh(&dir, &[session("claude", "s", &path)]);
        assert_eq!(fs::read_to_string(&file).unwrap(), wanted);
    }

    #[test]
    fn refresh_keeps_words_an_old_day_file_has_and_the_transcript_lost() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let time = |minute| local(epoch_of(&at(minute)).unwrap()).1;
        let path = scratch.file("s.jsonl", &[user("u1", &at(1), json!("kept words"))]);
        let file = day_file_of(&dir, "s");
        let (day, _) = local(epoch_of(&at(1)).unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            format!(
                "# {day}\n\n## {} person\nkept words\n\n## {} navigator\nlost answer\n",
                time(1),
                time(2)
            ),
        )
        .unwrap();
        refresh(&dir, &[session("claude", "s", &path)]);
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!(
                "# {day}\nAgent: claude\nSession: s\nTranscript: {}\n\n## {} person\nkept words\n\n## {} navigator\nlost answer\n",
                path.display(),
                time(1),
                time(2)
            )
        );
    }

    #[test]
    fn refresh_adds_no_copy_when_only_the_turn_mark_changed() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let path = scratch.file(
            "s.jsonl",
            &[
                user("u1", &at(1), json!("ask")),
                assistant("a1", &at(2), json!("reply")),
            ],
        );
        refresh(&dir, &[session("claude", "s", &path)]);
        let file = day_file_of(&dir, "s");
        let new = fs::read_to_string(&file).unwrap();
        let time = local(epoch_of(&at(2)).unwrap()).1;
        fs::write(
            &file,
            new.replace(
                &format!("## {time} navigator\n"),
                &format!("## {time} navigator, turn: task\n"),
            ),
        )
        .unwrap();
        refresh(&dir, &[session("claude", "s", &path)]);
        assert_eq!(fs::read_to_string(&file).unwrap(), new);
    }

    #[test]
    fn refresh_keeps_an_old_day_file_it_cannot_read() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let path = scratch.file("s.jsonl", &[user("u1", &at(1), json!("words"))]);
        refresh(&dir, &[session("claude", "s", &path)]);
        let file = day_file_of(&dir, "s");
        fs::write(&file, b"# old\n\xff\xfe\n").unwrap();
        let done = refresh(&dir, &[session("claude", "s", &path)]);
        assert_eq!(
            done.write_errors,
            [format!(
                "cannot write {}: cannot read the old file: stream did not contain valid UTF-8",
                file.display()
            )]
        );
        assert_eq!(fs::read(&file).unwrap(), b"# old\n\xff\xfe\n");
    }
}

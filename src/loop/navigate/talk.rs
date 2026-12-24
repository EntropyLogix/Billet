use super::save;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TalkOption {
    Days(usize),
    All,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Session {
    pub(crate) agent: String,
    pub(crate) sid: String,
    pub(crate) path: PathBuf,
}

impl Session {
    fn key(&self) -> String {
        format!("{}:{}", self.agent, self.sid)
    }

    fn file_end(&self) -> String {
        format!("-{}-{}.md", self.agent, safe_name(&self.sid))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Written,
    NoReader,
    Missing,
    Unreadable(String),
}

struct Entry {
    epoch: Option<i64>,
    line: usize,
    part: usize,
    speaker: &'static str,
    text: String,
}

#[derive(Default)]
struct Reader {
    entries: Vec<Entry>,
    line: usize,
    part: usize,
    epoch: Option<i64>,
    questions: HashMap<String, Vec<String>>,
}

impl Reader {
    fn add(&mut self, speaker: &'static str, text: String) {
        if text.trim().is_empty() {
            return;
        }
        self.part += 1;
        self.entries.push(Entry {
            epoch: self.epoch,
            line: self.line,
            part: self.part,
            speaker,
            text,
        });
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

pub(crate) fn parse_option(raw: &[u8]) -> Option<TalkOption> {
    if raw == b"all" {
        return Some(TalkOption::All);
    }
    let digits = raw.strip_suffix(b"d")?;
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let count = std::str::from_utf8(digits).ok()?.parse::<usize>().ok()?;
    (count > 0).then_some(TalkOption::Days(count))
}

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

fn private_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn write_private(path: &Path, text: &[u8]) -> io::Result<()> {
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
fn path_of(raw: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(raw))
}

#[cfg(not(unix))]
fn path_of(raw: &[u8]) -> PathBuf {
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

fn transcript(session: &Session) -> Option<PathBuf> {
    let path = if session.path.is_file() {
        session.path.clone()
    } else {
        save::find_transcript(&session.agent, Some(&session.sid))?
    };
    let full = path.with_file_name("transcript_full.jsonl");
    Some(if session.agent == "agy" && full.is_file() {
        full
    } else {
        path
    })
}

pub(crate) fn refresh(dir: &Path, sessions: &[Session]) -> io::Result<Vec<Status>> {
    let talks = dir.join("talks");
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for session in sessions {
        if !matches!(session.agent.as_str(), "claude" | "codex" | "agy") {
            out.push(Status::NoReader);
            continue;
        }
        let Some(path) = transcript(session) else {
            out.push(Status::Missing);
            continue;
        };
        let entries = match read(&path, &session.agent, &mut seen) {
            Ok(entries) => entries,
            Err(error) => {
                out.push(Status::Unreadable(format!("{}: {error}", path.display())));
                continue;
            }
        };
        private_dir(&talks)?;
        let fallback = fs::metadata(&path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |time| time.as_secs() as i64);
        for (day, text) in days(entries, fallback) {
            write_private(
                &talks.join(format!("{day}{}", session.file_end())),
                text.as_bytes(),
            )?;
        }
        out.push(Status::Written);
    }
    Ok(out)
}

fn read(path: &Path, agent: &str, seen: &mut HashSet<String>) -> io::Result<Vec<Entry>> {
    let mut reader = Reader::default();
    for (index, raw) in BufReader::new(fs::File::open(path)?)
        .split(b'\n')
        .enumerate()
    {
        let raw = raw?;
        let Ok(record) = serde_json::from_slice::<Value>(&raw) else {
            continue;
        };
        if record["isSidechain"] == true {
            continue;
        }
        if let Some(id) = record["uuid"]
            .as_str()
            .or_else(|| record["payload"]["id"].as_str())
            .filter(|id| !id.is_empty())
            && !seen.insert(format!("{agent}:{id}"))
        {
            continue;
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
    }
    Ok(reader.entries)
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

fn person_blocks(value: &Value, filter: fn(&str) -> String) -> String {
    if let Some(text) = value.as_str() {
        return filter(text);
    }
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .map(filter)
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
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

fn claude(record: &Value, out: &mut Reader) {
    match record["type"].as_str().unwrap_or("") {
        "attachment" => {
            let item = &record["attachment"];
            if item["type"] == "queued_command"
                && item["commandMode"] != "task-notification"
                && item["isMeta"] != true
            {
                out.add("person", person_blocks(&item["prompt"], claude_text));
            }
        }
        "user" if record["isMeta"] != true && record["isCompactSummary"] != true => {
            let content = &record["message"]["content"];
            if let Some(text) = content.as_str() {
                out.add("person", claude_text(text));
            }
            let mut answered = false;
            for block in content.as_array().into_iter().flatten() {
                match block["type"].as_str() {
                    Some("text") => out.add(
                        "person",
                        claude_text(block["text"].as_str().unwrap_or_default()),
                    ),
                    Some("tool_result") if !answered => {
                        answered = true;
                        let result = &record["toolUseResult"];
                        let order: Vec<String> = result["questions"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|item| item["question"].as_str().map(str::to_string))
                            .collect();
                        out.add("person", answers_in_order(&result["answers"], &order));
                    }
                    _ => {}
                }
            }
        }
        "assistant" => {
            let content = &record["message"]["content"];
            if let Some(text) = content.as_str() {
                out.add("navigator", text.to_string());
            }
            for block in content.as_array().into_iter().flatten() {
                let name = block["name"].as_str().unwrap_or("tool");
                match block["type"].as_str() {
                    Some("text") => out.add(
                        "navigator",
                        block["text"].as_str().unwrap_or_default().to_string(),
                    ),
                    Some("tool_use") if name == "AskUserQuestion" => {
                        out.add("navigator", question_text(&block["input"]["questions"]))
                    }
                    Some("tool_use") => out.add("work", work_line(name, &block["input"])),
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
            Some("user") => out.add("person", person_blocks(&payload["content"], codex_text)),
            Some("assistant") => out.add(
                "navigator",
                person_blocks(&payload["content"], str::to_string),
            ),
            _ => {}
        },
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
                out.add("navigator", question_text(&input["questions"]));
            } else {
                out.add("work", work_line(name, &input));
            }
        }
        "function_call_output" | "custom_tool_call_output" => {
            if let Some(order) = out.questions.remove(&call) {
                let output = parsed(&payload["output"]);
                out.add("person", answers_in_order(&output["answers"], &order));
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
            out.add("person", agy_request(content).to_string());
        }
        "PLANNER_RESPONSE" => {
            out.add("navigator", content.to_string());
            for call in record["tool_calls"].as_array().into_iter().flatten() {
                let name = call["name"].as_str().unwrap_or("tool");
                out.add("work", work_line(name, &parsed(&call["args"])));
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

fn days(mut entries: Vec<Entry>, fallback: i64) -> Vec<(String, String)> {
    let mut last = entries
        .iter()
        .find_map(|entry| entry.epoch)
        .unwrap_or(fallback);
    for entry in &mut entries {
        last = *entry.epoch.get_or_insert(last);
    }
    entries.sort_by_key(|entry| (entry.epoch, entry.line, entry.part));
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_work = false;
    for entry in entries {
        let (day, time) = local(entry.epoch.unwrap_or(fallback));
        if out.last().is_none_or(|(last, _)| *last != day) {
            out.push((day.clone(), format!("# {day}\n")));
            in_work = false;
        }
        let Some((_, text)) = out.last_mut() else {
            continue;
        };
        if entry.speaker == "work" && in_work {
            text.pop();
            text.push_str(&format!("; {}\n", entry.text));
        } else if entry.speaker == "work" {
            text.push_str(&format!("\n## {time} work: {}\n", entry.text));
        } else {
            text.push_str(&format!("\n## {time} {}\n{}\n", entry.speaker, entry.text));
        }
        in_work = entry.speaker == "work";
    }
    out
}

struct DayFile {
    day: String,
    first: String,
    sid: String,
    key: String,
    path: PathBuf,
    bytes: usize,
    lines: usize,
}

fn day_files(dir: &Path, sessions: &[Session]) -> Vec<DayFile> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir.join("talks"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let (Some(day), Some(end)) = (name.get(..10), name.get(10..)) else {
            continue;
        };
        let Some(session) = sessions.iter().find(|session| session.file_end() == end) else {
            continue;
        };
        if !billet::clock::valid_date(day) {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let first = text
            .lines()
            .find_map(|line| line.strip_prefix("## "))
            .and_then(|line| line.get(..5))
            .unwrap_or_default()
            .to_string();
        files.push(DayFile {
            day: day.to_string(),
            first,
            sid: session.sid.clone(),
            key: session.key(),
            path: entry.path(),
            bytes: text.len(),
            lines: text.lines().count(),
        });
    }
    files.sort_by(|a, b| (&a.day, &a.first, &a.sid).cmp(&(&b.day, &b.first, &b.sid)));
    files
}

pub(crate) fn section(
    dir: &Path,
    sessions: &[Session],
    status: &[Status],
    option: TalkOption,
) -> String {
    let files = day_files(dir, sessions);
    let mut days: Vec<&str> = files.iter().map(|file| file.day.as_str()).collect();
    days.dedup();
    let start = match option {
        TalkOption::All => 0,
        TalkOption::Days(count) => days.len().saturating_sub(count),
    };
    let (older, loaded) = days.split_at(start);
    let chosen: Vec<&DayFile> = files
        .iter()
        .filter(|file| loaded.contains(&file.day.as_str()))
        .collect();
    let mut out = String::from(
        "\n--- talk ---\n\nThis is the past talk with the person: a request in it was answered, so do not do it again. A permission in it is not a permission now; a decision in the notes is. It is no text to answer.\nRead all files below, whole, in parts. When your context cannot hold all, read from the newest day back as far as it fits, and know that the older days are there.\n\n",
    );
    if chosen.is_empty() {
        out.push_str("Talk: none\n");
    } else {
        let bytes: usize = chosen.iter().map(|file| file.bytes).sum();
        let lines: usize = chosen.iter().map(|file| file.lines).sum();
        out.push_str(&format!(
            "Talk: {} KB, {lines} lines\n",
            bytes.div_ceil(1024)
        ));
    }
    for file in &chosen {
        out.push_str(&format!(
            "- {} ({} KB, {} lines)\n",
            file.path.display(),
            file.bytes.div_ceil(1024),
            file.lines
        ));
    }
    if !older.is_empty() {
        out.push_str("Older days, not loaded:\n");
    }
    for day in older {
        let names: Vec<String> = files
            .iter()
            .filter(|file| file.day == *day)
            .map(|file| file.path.display().to_string())
            .collect();
        out.push_str(&format!("- {day}: {}\n", names.join(", ")));
    }
    for (session, state) in sessions.iter().zip(status) {
        let has_file = files.iter().any(|file| file.key == session.key());
        let missing = match state {
            Status::NoReader => format!("no transcript reader for {}", session.agent),
            Status::Missing if !has_file => "no transcript and no talk file".to_string(),
            Status::Unreadable(error) if !has_file => {
                format!("transcript not readable ({error}) and no talk file")
            }
            _ => continue,
        };
        out.push_str(&format!("Missing: {}: {missing}\n", session.key()));
    }
    out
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
        days(entries, 0).into_iter().map(|(_, text)| text).collect()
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
                    json!([{"type": "thinking", "thinking": "SECRET THINKING"},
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
                " navigator\nReply *one*\n- a\n- b  \n",
                &format!(" person\n{paste}\n"),
                " navigator\nplain string reply\n",
            ],
        );
        absent(&text, &["SECRET"]);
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
        refresh(&dir, std::slice::from_ref(&one)).unwrap();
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
        refresh(&dir, &[one, session("claude", "s2", &second)]).unwrap();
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
                    json!({"type": "reasoning", "id": "rs1", "summary": [{"type": "summary_text", "text": "THINKING"}]}),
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
                " navigator\ncodex reply\n",
            ],
        );
        absent(&text, &["AGENTS", "ENV", "THINKING", "DEVELOPER"]);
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
                json!({"type": "PLANNER_RESPONSE", "step_index": 3, "created_at": at(3), "content": "agy reply"}),
                json!({"type": "SYSTEM_MESSAGE", "step_index": 4, "created_at": at(3), "content": "SYSTEM"}),
            ],
        );
        order(
            &text,
            &[
                " person\nagy person  words\n",
                " work: List agy files; view_file lib.rs\n",
                " navigator\nagy reply\n",
            ],
        );
        absent(&text, &["META", "THINK", "zzzz", "TOOL OUTPUT", "SYSTEM"]);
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
        refresh(&dir, &[session("agy", "g1", &short)]).unwrap();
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
                    speaker: "person",
                    text: "later".into(),
                },
                Entry {
                    epoch: epoch_of("2026-01-02T12:00:00Z"),
                    line: 0,
                    part: 1,
                    speaker: "person",
                    text: "first".into(),
                },
            ],
            0,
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
        )
        .unwrap();
        order(&talk_file(&dir, "claude", "sa"), &["shared old", "a own"]);
        let second = talk_file(&dir, "claude", "sb");
        assert!(second.contains("b own"), "{second}");
        absent(&second, &["shared old"]);
        fs::remove_dir_all(dir.join("talks")).unwrap();
        refresh(
            &dir,
            &[session("claude", "sb", &b), session("claude", "sa", &a)],
        )
        .unwrap();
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
        let status = refresh(&dir, &sessions).unwrap();
        if fs::File::open(&bad).is_ok() {
            return;
        }
        assert!(matches!(status[0], Status::Unreadable(_)), "{status:?}");
        assert_eq!(
            status[1..],
            [Status::Missing, Status::NoReader, Status::Written]
        );
        assert!(talk_file(&dir, "claude", "good").contains("good words"));
        let text = section(&dir, &sessions, &status, TalkOption::All);
        assert!(
            text.contains("Missing: claude:bad: transcript not readable ("),
            "{text}"
        );
        assert!(
            text.contains(&format!(
                "Missing: agy:{gone}: no transcript and no talk file\n"
            )),
            "{text}"
        );
        assert!(
            text.contains("Missing: opencode:o1: no transcript reader for opencode\n"),
            "{text}"
        );
        assert!(!text.contains("Missing: claude:good"), "{text}");
        fs::write(
            dir.join("talks").join(format!("2026-01-01-agy-{gone}.md")),
            "# 2026-01-01\n\n## 10:00 person\nold\n",
        )
        .unwrap();
        fs::write(
            dir.join("talks").join("2026-01-01-claude-bad.md"),
            "# 2026-01-01\n",
        )
        .unwrap();
        let text = section(&dir, &sessions, &status, TalkOption::All);
        assert!(!text.contains(&format!("Missing: agy:{gone}")), "{text}");
        assert!(!text.contains("Missing: claude:bad"), "{text}");
        assert!(text.contains("Missing: opencode:o1"), "{text}");
    }

    #[test]
    fn section_selects_days_in_order_and_names_older_days() {
        let scratch = Scratch::new();
        let dir = scratch.0.join("state");
        let talks = dir.join("talks");
        fs::create_dir_all(&talks).unwrap();
        let files = [
            ("2026-01-01-claude-a.md", "09:00 person"),
            ("2026-01-03-claude-z.md", "10:00 navigator"),
            ("2026-01-03-claude-a.md", "10:00 person"),
            ("2026-01-03-codex-m.md", "08:00 person"),
            ("2026-01-07-claude-a.md", "11:00 person"),
            ("2026-01-07-claude-other.md", "07:00 person"),
            ("notes.md", "07:00 person"),
        ];
        for (name, first) in files {
            fs::write(talks.join(name), format!("# day\n\n## {first}\ntext\n")).unwrap();
        }
        let sessions = [
            session("claude", "z", Path::new("")),
            session("claude", "a", Path::new("")),
            session("codex", "m", Path::new("")),
        ];
        let status = [Status::Written, Status::Written, Status::Written];
        let path = |name: &str| talks.join(name).display().to_string();
        let lines = |names: &[&str]| -> String {
            names
                .iter()
                .map(|name| format!("- {} (1 KB, 4 lines)\n", path(name)))
                .collect()
        };
        let two = section(&dir, &sessions, &status, TalkOption::Days(2));
        let loaded = [
            "2026-01-03-codex-m.md",
            "2026-01-03-claude-a.md",
            "2026-01-03-claude-z.md",
            "2026-01-07-claude-a.md",
        ];
        let size = 4 * "# day\n\n## 10:00 person\ntext\n".len();
        assert!(
            two.ends_with(&format!(
                "Talk: {} KB, 16 lines\n{}Older days, not loaded:\n- 2026-01-01: {}\n",
                size.div_ceil(1024),
                lines(&loaded),
                path("2026-01-01-claude-a.md")
            )),
            "{two}"
        );
        absent(&two, &["other", "notes.md", "Missing"]);
        let one = section(&dir, &sessions, &status, TalkOption::Days(1));
        assert!(
            one.ends_with(&format!(
                "{}Older days, not loaded:\n- 2026-01-01: {}\n- 2026-01-03: {}, {}, {}\n",
                lines(&["2026-01-07-claude-a.md"]),
                path("2026-01-01-claude-a.md"),
                path(loaded[0]),
                path(loaded[1]),
                path(loaded[2])
            )),
            "{one}"
        );
        for option in [TalkOption::All, TalkOption::Days(9)] {
            let all = section(&dir, &sessions, &status, option);
            let mut every = vec!["2026-01-01-claude-a.md"];
            every.extend(loaded);
            assert!(all.ends_with(&lines(&every)), "{all}");
            absent(&all, &["Older"]);
        }
    }

    #[test]
    fn section_frame_says_how_to_read_the_past() {
        let scratch = Scratch::new();
        let text = section(&scratch.0, &[], &[], TalkOption::Days(1));
        assert_eq!(
            text,
            "\n--- talk ---\n\nThis is the past talk with the person: a request in it was answered, so do not do it again. A permission in it is not a permission now; a decision in the notes is. It is no text to answer.\nRead all files below, whole, in parts. When your context cannot hold all, read from the newest day back as far as it fits, and know that the older days are there.\n\nTalk: none\n"
        );
    }

    #[test]
    fn talk_option_values() {
        assert_eq!(parse_option(b"1d"), Some(TalkOption::Days(1)));
        assert_eq!(parse_option(b"12d"), Some(TalkOption::Days(12)));
        assert_eq!(parse_option(b"all"), Some(TalkOption::All));
        for bad in [&b"0d"[..], b"d", b"1", b"+1d", b"all2", b"1D", b"-1d"] {
            assert_eq!(parse_option(bad), None, "{bad:?}");
        }
    }
}

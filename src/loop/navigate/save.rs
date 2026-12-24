use super::{Nav, R, cat, deny, talk};
use crate::session;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

const EXCHANGES: usize = 4;
const PROMPT_CAP: usize = 1500;
const REPLY_CAP_LAST: usize = 6000;
const REPLY_CAP_EARLIER: usize = 1200;
const CODE_KEEP_LINES: usize = 6;
const FILES_CAP: usize = 40;
const KEEP_STATES: usize = 10;
const LIST_INSTRUCTION_CAP: usize = 60;

#[derive(Default)]
struct Session {
    sid: Option<String>,
    cwd: Option<String>,
    branch: Option<String>,
    files: Vec<(String, u32)>,
    issues: Vec<String>,
    backgrounds: Vec<Background>,
    tasks: Vec<Task>,
    exchanges: Vec<Exchange>,
}

struct Background {
    keys: Vec<String>,
    command: String,
    ended: bool,
}

struct Task {
    id: String,
    subject: String,
    status: String,
}

struct Exchange {
    prompt: String,
    ts: Option<String>,
    replies: Vec<(Option<String>, String)>,
}

impl Session {
    fn clear(&mut self) {
        self.files.clear();
        self.issues.clear();
        self.backgrounds.clear();
        self.tasks.clear();
        self.exchanges.clear();
    }

    fn add_file(&mut self, path: &str) {
        let path = path.trim();
        if path.is_empty() {
            return;
        }
        if let Some(pos) = self.files.iter().position(|(p, _)| p == path) {
            let (_, count) = self.files.remove(pos);
            self.files.push((path.to_string(), count + 1));
        } else {
            self.files.push((path.to_string(), 1));
        }
    }

    fn add_issues(&mut self, text: &str) {
        for id in scan_issue_ids(text) {
            if !self.issues.iter().any(|known| known == &id) {
                self.issues.push(id);
            }
        }
    }

    fn add_exchange(&mut self, prompt: &str, ts: Option<String>) {
        let prompt = prompt.trim();
        if prompt.is_empty() {
            return;
        }
        self.exchanges.push(Exchange {
            prompt: prompt.to_string(),
            ts,
            replies: Vec::new(),
        });
    }

    fn add_reply(&mut self, mid: Option<&str>, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let Some(exchange) = self.exchanges.last_mut() else {
            return;
        };
        if let Some(mid) = mid.filter(|mid| !mid.is_empty()) {
            if let Some((last_mid, last_text)) = exchange.replies.last_mut()
                && last_mid.as_deref() == Some(mid)
            {
                *last_text = text.to_string();
                return;
            }
            exchange
                .replies
                .push((Some(mid.to_string()), text.to_string()));
        } else {
            exchange.replies.push((None, text.to_string()));
        }
    }

    fn start_background(&mut self, keys: &[String], command: &str) {
        let command = command.trim();
        if command.is_empty() || keys.is_empty() {
            return;
        }
        for bg in &self.backgrounds {
            if bg.keys.iter().any(|key| keys.contains(key)) {
                return;
            }
        }
        self.backgrounds.push(Background {
            keys: keys.to_vec(),
            command: command.to_string(),
            ended: false,
        });
    }

    fn add_background_key(&mut self, existing: &str, key: &str) {
        if key.is_empty() {
            return;
        }
        if let Some(bg) = self
            .backgrounds
            .iter_mut()
            .find(|bg| bg.keys.iter().any(|k| k == existing))
            && !bg.keys.iter().any(|k| k == key)
        {
            bg.keys.push(key.to_string());
        }
    }

    fn end_background(&mut self, keys: &[&str]) {
        if keys.is_empty() {
            return;
        }
        for bg in &mut self.backgrounds {
            if bg
                .keys
                .iter()
                .any(|key| keys.iter().any(|other| !other.is_empty() && key == other))
            {
                bg.ended = true;
            }
        }
    }

    fn active_backgrounds(&self) -> Vec<&Background> {
        self.backgrounds.iter().filter(|bg| !bg.ended).collect()
    }

    fn set_plan(&mut self, tasks: Vec<Task>) {
        self.tasks = tasks;
    }

    fn task_by_id(&mut self, id: &str) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|task| task.id == id)
    }
}

fn extract_tag<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let rest = &text[start..];
    let end = rest.find(close)?;
    Some(&rest[..end])
}

fn slash_command(text: &str) -> Option<String> {
    let name = extract_tag(text, "<command-name>", "</command-name>")?;
    let name = name.trim().trim_start_matches('/');
    if name.is_empty() {
        return None;
    }
    let args = extract_tag(text, "<command-args>", "</command-args>")
        .unwrap_or_default()
        .trim();
    if args.is_empty() {
        Some(format!("/{name}"))
    } else {
        Some(format!("/{name} {args}"))
    }
}

fn apply_notifications(text: &str, data: &mut Session) {
    const OPEN: &str = "<task-notification>";
    const CLOSE: &str = "</task-notification>";
    if !text.contains(OPEN) {
        return;
    }
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start..];
        let (block, next) = match after.find(CLOSE) {
            Some(end) => (&after[..end], &after[end + CLOSE.len()..]),
            None => (after, ""),
        };
        let status = extract_tag(block, "<status>", "</status>")
            .map(|status| status.trim().to_ascii_lowercase());
        let done = status
            .as_deref()
            .is_none_or(|status| status != "running" && status != "in_progress");
        if done {
            let keys: Vec<&str> = [
                extract_tag(block, "<tool-use-id>", "</tool-use-id>"),
                extract_tag(block, "<task-id>", "</task-id>"),
            ]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .collect();
            data.end_background(&keys);
        }
        if next.is_empty() {
            break;
        }
        rest = next;
    }
}

fn scan_issue_ids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_uppercase() || (i > 0 && ident(bytes[i - 1])) {
            i += 1;
            continue;
        }
        let start = i;
        let mut letters = 0;
        while i < bytes.len() && bytes[i].is_ascii_uppercase() && letters < 8 {
            i += 1;
            letters += 1;
        }
        if i < bytes.len() && bytes[i].is_ascii_uppercase() {
            while i < bytes.len() && ident(bytes[i]) {
                i += 1;
            }
            continue;
        }
        if i < bytes.len() && bytes[i] == b'-' {
            i += 1;
        }
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits_start || bytes[digits_start] == b'0' || (i < bytes.len() && ident(bytes[i]))
        {
            continue;
        }
        let token = &text[start..i];
        if !out.iter().any(|known| known == token) {
            out.push(token.to_string());
        }
    }
    out
}

fn is_injected(text: &str) -> bool {
    let text = text.trim_start();
    text.starts_with('<')
        || text.starts_with("# AGENTS.md instructions")
        || text.starts_with("# AGENTS.md")
}

fn fmt_ts(ts: Option<&str>) -> String {
    let Some(ts) = ts.map(str::trim).filter(|ts| !ts.is_empty()) else {
        return "?".to_string();
    };
    match ts.is_ascii().then(|| talk::epoch_of(ts)).flatten() {
        Some(epoch) => local_stamp(epoch),
        None => ts.to_string(),
    }
}

fn local_stamp(epoch: i64) -> String {
    let (day, time) = talk::local(epoch);
    format!("{day} {time}")
}

fn project_issue_ids(root: &Path) -> Vec<String> {
    let registry = env::var_os("BLT_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() || path.exists())
        .unwrap_or_else(|| root.join(".blt"));
    let prefix = crate::stats::registry_prefix(&registry);
    billet::usable_issue_numbers(&registry)
        .into_iter()
        .map(|number| billet::issue::handle(&prefix, number))
        .collect()
}

fn cap(text: &str, limit: usize) -> String {
    let count = text.chars().count();
    if count <= limit {
        return text.to_string();
    }
    let head = limit * 7 / 10;
    let tail = limit - head;
    let head_text: String = text.chars().take(head).collect();
    let tail_text: String = text.chars().skip(count - tail).collect();
    format!(
        "{}\n[… {} characters omitted …]\n{}",
        head_text.trim_end(),
        count - limit,
        tail_text.trim_start()
    )
}

fn shrink_code(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        out.push(line.to_string());
        if !line.trim_start().starts_with("```") {
            continue;
        }
        let mut body = Vec::new();
        let mut closed = false;
        for next in lines.by_ref() {
            if next.trim_start().starts_with("```") {
                closed = true;
                break;
            }
            body.push(next.to_string());
        }
        if body.len() > CODE_KEEP_LINES {
            out.push(format!("[code block, {} lines omitted]", body.len()));
        } else {
            out.extend(body);
        }
        if closed {
            out.push("```".to_string());
        }
    }
    out.join("\n")
}

fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(value_text)
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(map) => map
            .get("text")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| map.get("content").map(value_text))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn background_id(text: &str) -> Option<String> {
    let pos = text.find("with ID:")?;
    let rest = text[pos + "with ID:".len()..].trim_start();
    let id: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    (!id.is_empty()).then_some(id)
}

fn parse_task_created(text: &str) -> Option<String> {
    let pos = text.find("Task #")?;
    let digits: String = text[pos + "Task #".len()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!digits.is_empty()).then_some(digits)
}

fn parse_claude(path: &Path, data: &mut Session) -> io::Result<()> {
    let file = fs::File::open(path)?;
    let mut tool_names: HashMap<String, String> = HashMap::new();
    let mut task_pending: HashMap<String, String> = HashMap::new();
    let mut next_task = 1u64;
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if !value.is_object() {
            continue;
        }
        let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
        if let Some(cwd) = value.get("cwd").and_then(Value::as_str)
            && !cwd.is_empty()
        {
            data.cwd = Some(cwd.to_string());
        }
        if let Some(branch) = value.get("gitBranch").and_then(Value::as_str)
            && !branch.is_empty()
        {
            data.branch = Some(branch.to_string());
        }
        if data.sid.is_none()
            && let Some(sid) = value.get("sessionId").and_then(Value::as_str)
            && !sid.is_empty()
        {
            data.sid = Some(sid.to_string());
        }
        if kind == "attachment" {
            if let Some(attachment) = value.get("attachment")
                && attachment.get("type").and_then(Value::as_str) == Some("task_reminder")
                && let Some(items) = attachment.get("content").and_then(Value::as_array)
            {
                let tasks = items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| Task {
                        id: item
                            .get("id")
                            .and_then(json_token)
                            .unwrap_or_else(|| (index + 1).to_string()),
                        subject: item
                            .get("subject")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .trim()
                            .to_string(),
                        status: item
                            .get("status")
                            .and_then(Value::as_str)
                            .unwrap_or("pending")
                            .to_string(),
                    })
                    .collect();
                data.set_plan(tasks);
            }
            continue;
        }
        if kind == "queue-operation" {
            if let Some(text) = value.get("content").and_then(Value::as_str) {
                apply_notifications(text, data);
            }
            continue;
        }
        if value.get("isSidechain").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        match kind {
            "user" => parse_claude_user(&value, data, &tool_names, &mut task_pending),
            "assistant" => parse_claude_assistant(
                &value,
                data,
                &mut tool_names,
                &mut task_pending,
                &mut next_task,
            ),
            _ => {}
        }
    }
    Ok(())
}

fn parse_claude_user(
    value: &Value,
    data: &mut Session,
    tool_names: &HashMap<String, String>,
    task_pending: &mut HashMap<String, String>,
) {
    let meta = value.get("isMeta").and_then(Value::as_bool) == Some(true);
    let content = value
        .get("message")
        .and_then(|message| message.get("content"))
        .unwrap_or(&Value::Null);
    let ts = value
        .get("timestamp")
        .and_then(Value::as_str)
        .map(str::to_string);
    match content {
        Value::String(text) => {
            if text.contains("<command-name>/clear</command-name>") {
                data.clear();
                return;
            }
            apply_notifications(text, data);
            if meta {
                return;
            }
            if let Some(command) = slash_command(text) {
                data.add_exchange(&command, ts);
                return;
            }
            if text.trim_start().starts_with('<') {
                return;
            }
            data.add_exchange(text, ts);
        }
        Value::Array(blocks) => {
            let mut parts = Vec::new();
            let mut clear = false;
            for block in blocks {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        let text = block.get("text").and_then(Value::as_str).unwrap_or("");
                        if text.contains("<command-name>/clear</command-name>") {
                            clear = true;
                            continue;
                        }
                        apply_notifications(text, data);
                        if meta {
                            continue;
                        }
                        if let Some(command) = slash_command(text) {
                            parts.push(command);
                        } else if !text.trim_start().starts_with('<') {
                            let text = text.trim();
                            if !text.is_empty() {
                                parts.push(text.to_string());
                            }
                        }
                    }
                    Some("tool_result") if !meta => {
                        claude_tool_result(block, data, tool_names, task_pending);
                    }
                    _ => {}
                }
            }
            if clear {
                data.clear();
                return;
            }
            if !meta && !parts.is_empty() {
                data.add_exchange(&parts.join("\n\n"), ts);
            }
        }
        _ => {}
    }
}

fn claude_tool_result(
    block: &Value,
    data: &mut Session,
    tool_names: &HashMap<String, String>,
    task_pending: &mut HashMap<String, String>,
) {
    let id = block
        .get("tool_use_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let content = block.get("content").unwrap_or(&Value::Null);
    let text = value_text(content);
    apply_notifications(&text, data);
    let tool = tool_names.get(id).map(String::as_str).unwrap_or("");
    if matches!(tool, "Bash" | "bash") {
        if let Some(background) = background_id(&text) {
            data.add_background_key(id, &background);
        }
        let exists = data
            .backgrounds
            .iter()
            .any(|bg| bg.keys.iter().any(|key| key == id));
        if exists && !text.is_empty() {
            let lower = text.to_ascii_lowercase();
            let still_running = lower.contains("running in background")
                || lower.contains("started in background")
                || (lower.contains("background") && lower.contains("id"));
            let finished = [
                "completed",
                "exit code",
                "finished",
                "failed",
                "killed",
                "stopped",
                "done",
            ]
            .iter()
            .any(|word| lower.contains(word));
            if !still_running && finished {
                data.end_background(&[id]);
            }
        }
    }
    if tool == "TaskCreate"
        && let Some(actual) = parse_task_created(&text)
        && let Some(auto) = task_pending.get(id)
        && let Some(task) = data.task_by_id(auto)
    {
        task.id = actual;
    }
}

fn parse_claude_assistant(
    value: &Value,
    data: &mut Session,
    tool_names: &mut HashMap<String, String>,
    task_pending: &mut HashMap<String, String>,
    next_task: &mut u64,
) {
    let mid = value
        .pointer("/message/id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let content = value.pointer("/message/content").unwrap_or(&Value::Null);
    let mut texts = Vec::new();
    match content {
        Value::String(text) => {
            let text = text.trim();
            if !text.is_empty() {
                texts.push(text.to_string());
            }
        }
        Value::Array(blocks) => {
            for block in blocks {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        let text = block.get("text").and_then(Value::as_str).unwrap_or("");
                        let text = text.trim();
                        if !text.is_empty() {
                            texts.push(text.to_string());
                        }
                    }
                    Some("tool_use") => {
                        claude_tool_use(block, data, tool_names, task_pending, next_task)
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    if !texts.is_empty() {
        data.add_reply(mid.as_deref(), &texts.join("\n\n"));
    }
}

fn claude_tool_use(
    block: &Value,
    data: &mut Session,
    tool_names: &mut HashMap<String, String>,
    task_pending: &mut HashMap<String, String>,
    next_task: &mut u64,
) {
    let name = block.get("name").and_then(Value::as_str).unwrap_or("");
    let id = block.get("id").and_then(Value::as_str).unwrap_or("");
    let input = block.get("input").unwrap_or(&Value::Null);
    if !id.is_empty() {
        tool_names.insert(id.to_string(), name.to_string());
    }
    match name {
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
            if let Some(path) = input
                .get("file_path")
                .or_else(|| input.get("notebook_path"))
                .and_then(Value::as_str)
            {
                data.add_file(path);
            }
        }
        "Bash" | "bash" => {
            if let Some(command) = input.get("command").and_then(Value::as_str) {
                data.add_issues(command);
                let background = input
                    .get("run_in_background")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    || input.get("run_in_background").and_then(Value::as_str) == Some("true")
                    || input
                        .get("background")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                if background && !id.is_empty() {
                    data.start_background(&[id.to_string()], command);
                }
            }
        }
        "TaskCreate" => {
            let subject = input
                .get("subject")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let task_id = next_task.to_string();
            *next_task += 1;
            data.tasks.push(Task {
                id: task_id.clone(),
                subject: subject.to_string(),
                status: "pending".to_string(),
            });
            if !id.is_empty() {
                task_pending.insert(id.to_string(), task_id);
            }
        }
        "TaskUpdate" => {
            let task_id = input.get("taskId").and_then(json_token);
            if let Some(task_id) = task_id {
                let status = input
                    .get("status")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                if status.as_deref() == Some("deleted") {
                    data.tasks.retain(|task| task.id != task_id);
                } else if let Some(task) = data.task_by_id(&task_id) {
                    if let Some(status) = status {
                        task.status = status;
                    }
                    if let Some(subject) = input.get("subject").and_then(Value::as_str) {
                        task.subject = subject.trim().to_string();
                    }
                } else if let Some(subject) = input.get("subject").and_then(Value::as_str) {
                    data.tasks.push(Task {
                        id: task_id,
                        subject: subject.trim().to_string(),
                        status: status.unwrap_or_else(|| "pending".to_string()),
                    });
                }
            }
        }
        "TodoWrite" => {
            if let Some(todos) = input.get("todos").and_then(Value::as_array) {
                let tasks = todos
                    .iter()
                    .enumerate()
                    .map(|(index, item)| Task {
                        id: (index + 1).to_string(),
                        subject: item
                            .get("content")
                            .or_else(|| item.get("subject"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .trim()
                            .to_string(),
                        status: item
                            .get("status")
                            .and_then(Value::as_str)
                            .unwrap_or("pending")
                            .to_string(),
                    })
                    .collect();
                data.set_plan(tasks);
            }
        }
        "TaskStop" => {
            if let Some(task_id) = input.get("task_id").and_then(Value::as_str) {
                data.end_background(&[task_id]);
            }
        }
        _ => {}
    }
}

fn json_token(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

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

fn parse_codex(path: &Path, data: &mut Session) -> io::Result<()> {
    let file = fs::File::open(path)?;
    let mut calls: HashMap<String, CodexCall> = HashMap::new();
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if !value.is_object() {
            continue;
        }
        let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
        let ts = value
            .get("timestamp")
            .and_then(Value::as_str)
            .map(str::to_string);
        if kind == "session_meta" {
            let payload = value.get("payload").unwrap_or(&Value::Null);
            if let Some(cwd) = payload.get("cwd").and_then(Value::as_str)
                && !cwd.is_empty()
            {
                data.cwd = Some(cwd.to_string());
            }
            if let Some(branch) = payload
                .get("git")
                .and_then(|git| git.get("branch"))
                .and_then(Value::as_str)
                && !branch.is_empty()
            {
                data.branch = Some(branch.to_string());
            }
            if data.sid.is_none()
                && let Some(sid) = payload
                    .get("session_id")
                    .or_else(|| payload.get("id"))
                    .and_then(Value::as_str)
                && !sid.is_empty()
            {
                data.sid = Some(sid.to_string());
            }
            continue;
        }
        match kind {
            "response_item" => parse_codex_response_item(&value, data, &mut calls, ts),
            "event_msg" => parse_codex_event_msg(&value, data),
            _ => {}
        }
    }
    Ok(())
}

struct AgyCall {
    name: String,
    command: Option<String>,
}

fn unquote_arg(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    if text.len() >= 2
        && text.starts_with('"')
        && text.ends_with('"')
        && let Ok(inner) = serde_json::from_str::<String>(text)
    {
        return Some(inner);
    }
    Some(text.to_string())
}

fn arg_json(value: &Value) -> Option<Value> {
    match value {
        Value::String(_) => serde_json::from_str::<Value>(&unquote_arg(value)?).ok(),
        Value::Array(_) | Value::Object(_) => Some(value.clone()),
        _ => None,
    }
}

fn parse_agy_steps(value: &Value) -> Option<Vec<Task>> {
    let steps = value.as_array()?;
    Some(
        steps
            .iter()
            .enumerate()
            .map(|(index, item)| Task {
                id: (index + 1).to_string(),
                subject: item
                    .get("title")
                    .or_else(|| item.get("subject"))
                    .or_else(|| item.get("step"))
                    .or_else(|| item.get("content"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                status: item
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("pending")
                    .to_string(),
            })
            .collect(),
    )
}

fn parse_agy_call(block: &Value, data: &mut Session) -> AgyCall {
    let name = block.get("name").and_then(Value::as_str).unwrap_or("");
    let input = block
        .get("args")
        .or_else(|| block.get("input"))
        .unwrap_or(&Value::Null);
    let mut command = None;
    match name {
        "run_command" | "shell" => {
            if let Some(line) = input
                .get("CommandLine")
                .or_else(|| input.get("command"))
                .and_then(unquote_arg)
            {
                data.add_issues(&line);
                command = Some(line);
            }
        }
        "edit_file" | "write_file" | "write_to_file" | "replace_file_content" => {
            if let Some(path) = input
                .get("Path")
                .or_else(|| input.get("TargetFile"))
                .and_then(unquote_arg)
            {
                data.add_file(&path);
            }
        }
        "update_steps" => {
            if let Some(tasks) = input
                .get("steps")
                .or_else(|| input.get("plan"))
                .and_then(arg_json)
                .and_then(|value| parse_agy_steps(&value))
            {
                data.set_plan(tasks);
            }
        }
        "manage_task" => {
            if input.get("Action").and_then(unquote_arg).as_deref() == Some("kill")
                && let Some(id) = input.get("TaskId").and_then(unquote_arg)
            {
                data.end_background(&[&id]);
            }
        }
        _ => {}
    }
    AgyCall {
        name: name.to_string(),
        command,
    }
}

fn parse_agy_background_start(text: &str) -> Option<(String, Option<String>)> {
    let marker = "Tool is running as a background task with task id: ";
    let pos = text.find(marker)?;
    let rest = &text[pos + marker.len()..];
    let id = rest.lines().next()?.trim();
    if id.is_empty() {
        return None;
    }
    let description = text
        .find("Task Description: ")
        .map(|at| {
            let rest = &text[at + "Task Description: ".len()..];
            let end = rest
                .find("\nTask logs are available at:")
                .or_else(|| rest.find("\nLog output:"))
                .unwrap_or(rest.len());
            rest[..end].trim().to_string()
        })
        .filter(|text| !text.is_empty());
    Some((id.to_string(), description))
}

fn end_agy_tasks(text: &str, data: &mut Session) {
    let mut rest = text;
    while let Some(pos) = rest.find("Task id \"") {
        let after = &rest[pos + "Task id \"".len()..];
        if let Some(end) = after.find('"') {
            let id = &after[..end];
            let tail = &after[end + 1..];
            if tail.starts_with(" finished")
                || tail.starts_with(" cancelled")
                || tail.starts_with(" stopped")
                || tail.starts_with(" was stopped")
            {
                data.end_background(&[id]);
            }
        }
        rest = after;
    }
    rest = text;
    while let Some(pos) = rest.find("Task \"") {
        let after = &rest[pos + "Task \"".len()..];
        if let Some(end) = after.find('"') {
            let id = &after[..end];
            let tail = after[end + 1..].trim_start().to_ascii_lowercase();
            if tail.starts_with("cancelled")
                || tail.starts_with("canceled")
                || tail.starts_with("stopped")
                || tail.starts_with("was stopped")
                || tail.starts_with("finished")
                || tail.starts_with("killed")
            {
                data.end_background(&[id]);
            }
        }
        rest = after;
    }
    rest = text;
    while let Some(pos) = rest.find("Task: ") {
        let after = &rest[pos + "Task: ".len()..];
        let mut lines = after.lines();
        if let Some(id) = lines.next().map(str::trim).filter(|id| !id.is_empty())
            && let Some(status) = lines
                .find_map(|line| line.strip_prefix("Status: "))
                .map(str::trim)
            && !status.eq_ignore_ascii_case("RUNNING")
        {
            data.end_background(&[id]);
        }
        rest = after;
    }
}

fn apply_agy_output(text: &str, call: Option<&AgyCall>, data: &mut Session) {
    if let Some((id, described)) = parse_agy_background_start(text) {
        let command = call
            .filter(|call| matches!(call.name.as_str(), "run_command" | "shell"))
            .and_then(|call| call.command.clone())
            .filter(|command| !command.trim().is_empty())
            .or(described)
            .unwrap_or_default();
        data.start_background(&[id], &command);
    }
    end_agy_tasks(text, data);
}

fn parse_agy(path: &Path, data: &mut Session) -> io::Result<()> {
    let file = fs::File::open(path)?;
    let mut pending: VecDeque<AgyCall> = VecDeque::new();
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if !value.is_object() {
            continue;
        }
        let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
        let ts = value
            .get("created_at")
            .or_else(|| value.get("timestamp"))
            .and_then(Value::as_str)
            .map(str::to_string);
        match kind {
            "USER_INPUT" => {
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    let text = extract_tag(content, "<USER_REQUEST>", "</USER_REQUEST>")
                        .unwrap_or(content);
                    data.add_exchange(text, ts);
                }
            }
            "PLANNER_RESPONSE" => {
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    data.add_reply(None, content);
                }
                if let Some(calls) = value.get("tool_calls").and_then(Value::as_array) {
                    for block in calls {
                        pending.push_back(parse_agy_call(block, data));
                    }
                }
            }
            "GENERIC" | "ERROR_MESSAGE" => {
                let call = pending.pop_front();
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    apply_agy_output(content, call.as_ref(), data);
                }
            }
            "SYSTEM_MESSAGE" => {
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    end_agy_tasks(content, data);
                }
            }
            _ => {}
        }
    }
    if data.sid.is_none()
        && let Some(sid) = path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
    {
        data.sid = Some(sid.to_string());
    }
    Ok(())
}

#[derive(Default, Clone)]
struct CodexCall {
    commands: Vec<String>,
    end_sessions: Vec<String>,
    is_exec: bool,
    is_write_stdin: bool,
}

fn parse_codex_response_item(
    value: &Value,
    data: &mut Session,
    calls: &mut HashMap<String, CodexCall>,
    ts: Option<String>,
) {
    let payload = value.get("payload").unwrap_or(&Value::Null);
    if !payload.is_object() {
        return;
    }
    match payload.get("type").and_then(Value::as_str).unwrap_or("") {
        "message" => parse_codex_message(payload, data, ts),
        "function_call" | "custom_tool_call" => parse_codex_call(payload, data, calls),
        "function_call_output" | "custom_tool_call_output" => {
            parse_codex_output(payload, data, calls);
        }
        _ => {}
    }
}

fn parse_codex_message(payload: &Value, data: &mut Session, ts: Option<String>) {
    let role = payload.get("role").and_then(Value::as_str).unwrap_or("");
    if role != "user" && role != "assistant" {
        return;
    }
    let content = payload.get("content").unwrap_or(&Value::Null);
    let mut blocks = Vec::new();
    match content {
        Value::String(text) => {
            let text = if role == "user" {
                slash_command(text).unwrap_or_else(|| text.clone())
            } else {
                text.clone()
            };
            let text = text.trim();
            if !text.is_empty() && (role != "user" || !is_injected(text)) {
                blocks.push(text.to_string());
            }
        }
        Value::Array(items) => {
            for item in items {
                let Some(text) = item.get("text").and_then(Value::as_str) else {
                    continue;
                };
                let text = if role == "user" {
                    if let Some(command) = slash_command(text) {
                        command
                    } else if is_injected(text) {
                        continue;
                    } else {
                        text.to_string()
                    }
                } else {
                    text.to_string()
                };
                let text = text.trim();
                if !text.is_empty() {
                    blocks.push(text.to_string());
                }
            }
        }
        _ => {}
    }
    if blocks.is_empty() {
        return;
    }
    let text = blocks.join("\n\n");
    if role == "user" {
        data.add_exchange(&text, ts);
    } else {
        let mid = payload.get("id").and_then(Value::as_str);
        data.add_reply(mid, &text);
    }
}

fn parse_codex_call(payload: &Value, data: &mut Session, calls: &mut HashMap<String, CodexCall>) {
    let name = payload.get("name").and_then(Value::as_str).unwrap_or("");
    let call_id = payload
        .get("call_id")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let arg = payload
        .get("arguments")
        .or_else(|| payload.get("input"))
        .unwrap_or(&Value::Null);
    let mut info = CodexCall::default();
    match name {
        "exec_command" | "shell" => {
            info.is_exec = true;
            for command in commands_from_arg(arg) {
                data.add_issues(&command);
                info.commands.push(command);
            }
        }
        "exec" => {
            info.is_exec = true;
            let source = match arg {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            let mut commands = commands_from_arg(arg);
            if commands.is_empty() {
                commands = extract_js_commands(&source);
            }
            for command in commands {
                data.add_issues(&command);
                info.commands.push(command);
            }
            for session in extract_key_tokens(&source, "session_id") {
                if !info.end_sessions.contains(&session) {
                    info.end_sessions.push(session);
                }
            }
        }
        "write_stdin" => {
            info.is_write_stdin = true;
            info.end_sessions = sessions_from_arg(arg);
        }
        "apply_patch" => {
            let text = patch_text(arg);
            for path in parse_patch_paths(&text) {
                data.add_file(&path);
            }
        }
        "update_plan" => {
            if let Some(tasks) = parse_plan(arg) {
                data.set_plan(tasks);
            }
        }
        _ => {}
    }
    if !call_id.is_empty() {
        let entry = calls.entry(call_id).or_default();
        entry.commands.extend(info.commands);
        entry.end_sessions.extend(info.end_sessions);
        entry.is_exec |= info.is_exec;
        entry.is_write_stdin |= info.is_write_stdin;
    }
}

fn commands_from_arg(arg: &Value) -> Vec<String> {
    match arg {
        Value::String(text) => {
            if let Ok(value) = serde_json::from_str::<Value>(text) {
                return commands_from_arg(&value);
            }
            let mut commands = extract_js_commands(text);
            if commands.is_empty() && !text.trim().is_empty() {
                commands.push(text.trim().to_string());
            }
            commands
        }
        Value::Object(map) => {
            if let Some(command) = map.get("cmd").and_then(Value::as_str) {
                return vec![command.to_string()];
            }
            match map.get("command") {
                Some(Value::String(command)) => vec![command.clone()],
                Some(Value::Array(items)) => command_text(Some(&Value::Array(items.clone())))
                    .into_iter()
                    .collect(),
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}

fn sessions_from_arg(arg: &Value) -> Vec<String> {
    match arg {
        Value::String(text) => {
            if let Ok(value) = serde_json::from_str::<Value>(text) {
                return sessions_from_arg(&value);
            }
            extract_key_tokens(text, "session_id")
        }
        Value::Object(map) => map
            .get("session_id")
            .and_then(json_token)
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

fn parse_js_string(src: &str, pos: usize) -> Option<(String, usize)> {
    let bytes = src.as_bytes();
    let quote = *bytes.get(pos)?;
    if !matches!(quote, b'"' | b'\'' | b'`') {
        return None;
    }
    let mut out = String::new();
    let mut i = pos + 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == quote {
            return Some((out, i + 1));
        }
        if b == b'\\' {
            i += 1;
            let next = *bytes.get(i)?;
            match next {
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let hex = src.get(i + 1..i + 5)?;
                    let code = u32::from_str_radix(hex, 16).ok()?;
                    out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    i += 4;
                }
                other => out.push(other as char),
            }
            i += 1;
            continue;
        }
        let ch = src[i..].chars().next()?;
        out.push(ch);
        i += ch.len_utf8();
    }
    None
}

fn extract_js_commands(src: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        if &bytes[i..i + 3] == b"cmd"
            && (i == 0 || !ident(bytes[i - 1]))
            && (i + 3 == bytes.len() || !ident(bytes[i + 3]))
        {
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) == Some(&b':') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if matches!(bytes.get(j), Some(b'"' | b'\'' | b'`'))
                    && let Some((command, end)) = parse_js_string(src, j)
                {
                    if !out.contains(&command) {
                        out.push(command);
                    }
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

fn extract_session_phrase(text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(pos) = lower[from..].find("session id") {
        let mut i = from + pos + "session id".len();
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b':') {
            i += 1;
        }
        if i < bytes.len()
            && matches!(bytes[i], b'"' | b'\'')
            && let Some((token, end)) = parse_js_string(text, i)
        {
            if !token.is_empty() && !out.contains(&token) {
                out.push(token);
            }
            from = end;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_'))
        {
            i += 1;
        }
        if i > start {
            let token = text[start..i].to_string();
            if !out.contains(&token) {
                out.push(token);
            }
            from = i;
        } else {
            from = i + 1;
        }
    }
    out
}

fn extract_key_tokens(src: &str, key: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let kb = key.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i + kb.len() <= bytes.len() {
        if &bytes[i..i + kb.len()] == kb
            && (i == 0 || !ident(bytes[i - 1]))
            && (i + kb.len() == bytes.len() || !ident(bytes[i + kb.len()]))
        {
            let mut j = i + kb.len();
            if matches!(bytes.get(j), Some(b'"' | b'\'')) {
                j += 1;
            }
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) == Some(&b':') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if matches!(bytes.get(j), Some(b'"' | b'\'' | b'`')) {
                    if let Some((token, end)) = parse_js_string(src, j) {
                        if !token.is_empty() && !out.contains(&token) {
                            out.push(token);
                        }
                        i = end;
                        continue;
                    }
                } else {
                    let start = j;
                    while j < bytes.len() && ident(bytes[j]) {
                        j += 1;
                    }
                    if j > start {
                        let token = src[start..j].to_string();
                        if !out.contains(&token) {
                            out.push(token);
                        }
                        i = j;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn patch_text(arg: &Value) -> String {
    match arg {
        Value::String(text) => {
            if text.trim_start().starts_with("***") {
                text.clone()
            } else if let Ok(value) = serde_json::from_str::<Value>(text) {
                patch_text(&value)
            } else {
                text.clone()
            }
        }
        Value::Object(map) => map
            .get("input")
            .or_else(|| map.get("patch"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

fn parse_patch_paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        for marker in [
            "*** Update File:",
            "*** Add File:",
            "*** Delete File:",
            "*** Move to:",
        ] {
            if let Some(rest) = line.strip_prefix(marker) {
                let path = rest.trim();
                if !path.is_empty() && !out.iter().any(|known| known == path) {
                    out.push(path.to_string());
                }
            }
        }
    }
    out
}

fn parse_plan(arg: &Value) -> Option<Vec<Task>> {
    let value = match arg {
        Value::String(text) => serde_json::from_str::<Value>(text).ok()?,
        Value::Object(_) => arg.clone(),
        _ => return None,
    };
    let plan = value.get("plan")?.as_array()?;
    let tasks = plan
        .iter()
        .enumerate()
        .map(|(index, item)| Task {
            id: (index + 1).to_string(),
            subject: item
                .get("step")
                .or_else(|| item.get("content"))
                .or_else(|| item.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
            status: item
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("pending")
                .to_string(),
        })
        .collect();
    Some(tasks)
}

fn command_text(value: Option<&Value>) -> Option<String> {
    let value = value?;
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Array(items) => {
            let strings: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
            if strings.len() >= 3 && (strings[1] == "-lc" || strings[1].ends_with('c')) {
                strings.last().map(|text| (*text).to_string())
            } else if strings.is_empty() {
                None
            } else {
                Some(strings.join(" "))
            }
        }
        _ => None,
    }
}

fn parse_codex_event_msg(value: &Value, data: &mut Session) {
    let payload = value.get("payload").unwrap_or(&Value::Null);
    let kind = payload.get("type").and_then(Value::as_str).unwrap_or("");
    if kind == "item_completed" {
        let item = payload.get("item").unwrap_or(&Value::Null);
        if item.get("type").and_then(Value::as_str) == Some("CommandExecution") {
            let command = command_text(item.get("command"));
            if let Some(command) = &command {
                data.add_issues(command);
                for path in parse_patch_paths(command) {
                    data.add_file(&path);
                }
            }
            let status = item
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let key = item
                .get("process_id")
                .and_then(json_token)
                .or_else(|| item.get("id").and_then(json_token));
            if let Some(key) = key {
                if matches!(
                    status.as_str(),
                    "completed" | "failed" | "cancelled" | "killed" | "stopped"
                ) {
                    data.end_background(&[key.as_str()]);
                } else if !status.is_empty()
                    && let Some(command) = command
                {
                    data.start_background(&[key], &command);
                }
            }
        } else if item.get("type").and_then(Value::as_str) == Some("Plan")
            && let Some(tasks) = parse_plan(item)
        {
            data.set_plan(tasks);
        }
    } else if kind == "exec_command_end" {
        let key = payload
            .get("process_id")
            .and_then(json_token)
            .or_else(|| payload.get("call_id").and_then(json_token));
        if let Some(command) = command_text(payload.get("command")) {
            data.add_issues(&command);
            for path in parse_patch_paths(&command) {
                data.add_file(&path);
            }
        }
        if let Some(key) = key
            && (payload.get("exit_code").is_some() || payload.get("status").is_some())
        {
            data.end_background(&[key.as_str()]);
        }
    }
}

fn extract_json_objects(text: &str) -> Vec<Value> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(open) = bytes[start..].iter().position(|b| *b == b'{') {
        let begin = start + open;
        let mut depth = 0i32;
        let mut in_string = false;
        let mut escaped = false;
        let mut end = None;
        for (offset, &byte) in bytes[begin..].iter().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
                continue;
            }
            match byte {
                b'"' => in_string = true,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(begin + offset + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            start = begin + 1;
            continue;
        };
        if let Ok(value) = serde_json::from_str::<Value>(&text[begin..end])
            && value.is_object()
        {
            out.push(value);
        }
        start = end;
    }
    out
}

fn collect_json_candidates(value: &Value, out: &mut Vec<Value>) {
    match value {
        Value::Object(map) => {
            if map.contains_key("session_id")
                || map.contains_key("exit_code")
                || map.contains_key("plan")
                || map.contains_key("cmd")
            {
                out.push(value.clone());
            }
            for item in map.values() {
                collect_json_candidates(item, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_json_candidates(item, out);
            }
        }
        Value::String(text) => {
            if let Ok(parsed) = serde_json::from_str::<Value>(text.trim())
                && matches!(parsed, Value::Object(_) | Value::Array(_))
            {
                collect_json_candidates(&parsed, out);
            }
            for object in extract_json_objects(text) {
                collect_json_candidates(&object, out);
            }
        }
        _ => {}
    }
}

fn collect_output_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_output_strings(item, out);
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                collect_output_strings(item, out);
            }
        }
        _ => {}
    }
}

fn parse_codex_output(payload: &Value, data: &mut Session, calls: &HashMap<String, CodexCall>) {
    let call_id = payload
        .get("call_id")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let Some(info) = calls.get(call_id).cloned() else {
        return;
    };
    let output = payload.get("output").unwrap_or(&Value::Null);
    let mut candidates = Vec::new();
    collect_json_candidates(output, &mut candidates);
    let mut strings = Vec::new();
    collect_output_strings(output, &mut strings);
    let mut has_exit = false;
    let mut session_ids = Vec::new();
    for value in &candidates {
        if value.get("exit_code").is_some_and(|code| !code.is_null()) {
            has_exit = true;
        }
        if let Some(session) = value.get("session_id").and_then(json_token)
            && !session_ids.contains(&session)
        {
            session_ids.push(session);
        }
    }
    if !has_exit {
        for text in &strings {
            if text.contains("\"exit_code\"") {
                has_exit = true;
            }
            for session in extract_key_tokens(text, "session_id") {
                if !session_ids.contains(&session) {
                    session_ids.push(session);
                }
            }
            for session in extract_session_phrase(text) {
                if !session_ids.contains(&session) {
                    session_ids.push(session);
                }
            }
        }
    }
    if has_exit {
        let mut keys: Vec<&str> = info.end_sessions.iter().map(String::as_str).collect();
        keys.extend(session_ids.iter().map(String::as_str));
        data.end_background(&keys);
        return;
    }
    if info.is_exec && !info.commands.is_empty() {
        let command = info.commands.join("\n");
        for session in session_ids {
            if info.end_sessions.contains(&session) {
                continue;
            }
            if info.is_write_stdin {
                continue;
            }
            data.start_background(&[session], &command);
        }
    }
}

fn short_path(path: &str, cwd: &str) -> String {
    let cwd = cwd.trim_end_matches('/');
    if !cwd.is_empty()
        && let Some(rest) = path.strip_prefix(cwd)
        && let Some(rest) = rest.strip_prefix('/')
    {
        return rest.to_string();
    }
    path.to_string()
}

fn render(
    data: &Session,
    number: u32,
    date: &str,
    sid: &str,
    cwd: &str,
    branch: &str,
    instruction: Option<&str>,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Navigator session state {number}\n\n"));
    out.push_str(&format!("- Date: {date}\n"));
    out.push_str(&format!("- Session ID: {sid}\n"));
    out.push_str(&format!("- Working folder: {cwd}\n"));
    out.push_str(&format!("- Branch: {branch}\n"));
    if let Some(instruction) = instruction {
        out.push_str(&format!("- INSTRUCTION: {instruction}\n"));
    }
    out.push_str("\n## Files changed in the session\n");
    if data.files.is_empty() {
        out.push_str("- none\n");
    } else {
        let skip = data.files.len().saturating_sub(FILES_CAP);
        for (path, count) in data.files.iter().skip(skip) {
            let path = short_path(path, cwd);
            if *count > 1 {
                out.push_str(&format!("- {path} ×{count}\n"));
            } else {
                out.push_str(&format!("- {path}\n"));
            }
        }
        if skip > 0 {
            out.push_str(&format!("- … and {skip} earlier items\n"));
        }
    }
    out.push_str("\n## Issue IDs from shell commands\n");
    if data.issues.is_empty() {
        out.push_str("- none\n");
    } else {
        out.push_str(&format!("- {}\n", data.issues.join(", ")));
    }
    out.push_str("\n## Background tasks still running\n");
    let active = data.active_backgrounds();
    if active.is_empty() {
        out.push_str("- none\n");
    } else {
        out.push_str("Check these before you start work.\n\n");
        for bg in active {
            let mut lines = bg.command.lines();
            if let Some(first) = lines.next() {
                out.push_str(&format!("- {first}\n"));
            }
            for line in lines {
                out.push_str(&format!("  {line}\n"));
            }
        }
    }
    out.push('\n');
    if !data.tasks.is_empty() {
        out.push_str("## Task list (last state)\n");
        for task in &data.tasks {
            let subject = task.subject.trim();
            if !subject.is_empty() {
                out.push_str(&format!("- [{}] {subject}\n", task.status));
            }
        }
        out.push('\n');
    }
    out.push_str("## Recent exchanges (oldest first)\n\n");
    let exchanges = &data.exchanges[data.exchanges.len().saturating_sub(EXCHANGES)..];
    if exchanges.is_empty() {
        out.push_str("- none\n");
    } else {
        for (index, exchange) in exchanges.iter().enumerate() {
            let last = index + 1 == exchanges.len();
            out.push_str(&format!(
                "### Person ({})\n",
                fmt_ts(exchange.ts.as_deref())
            ));
            out.push_str(&cap(&shrink_code(&exchange.prompt), PROMPT_CAP));
            out.push_str("\n\n");
            if let Some((_, reply)) = exchange.replies.last() {
                out.push_str("### Agent (last response in this turn)\n");
                out.push_str(&cap(
                    &shrink_code(reply),
                    if last {
                        REPLY_CAP_LAST
                    } else {
                        REPLY_CAP_EARLIER
                    },
                ));
                out.push_str("\n\n");
            }
        }
    }
    out.trim_end().to_string() + "\n"
}

const EXCHANGES_HEADING: &[u8] = b"## Recent exchanges (oldest first)";

fn without_exchanges(bytes: &[u8]) -> Vec<u8> {
    let at = bytes
        .windows(EXCHANGES_HEADING.len())
        .enumerate()
        .find(|(index, window)| {
            *window == EXCHANGES_HEADING && (*index == 0 || bytes[index - 1] == b'\n')
        })
        .map(|(index, _)| index);
    match at {
        Some(index) => {
            let mut out = bytes[..index].to_vec();
            while out.ends_with(b"\n\n") {
                out.pop();
            }
            out
        }
        None => bytes.to_vec(),
    }
}

fn branch_at(dir: &Path) -> Option<String> {
    let mut cmd = crate::issue::command("git", dir).ok()?;
    let out = cmd
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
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

pub(super) fn start_seen(root: &Path, id: &str) -> bool {
    fs::read_to_string(state_dir(root).join("started")).is_ok_and(|text| text.trim() == id)
}

pub(super) fn mark_start(root: &Path, id: &str) {
    if role_session() {
        return;
    }
    let dir = state_dir(root);
    if fs::create_dir_all(&dir).is_ok() {
        let _ = fs::write(dir.join("started"), format!("{id}\n"));
    }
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

fn next_number(dir: &Path) -> u32 {
    let mut max = 0;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(stem) = name.strip_suffix(".txt")
                && !stem.is_empty()
                && stem.bytes().all(|b| b.is_ascii_digit())
                && let Ok(number) = stem.parse::<u32>()
            {
                max = max.max(number);
            }
        }
    }
    max.saturating_add(1)
}

struct Saved {
    number: u32,
    date: String,
    instruction: Option<String>,
    path: PathBuf,
}

fn field_line(text: &str, prefix: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix(prefix).map(str::trim))
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn list_saved(dir: &Path) -> Vec<Saved> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Some(stem) = name.strip_suffix(".txt") else {
            continue;
        };
        if stem.is_empty() || !stem.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(number) = stem.parse::<u32>() else {
            continue;
        };
        if number == 0 {
            continue;
        }
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        let date = field_line(&text, "- Date: ").unwrap_or_else(|| "?".to_string());
        let instruction = field_line(&text, "- INSTRUCTION: ");
        out.push(Saved {
            number,
            date,
            instruction,
            path,
        });
    }
    out.sort_by_key(|saved| saved.number);
    out
}

fn prune_saved(dir: &Path) {
    let saved = list_saved(dir);
    if saved.len() <= KEEP_STATES {
        return;
    }
    for item in &saved[..saved.len() - KEEP_STATES] {
        let _ = fs::remove_file(&item.path);
    }
}

fn instruction_start(instruction: Option<&str>) -> String {
    let Some(text) = instruction.map(str::trim).filter(|text| !text.is_empty()) else {
        return "(none)".to_string();
    };
    if text.chars().count() <= LIST_INSTRUCTION_CAP {
        return text.to_string();
    }
    let mut out: String = text.chars().take(LIST_INSTRUCTION_CAP).collect();
    out.push_str("...");
    out
}

impl Nav {
    pub(super) fn save_state(&mut self, instruction: Option<&[u8]>) -> R<()> {
        let instruction = match instruction {
            Some(bytes) => {
                self.text(bytes, b"INSTRUCTION")?;
                Some(String::from_utf8_lossy(bytes).trim().to_string())
            }
            None => None,
        };
        let agent = session::own_agent();
        let agent = if agent.is_empty() {
            "unknown".to_string()
        } else {
            agent
        };
        if !matches!(agent.as_str(), "claude" | "codex" | "agy") {
            let message = format!("no session reader for {agent}.");
            return Err(deny(&[
                message.as_bytes(),
                &cat(&[
                    b"Next: put the state in an open thread with ",
                    &self.loop_name,
                    b" navigate open TOPIC TEXT, then start a new session with ",
                    &self.loop_name,
                    b" navigate",
                ]),
            ]));
        }
        let current_dir = env::current_dir().unwrap_or_else(|_| self.root_path.clone());
        let env_sid = match agent.as_str() {
            "claude" => env::var("CLAUDE_CODE_SESSION_ID"),
            "agy" => env::var("ANTIGRAVITY_CONVERSATION_ID"),
            _ => env::var("CODEX_THREAD_ID"),
        }
        .ok()
        .filter(|sid| !sid.trim().is_empty());
        let transcript = match agent.as_str() {
            "claude" => find_claude(env_sid.as_deref(), &current_dir),
            "agy" => find_agy(env_sid.as_deref(), &current_dir),
            _ => find_codex(env_sid.as_deref(), &current_dir),
        };
        let Some(transcript) = transcript else {
            return Err(deny(&[
                b"the current session transcript was not found.",
                &cat(&[
                    b"Next: run ",
                    &self.loop_name,
                    b" navigate save in the agent session",
                ]),
            ]));
        };
        let mut data = Session::default();
        let parsed = match agent.as_str() {
            "claude" => parse_claude(&transcript, &mut data),
            "agy" => parse_agy(&transcript, &mut data),
            _ => parse_codex(&transcript, &mut data),
        };
        if let Err(error) = parsed {
            let message = format!(
                "cannot read the session transcript {}: {error}.",
                transcript.display()
            );
            return Err(deny(&[
                message.as_bytes(),
                &cat(&[b"Next: run ", &self.loop_name, b" navigate save"]),
            ]));
        }
        if data.exchanges.is_empty() {
            return Err(deny(&[
                b"no exchange was read from the session transcript.",
                &cat(&[
                    b"Next: put the state in an open thread with ",
                    &self.loop_name,
                    b" navigate open TOPIC TEXT",
                ]),
            ]));
        }
        let sid = env_sid
            .or(data.sid.clone())
            .or_else(|| {
                transcript
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "unknown".to_string());
        let cwd = data
            .cwd
            .clone()
            .filter(|cwd| !cwd.is_empty())
            .unwrap_or_else(|| current_dir.to_string_lossy().into_owned());
        let branch = data
            .branch
            .clone()
            .filter(|branch| !branch.is_empty())
            .or_else(|| branch_at(Path::new(&cwd)))
            .or_else(|| branch_at(&self.root_path))
            .unwrap_or_else(|| "unknown".to_string());
        let dir = state_dir(&self.root_path);
        if let Err(error) = fs::create_dir_all(&dir) {
            let message = format!("cannot make {}: {error}.", dir.display());
            return Err(deny(&[
                message.as_bytes(),
                &cat(&[b"Next: run ", &self.loop_name, b" navigate save"]),
            ]));
        }
        if !role_session() {
            let current = talk::Session {
                agent: agent.clone(),
                sid: sid.clone(),
                path: transcript.clone(),
            };
            talk::register(&dir, &current)
                .and_then(|()| talk::registered(&dir))
                .and_then(|sessions| talk::refresh(&dir, &sessions))
                .map_err(|error| self.talk_error(&dir, &error))?;
        }
        let date = local_stamp(billet::clock::unix_now());
        let known = project_issue_ids(&self.root_path);
        data.issues.retain(|issue| known.contains(issue));
        let mut number = next_number(&dir);
        let path = loop {
            let text = render(
                &data,
                number,
                &date,
                &sid,
                &cwd,
                &branch,
                instruction.as_deref(),
            );
            let path = dir.join(format!("{number}.txt"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    if let Err(error) = file.write_all(text.as_bytes()) {
                        let _ = fs::remove_file(&path);
                        let message = format!("cannot write {}: {error}.", path.display());
                        return Err(deny(&[
                            message.as_bytes(),
                            &cat(&[b"Next: run ", &self.loop_name, b" navigate save"]),
                        ]));
                    }
                    break path;
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    number += 1;
                }
                Err(error) => {
                    let message = format!("cannot write {}: {error}.", path.display());
                    return Err(deny(&[
                        message.as_bytes(),
                        &cat(&[b"Next: run ", &self.loop_name, b" navigate save"]),
                    ]));
                }
            }
        };
        prune_saved(&dir);
        let shown = crate::path_bytes(&path);
        let number = number.to_string();
        let message = cat(&[
            b"Saved navigator state ",
            number.as_bytes(),
            b": ",
            &shown,
            b"\nNext: start a new session with ",
            &self.loop_name,
            b" navigate load --talk\n",
        ]);
        self.emit(&message);
        Ok(())
    }

    fn no_saved_states(&mut self) -> R<()> {
        let message = cat(&[
            b"No saved navigator states.\nNext: ",
            &self.loop_name,
            b" navigate save\n",
        ]);
        self.emit(&message);
        Ok(())
    }

    pub(super) fn load_list(&mut self) -> R<()> {
        let dir = state_dir(&self.root_path);
        let mut saved = list_saved(&dir);
        if saved.is_empty() {
            return self.no_saved_states();
        }
        saved.reverse();
        let mut out = b"Saved navigator states:\n".to_vec();
        for item in saved {
            let line = format!(
                "{}. {}  INSTRUCTION: {}\n",
                item.number,
                item.date,
                instruction_start(item.instruction.as_deref())
            );
            out.extend_from_slice(line.as_bytes());
        }
        self.emit(&out);
        Ok(())
    }

    fn talk_error(&self, dir: &Path, error: &io::Error) -> u8 {
        let message = format!(
            "cannot read or write the navigator talk in {}: {error}.",
            dir.display()
        );
        deny(&[
            message.as_bytes(),
            b"Next: make that directory and its files readable and writable, then run the command again",
        ])
    }

    pub(super) fn talk_before(&self, load: bool) -> R<Option<String>> {
        let dir = state_dir(&self.root_path);
        let talk = match self.talk_option(load) {
            Some(option) => {
                let sessions =
                    talk::registered(&dir).map_err(|error| self.talk_error(&dir, &error))?;
                let status = talk::refresh(&dir, &sessions)
                    .map_err(|error| self.talk_error(&dir, &error))?;
                Some(talk::section(&dir, &sessions, &status, option))
            }
            None => None,
        };
        if let Some(current) = current_session() {
            talk::register(&dir, &current).map_err(|error| self.talk_error(&dir, &error))?;
        }
        Ok(talk)
    }

    fn show_start_once(&mut self) -> R<()> {
        let session = current_session_id();
        if session
            .as_deref()
            .is_none_or(|id| !start_seen(&self.root_path, id))
        {
            self.print_start()?;
            if let Some(id) = session.as_deref() {
                mark_start(&self.root_path, id);
            }
        }
        Ok(())
    }

    pub(super) fn load_state(&mut self, raw: Option<&[u8]>) -> R<()> {
        let dir = state_dir(&self.root_path);
        let talk = self.talk_before(true)?;
        let mut saved = list_saved(&dir);
        let item = match raw {
            Some(raw) => {
                let text = String::from_utf8_lossy(raw);
                let number = if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
                    text.parse::<u32>().ok()
                } else {
                    None
                };
                let Some(number) = number else {
                    let message = format!("\"{text}\" is not a saved state number.");
                    let next = cat(&[b"Next: run ", &self.loop_name, b" navigate load --list"]);
                    return Err(deny(&[message.as_bytes(), &next]));
                };
                let Some(item) = saved.into_iter().find(|saved| saved.number == number) else {
                    let message = format!("there is no saved navigator state {number}.");
                    let next = cat(&[
                        b"Next: run ",
                        &self.loop_name,
                        b" navigate load --list to list saved states",
                    ]);
                    return Err(deny(&[message.as_bytes(), &next]));
                };
                item
            }
            None => match saved.pop() {
                Some(item) => item,
                None => {
                    let Some(talk) = talk else {
                        return self.no_saved_states();
                    };
                    self.show_start_once()?;
                    self.emit(b"No saved navigator states.\n");
                    self.emit(talk.as_bytes());
                    let next = cat(&[b"Next: ", &self.loop_name, b" navigate save\n"]);
                    self.emit(&next);
                    return Ok(());
                }
            },
        };
        let number = item.number;
        let bytes = match fs::read(&item.path) {
            Ok(bytes) => bytes,
            Err(error) => {
                let message = format!("cannot read saved navigator state {number}: {error}.");
                let next = cat(&[b"Next: run ", &self.loop_name, b" navigate load --list"]);
                return Err(deny(&[message.as_bytes(), &next]));
            }
        };
        self.show_start_once()?;
        self.emit(format!("--- saved state {number} ---\n\n").as_bytes());
        let bytes = if talk.is_some() {
            without_exchanges(&bytes)
        } else {
            bytes
        };
        self.emit(&bytes);
        if !bytes.ends_with(b"\n") {
            self.emit(b"\n");
        }
        if let Some(talk) = talk {
            self.emit(talk.as_bytes());
        }
        Ok(())
    }
}

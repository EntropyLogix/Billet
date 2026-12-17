use crate::config;
use crate::issue::{self, Issue};
use crate::report;
use crate::session::{self, Form, Run, Setting};
use crate::status::{self, NextStep};
use crate::{close, contract_role, fingerprint, os_from_bytes, path_bytes, quote, text};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const USAGE: &[u8] = b"usage: blt-loop navigate cruise ID... [--profile NAME]";

fn deny(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    close::refuse_lines(message, lines)
}

#[derive(Clone, Copy)]
enum Role {
    Dev,
    Lead,
    Closer,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Role::Dev => "dev",
            Role::Lead => "lead",
            Role::Closer => "closer",
        }
    }

    fn session(self) -> &'static str {
        match self {
            Role::Dev => "dev",
            Role::Lead => "audit",
            Role::Closer => "close",
        }
    }
}

fn step_line(
    out: &mut impl Write,
    role: Role,
    id: &str,
    agent: &str,
    round: &str,
    result: &str,
) -> io::Result<()> {
    writeln!(
        out,
        "Step: {} {id}, agent {agent}, round {round}, {result}",
        role.label()
    )
}

fn write_next(out: &mut impl Write, step: &[u8]) -> io::Result<()> {
    out.write_all(b"Next: ")?;
    if step.is_empty() || step == b"none" {
        out.write_all(b"none")?;
    } else {
        out.write_all(step)?;
    }
    out.write_all(b"\n")
}

fn cruise_command(
    issue: &Issue,
    loop_name: &[u8],
    ids: &[Vec<u8>],
    profile: Option<&str>,
) -> Vec<u8> {
    let mut out = issue::loop_command(issue, loop_name);
    out.extend_from_slice(b" navigate cruise");
    for id in ids {
        out.push(b' ');
        out.extend_from_slice(&quote(id, true));
    }
    if let Some(profile) = profile {
        out.extend_from_slice(b" --profile ");
        out.extend_from_slice(&quote(profile.as_bytes(), true));
    }
    out
}

fn table_settings(table: &[u8], role: Role) -> Vec<Setting> {
    let mut out = Vec::new();
    for line in text::lines(table) {
        let mut fields = line.split(|b| *b == b'\t');
        if fields.next() != Some(role.label().as_bytes()) {
            continue;
        }
        out.push(Setting {
            agent: String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned(),
            model: String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned(),
            effort: String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned(),
        });
    }
    out
}

fn role_settings(
    run: &Run,
    table: &mut Option<Vec<u8>>,
    file: &config::LoopFile,
    profile: Option<&str>,
    role: Role,
    ids: &[Vec<u8>],
) -> Result<Vec<Setting>, u8> {
    if table.is_none() {
        let mut next = b"Next: install what is missing, then run ".to_vec();
        next.extend_from_slice(&cruise_command(&run.issue, &run.loop_name, ids, profile));
        next.extend_from_slice(b" again");
        let roles = session::choose_roles(run, file, profile, &next, Form::Cruise)?;
        *table = Some(roles.table);
    }
    let settings = table_settings(table.as_ref().map(Vec::as_slice).unwrap_or_default(), role);
    if settings.is_empty() {
        let message = format!("the profile has no {} entry", role.label());
        let code = crate::refuse(message.as_bytes(), None).unwrap_or(2);
        return Err(code);
    }
    Ok(settings)
}

fn check_running(run: &Run, out: &mut impl Write) -> io::Result<Option<u8>> {
    let active_run = run.state().run_state() == "running";
    let running = run
        .state()
        .session_dirs()
        .iter()
        .any(|dir| run.state().session_running(dir));
    if !active_run && !running {
        return Ok(None);
    }
    let _ = out.flush();
    let message = format!(
        "{} has a running run or session; cruise starts no second one.",
        run.issue.id
    );
    let code = close::refuse_lines(message.as_bytes(), &[session::wait_or_stop(run)]);
    Ok(Some(code))
}

fn reload(run: &mut Run) -> Result<(), u8> {
    run.issue = contract_role::reload(&run.issue, OsStr::new(&run.issue.id))?;
    Ok(())
}

fn role_done(run: &Run, role: Role, round: &str) -> Option<String> {
    match role {
        Role::Dev => (run.issue.status == "review").then(|| "handoff written".to_string()),
        Role::Lead => {
            let path = run.issue.path(&format!("review/round-{round}/decision.md"));
            if !path.is_file() {
                return None;
            }
            let verdict = issue::verdict(&path);
            (!matches!(verdict.as_str(), "in progress" | "unrecognized verdict")).then_some(verdict)
        }
        Role::Closer => (run.issue.status == "closed"
            && !status::close_finish_pending(&run.issue, &run.loop_name))
        .then(|| "closed".to_string()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineKind {
    UsageLimit,
    ErrorOther,
    ContinuationHint,
    Normal,
}

fn strip_ansi(raw: &str) -> Cow<'_, str> {
    if !raw.contains('\x1b') {
        return Cow::Borrowed(raw);
    }
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            out.push_str(&raw[last..i]);
            i += 2;
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                if !bytes[i].is_ascii() {
                    break;
                }
                i += 1;
            }
            if i < bytes.len() && (0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            last = i;
        } else {
            i += 1;
        }
    }
    out.push_str(&raw[last..]);
    Cow::Owned(out)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn starts_with_phrase(s: &str, phrase: &str) -> bool {
    let Some(rest) = s.strip_prefix(phrase) else {
        return false;
    };
    rest.as_bytes().first().is_none_or(|b| !is_word_byte(*b))
}

fn phrase_position(s: &str, phrase: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut from = 0;
    while let Some(pos) = s[from..].find(phrase) {
        let start = from + pos;
        let end = start + phrase.len();
        let left_ok = start == 0 || !is_word_byte(bytes[start - 1]);
        let right_ok = end == bytes.len() || !is_word_byte(bytes[end]);
        if left_ok && right_ok {
            return Some(start);
        }
        from = start + 1;
        while from < bytes.len() && !s.is_char_boundary(from) {
            from += 1;
        }
    }
    None
}

fn has_phrase(s: &str, phrase: &str) -> bool {
    phrase_position(s, phrase).is_some()
}

fn prefix_window(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn has_limit_or_quota(rest: &str) -> bool {
    let window = prefix_window(rest, 48);
    has_phrase(window, "limit") || has_phrase(window, "quota")
}

fn limit_statement_rest(lower: &str) -> Option<&str> {
    const PERSONAL_PREFIXES: &[&str] = &[
        "you've hit your ",
        "you have hit your ",
        "you hit your ",
        "hit your ",
        "you've reached your ",
        "you have reached your ",
        "you reached your ",
        "reached your ",
        "you've exceeded your ",
        "you have exceeded your ",
        "you exceeded your ",
        "exceeded your ",
    ];
    for prefix in PERSONAL_PREFIXES {
        if let Some(rest) = lower.strip_prefix(prefix)
            && has_limit_or_quota(rest)
        {
            let window = prefix_window(rest, 48);
            for word in ["limit", "quota"] {
                if let Some(pos) = phrase_position(window, word) {
                    return Some(&rest[pos + word.len()..]);
                }
            }
        }
    }
    const SUBJECTS: &[&str] = &[
        "claude ai ",
        "claude ",
        "codex ",
        "agy ",
        "api ",
        "your account ",
        "your ",
        "individual ",
        "account ",
        "workspace ",
        "organization ",
        "org ",
        "model ",
        "server ",
        "service ",
    ];
    let mut rest = lower;
    for _ in 0..2 {
        let Some(next) = SUBJECTS
            .iter()
            .find_map(|subject| rest.strip_prefix(subject))
        else {
            break;
        };
        rest = next;
    }
    const STATEMENTS: &[&str] = &[
        "usage limit reached",
        "usage limit exceeded",
        "usage limit hit",
        "usage limit exhausted",
        "rate limit reached",
        "rate limit exceeded",
        "rate limit hit",
        "rate limited",
        "rate-limit reached",
        "rate-limit exceeded",
        "rate-limited",
        "rate_limit_error",
        "rate_limit_exceeded",
        "ratelimiterror",
        "usage quota exceeded",
        "usage quota exhausted",
        "usage quota reached",
        "quota exceeded",
        "quota exhausted",
        "quota reached",
        "quota has been exceeded",
        "quota has been exhausted",
        "usage cap reached",
        "usage cap exceeded",
        "limit reached",
        "limit exceeded",
        "limit has been reached",
        "limit has been exceeded",
        "too many requests",
        "429 too many requests",
        "credit balance is too low",
        "insufficient credits",
        "insufficient credit",
        "insufficient balance",
        "insufficient quota",
        "out of usage credits",
        "out of credits",
        "out of quota",
        "out of tokens",
        "resource_exhausted",
        "resource exhausted",
        "overloaded_error",
        "is overloaded",
        "is at capacity",
        "is over capacity",
        "has run out of credits",
        "has run out of quota",
    ];
    STATEMENTS.iter().find_map(|phrase| {
        if starts_with_phrase(rest, phrase) {
            Some(&rest[phrase.len()..])
        } else {
            None
        }
    })
}

fn starts_with_limit_statement(lower: &str) -> bool {
    limit_statement_rest(lower).is_some()
}

fn error_message_is_usage_limit(text: &str) -> bool {
    let lower = text.trim_start().to_ascii_lowercase();
    if starts_with_limit_statement(&lower) {
        return true;
    }
    const PHRASES: &[&str] = &[
        "rate_limit_error",
        "rate_limit_exceeded",
        "ratelimiterror",
        "overloaded_error",
        "resource_exhausted",
        "resource exhausted",
        "insufficient_quota",
        "usage_limit_exceeded",
        "quota_exceeded",
        "usage limit reached",
        "usage limit exceeded",
        "usage limit hit",
        "usage limit exhausted",
        "rate limit reached",
        "rate limit exceeded",
        "rate limit hit",
        "rate limited",
        "rate-limit reached",
        "rate-limit exceeded",
        "rate-limited",
        "exceeded your rate limit",
        "per-minute rate limit",
        "exceeded your current quota",
        "quota reached",
        "quota exceeded",
        "quota exhausted",
        "quota has been exceeded",
        "quota has been exhausted",
        "usage quota exceeded",
        "usage quota exhausted",
        "too many requests",
        "usage cap reached",
        "usage cap exceeded",
        "credit balance is too low",
        "out of usage credits",
        "out of credits",
        "out of quota",
        "out of tokens",
        "insufficient credits",
        "insufficient credit",
        "insufficient balance",
        "insufficient quota",
        "api is overloaded",
        "server is overloaded",
        "service is overloaded",
        "model is overloaded",
        "system is overloaded",
        "temporarily overloaded",
        "at capacity",
        "over capacity",
    ];
    if PHRASES.iter().any(|phrase| has_phrase(&lower, phrase)) {
        return true;
    }
    for prefix in ["hit your ", "reached your ", "exceeded your "] {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(prefix) {
            let start = from + pos;
            if (start == 0 || !is_word_byte(lower.as_bytes()[start - 1]))
                && has_limit_or_quota(&lower[start + prefix.len()..])
            {
                return true;
            }
            from = start + 1;
            while from < lower.len() && !lower.is_char_boundary(from) {
                from += 1;
            }
        }
    }
    false
}

fn json_object_is_usage_limit(map: &Map<String, Value>) -> bool {
    if map
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("resource_exhausted"))
    {
        return true;
    }
    for key in ["type", "code"] {
        if map.get(key).and_then(Value::as_str).is_some_and(|s| {
            let lower = s.to_ascii_lowercase();
            matches!(
                lower.as_str(),
                "rate_limit_error"
                    | "rate_limit_exceeded"
                    | "overloaded_error"
                    | "insufficient_quota"
                    | "usage_limit_exceeded"
                    | "quota_exceeded"
                    | "resource_exhausted"
            )
        }) {
            return true;
        }
    }
    for key in ["error_code", "status_code", "http_status"] {
        if let Some(value) = map.get(key)
            && (matches!(value.as_i64(), Some(429 | 529))
                || matches!(value.as_str(), Some("429" | "529")))
        {
            return true;
        }
    }
    for key in ["message", "short_error", "result", "detail", "error"] {
        if map
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(error_message_is_usage_limit)
        {
            return true;
        }
    }
    false
}

fn json_error_is_usage_limit(map: &Map<String, Value>) -> bool {
    let mut current = Some(map);
    for _ in 0..3 {
        let Some(obj) = current else {
            break;
        };
        if json_object_is_usage_limit(obj) {
            return true;
        }
        current = obj.get("error").and_then(Value::as_object);
    }
    false
}

fn classify_json_event(map: &Map<String, Value>) -> LineKind {
    let is_error = match map.get("type").and_then(Value::as_str) {
        Some("error" | "turn.failed") => true,
        Some("result") => map.get("is_error").and_then(Value::as_bool) == Some(true),
        Some(_) => false,
        None => {
            map.get("error").is_some_and(|v| !v.is_null())
                || map.get("short_error").is_some_and(|v| !v.is_null())
                || map.get("error_code").is_some_and(|v| !v.is_null())
                || map.get("status").and_then(Value::as_str).is_some_and(|s| {
                    s.eq_ignore_ascii_case("resource_exhausted") || s.eq_ignore_ascii_case("error")
                })
        }
    };
    if !is_error {
        return LineKind::Normal;
    }
    if json_error_is_usage_limit(map) {
        LineKind::UsageLimit
    } else {
        LineKind::ErrorOther
    }
}

fn parse_http_status(text: &str) -> Option<(u16, &str)> {
    let trimmed = text.trim_start();
    let bytes = trimmed.as_bytes();
    let (digits, rest) = if trimmed.starts_with('(') {
        if bytes.len() < 5 || bytes[4] != b')' {
            return None;
        }
        (&bytes[1..4], &trimmed[5..])
    } else {
        if bytes.len() < 3 {
            return None;
        }
        (&bytes[..3], &trimmed[3..])
    };
    if !digits.iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if let Some(next) = rest.as_bytes().first()
        && !matches!(next, b' ' | b'\t' | b':' | b'-')
    {
        return None;
    }
    let code = std::str::from_utf8(digits).ok()?.parse::<u16>().ok()?;
    Some((code, rest))
}

fn classify_error_tail(tail: &str) -> LineKind {
    let tail = tail.trim_start();
    if tail.starts_with('{')
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(tail)
    {
        return if json_error_is_usage_limit(&map) {
            LineKind::UsageLimit
        } else {
            LineKind::ErrorOther
        };
    }
    if error_message_is_usage_limit(tail) {
        LineKind::UsageLimit
    } else {
        LineKind::ErrorOther
    }
}

fn classify_api_error_tail(tail: &str) -> LineKind {
    if let Some((code, rest)) = parse_http_status(tail) {
        if matches!(code, 429 | 529) {
            return LineKind::UsageLimit;
        }
        return classify_error_tail(rest.trim_start_matches([' ', '\t', ':', '-']));
    }
    classify_error_tail(tail)
}

fn classify_http_line(lower: &str) -> Option<LineKind> {
    for prefix in [
        "http/1.1 429",
        "http/2 429",
        "http 429",
        "http/1.1 529",
        "http/2 529",
        "http 529",
    ] {
        let Some(rest) = lower.strip_prefix(prefix) else {
            continue;
        };
        if let Some(next) = rest.as_bytes().first()
            && is_word_byte(*next)
        {
            continue;
        }
        let trimmed = rest.trim_start();
        if trimmed.is_empty()
            || trimmed
                .strip_prefix(':')
                .is_some_and(|after| after.trim().is_empty() || error_message_is_usage_limit(after))
            || error_message_is_usage_limit(trimmed)
        {
            return Some(LineKind::UsageLimit);
        }
        return None;
    }
    None
}

fn strip_ascii_prefix<'a>(line: &'a str, lower: &str, prefix: &str) -> Option<&'a str> {
    lower.starts_with(prefix).then(|| &line[prefix.len()..])
}

fn is_continuation_hint(lower: &str) -> bool {
    const HINTS: &[&str] = &[
        "resets ",
        "reset at ",
        "reset in ",
        "your limit will reset",
        "limit resets ",
        "try again ",
        "please try again",
        "please upgrade",
        "upgrade your ",
        "to continue, upgrade",
        "http://",
        "https://",
        "see http",
        "visit http",
    ];
    HINTS.iter().any(|prefix| lower.starts_with(prefix))
}

fn plain_limit_line(lower: &str) -> bool {
    let Some(rest) = limit_statement_rest(lower) else {
        return false;
    };
    let rest = rest.trim_start_matches(|c: char| {
        c.is_whitespace() || c.is_ascii_punctuation() || matches!(c, '·' | '•' | '—' | '–' | '…')
    });
    if rest.is_empty() || rest.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    is_continuation_hint(&rest.to_ascii_lowercase())
}

fn classify_plain_line(line: &str) -> LineKind {
    let lower = line.to_ascii_lowercase();
    if let Some(tail) = strip_ascii_prefix(line, &lower, "api error:") {
        return classify_api_error_tail(tail);
    }
    for prefix in ["fatal error:", "fatal:", "error:"] {
        if let Some(tail) = strip_ascii_prefix(line, &lower, prefix) {
            return classify_error_tail(tail);
        }
    }
    for prefix in ["claude ai:", "claude:", "codex:", "agy:"] {
        if let Some(tail) = strip_ascii_prefix(line, &lower, prefix) {
            let trimmed = tail.trim_start();
            let trimmed_lower = trimmed.to_ascii_lowercase();
            if let Some(api_tail) = strip_ascii_prefix(trimmed, &trimmed_lower, "api error:") {
                return classify_api_error_tail(api_tail);
            }
            for nested in ["fatal error:", "fatal:", "error:"] {
                if let Some(nested_tail) = strip_ascii_prefix(trimmed, &trimmed_lower, nested) {
                    return classify_error_tail(nested_tail);
                }
            }
            return classify_error_tail(trimmed);
        }
    }
    if let Some(kind) = classify_http_line(&lower) {
        return kind;
    }
    if plain_limit_line(&lower) {
        return LineKind::UsageLimit;
    }
    if is_continuation_hint(&lower) {
        return LineKind::ContinuationHint;
    }
    LineKind::Normal
}

fn classify_log_line(raw: &str) -> LineKind {
    let cleaned = strip_ansi(raw);
    let line = cleaned.trim_end();
    if line.is_empty() || line.starts_with(' ') || line.starts_with('\t') {
        return LineKind::Normal;
    }
    if line.starts_with('{') {
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(line) else {
            return LineKind::Normal;
        };
        return classify_json_event(&map);
    }
    if let Some(rest) = line.strip_prefix("AGY_ERROR:") {
        return classify_error_tail(rest);
    }
    classify_plain_line(line)
}

fn usage_limit_bytes(bytes: &[u8], truncated_head: bool) -> bool {
    let bytes = if truncated_head {
        let Some(pos) = bytes.iter().position(|b| *b == b'\n') else {
            return false;
        };
        &bytes[pos + 1..]
    } else {
        bytes
    };
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect();
    for line in lines.iter().rev().take(4) {
        match classify_log_line(line) {
            LineKind::UsageLimit => return true,
            LineKind::ErrorOther | LineKind::ContinuationHint => continue,
            LineKind::Normal => return false,
        }
    }
    false
}

fn usage_limit(log: &Path) -> bool {
    const USAGE_LIMIT_TAIL: u64 = 64 * 1024;
    let Ok(mut file) = fs::File::open(log) else {
        return false;
    };
    let len = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let truncated_head = len > USAGE_LIMIT_TAIL;
    if file
        .seek(SeekFrom::Start(len.saturating_sub(USAGE_LIMIT_TAIL)))
        .is_err()
    {
        return false;
    }
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return false;
    }
    usage_limit_bytes(&bytes, truncated_head)
}

fn write_path_line(out: &mut impl Write, label: &[u8], path: &Path) -> io::Result<()> {
    out.write_all(label)?;
    out.write_all(&path_bytes(path))?;
    out.write_all(b"\n")
}

fn run_role(
    run: &mut Run,
    role: Role,
    settings: &[Setting],
    out: &mut impl Write,
    ids: &[Vec<u8>],
    profile: Option<&str>,
) -> io::Result<Result<bool, u8>> {
    let mut tried = Vec::new();
    let mut logs: Vec<PathBuf> = Vec::new();
    let mut round = String::new();
    for setting in settings {
        let agent = setting.agent.clone();
        tried.push(agent.clone());
        let started = match session::start_cruise_role(run, role.session(), setting.clone())? {
            Ok(started) => started,
            Err(code) => return Ok(Err(code)),
        };
        round = started.round.clone();
        session::wait_session_end(run, &started.dir)?;
        let question = run.state().question_pending(&run.issue.root, &started.dir);
        let question_path = issue::value(&started.dir.join("info"), "question").unwrap_or_default();
        let log = started.dir.join("log");
        logs.push(log.clone());
        if let Err(code) = reload(run) {
            return Ok(Err(code));
        }
        if let Some(result) = role_done(run, role, &started.round) {
            step_line(out, role, &run.issue.id, &agent, &started.round, &result)?;
            return Ok(Ok(true));
        }
        if question {
            step_line(out, role, &run.issue.id, &agent, &started.round, "question")?;
            if !question_path.is_empty() {
                writeln!(out, "Question: {question_path}")?;
            }
            let loop_cmd = issue::loop_command(&run.issue, &run.loop_name);
            write!(
                out,
                "Next: the navigator shows the question in {question_path} to the person, then answers it with "
            )?;
            out.write_all(&loop_cmd)?;
            write!(
                out,
                " session answer {} {question_path}, waits with ",
                run.issue.id
            )?;
            out.write_all(&loop_cmd)?;
            write!(out, " session wait {}, then runs ", run.issue.id)?;
            out.write_all(&cruise_command(&run.issue, &run.loop_name, ids, profile))?;
            writeln!(out, " again")?;
            return Ok(Ok(false));
        }
        if usage_limit(&log) {
            step_line(
                out,
                role,
                &run.issue.id,
                &agent,
                &started.round,
                "usage limit",
            )?;
            continue;
        }
        step_line(out, role, &run.issue.id, &agent, &started.round, "not done")?;
        write_path_line(out, b"Log: ", &log)?;
        writeln!(
            out,
            "Next: the navigator shows the log to the person and asks what to do"
        )?;
        return Ok(Ok(false));
    }
    writeln!(
        out,
        "Stop: {} round {}: no agent left; agents tried: {}",
        role.label(),
        round,
        tried.join(", ")
    )?;
    if !logs.is_empty() {
        out.write_all(b"Logs: ")?;
        for (index, log) in logs.iter().enumerate() {
            if index > 0 {
                out.write_all(b", ")?;
            }
            out.write_all(&path_bytes(log))?;
        }
        out.write_all(b"\n")?;
    }
    writeln!(
        out,
        "Next: the navigator shows the logs to the person and asks what to do"
    )?;
    Ok(Ok(false))
}

fn fingerprint_ok(run: &mut Run, out: &mut impl Write) -> io::Result<bool> {
    let rel = format!(
        "{}/review/{}/handoff.md",
        run.issue.docs,
        status::round_name(run.issue.rounds)
    );
    let path = run.issue.root.join(&rel);
    let recorded = if path.is_file() {
        issue::recorded_fingerprint(&path)
    } else {
        None
    };
    let Some(recorded) = recorded else {
        writeln!(out, "Fingerprint mismatch: {rel}")?;
        if path.is_file() {
            writeln!(out, "  handoff: no fingerprint")?;
        } else {
            writeln!(out, "  handoff: missing")?;
        }
        writeln!(
            out,
            "Next: the navigator shows the handoff to the person and asks what to do"
        )?;
        return Ok(false);
    };
    let code = status::recorded(&path, "Worktree")
        .unwrap_or_else(|| path_bytes(&run.issue.root).into_owned());
    let code_path = run.issue.root.join(os_from_bytes(&code));
    if !code_path.is_dir() {
        writeln!(out, "Fingerprint mismatch: {rel}")?;
        out.write_all(b"  worktree: ")?;
        out.write_all(&code)?;
        out.write_all(b" (missing)\n")?;
        writeln!(
            out,
            "Next: the navigator shows the handoff to the person and asks what to do"
        )?;
        return Ok(false);
    }
    let current = match fingerprint::at(&code_path) {
        fingerprint::FingerprintAt::Found(current) => current,
        _ => Vec::new(),
    };
    if recorded == current {
        return Ok(true);
    }
    writeln!(out, "Fingerprint mismatch: {rel}")?;
    out.write_all(b"  handoff: ")?;
    out.write_all(&recorded)?;
    out.write_all(b"\n  worktree: ")?;
    if current.is_empty() {
        out.write_all(b"unavailable")?;
    } else {
        out.write_all(&current)?;
    }
    out.write_all(b"\n")?;
    writeln!(
        out,
        "Next: the navigator shows the handoff and the worktree state to the person and asks what to do"
    )?;
    Ok(false)
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Some((first, rest)) = args.split_first() else {
        return crate::refuse(USAGE, None);
    };
    if first.as_encoded_bytes() != b"cruise" {
        return crate::refuse(USAGE, None);
    }
    let mut ids: Vec<Vec<u8>> = Vec::new();
    let mut profile: Option<String> = None;
    let mut index = 0;
    while index < rest.len() {
        let arg = rest[index].as_encoded_bytes();
        if arg == b"--profile" {
            if profile.is_some() || index + 1 >= rest.len() {
                return crate::refuse(USAGE, None);
            }
            let value = rest[index + 1].as_encoded_bytes();
            if value.is_empty() {
                return crate::refuse(USAGE, None);
            }
            profile = Some(String::from_utf8_lossy(value).into_owned());
            index += 2;
        } else if arg.is_empty() || arg.starts_with(b"-") {
            return crate::refuse(USAGE, None);
        } else {
            ids.push(arg.to_vec());
            index += 1;
        }
    }
    if ids.is_empty() {
        return crate::refuse(USAGE, None);
    }
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let loop_name = issue::loop_name(self_path);
    let project = config::read_project(&root, blt_dir.as_deref());
    if !project.problems.is_empty() {
        let mut message = project.shown.clone();
        message.extend_from_slice(b" is not valid:");
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" config, or corrects the section by hand");
        return Ok(deny(&message, &[project.problems.clone(), next]));
    }
    let file = config::read_loop_file(&root, profile.as_deref().unwrap_or(""));
    if !file.problems.is_empty() {
        let mut message = b"the loop file ".to_vec();
        message.extend_from_slice(&file.path);
        message.extend_from_slice(b" is not valid:");
        let mut lines: Vec<Vec<u8>> = text::lines(&file.problems)
            .map(|line| line.to_vec())
            .collect();
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" config, or corrects the file by hand");
        lines.push(next);
        return Ok(deny(&message, &lines));
    }
    let mut out = io::stdout().lock();
    let mut table: Option<Vec<u8>> = None;
    let mut closed: Vec<(String, report::Stats)> = Vec::new();
    let result = (|| -> io::Result<u8> {
        for id in &ids {
            let id_os = os_from_bytes(id);
            let mut run = match Run::load(&id_os, &here, self_path) {
                Ok(run) => run,
                Err(code) => return Ok(code),
            };
            if let Some(code) = check_running(&run, &mut out)? {
                return Ok(code);
            }
            let mut closed_now = false;
            loop {
                match status::next_step_kind(&run.issue, &run.loop_name) {
                    NextStep::Closed => break,
                    NextStep::Design
                    | NextStep::Arch
                    | NextStep::ContractAudit
                    | NextStep::Other => {
                        let step = status::next_step(&run.issue, &run.loop_name);
                        write_next(&mut out, &step)?;
                        return Ok(0);
                    }
                    NextStep::Dev => {
                        let settings = match role_settings(
                            &run,
                            &mut table,
                            &file,
                            profile.as_deref(),
                            Role::Dev,
                            &ids,
                        ) {
                            Ok(settings) => settings,
                            Err(code) => return Ok(code),
                        };
                        match run_role(
                            &mut run,
                            Role::Dev,
                            &settings,
                            &mut out,
                            &ids,
                            profile.as_deref(),
                        )? {
                            Ok(true) => continue,
                            Ok(false) => return Ok(0),
                            Err(code) => return Ok(code),
                        }
                    }
                    NextStep::Lead => {
                        if !fingerprint_ok(&mut run, &mut out)? {
                            return Ok(0);
                        }
                        let settings = match role_settings(
                            &run,
                            &mut table,
                            &file,
                            profile.as_deref(),
                            Role::Lead,
                            &ids,
                        ) {
                            Ok(settings) => settings,
                            Err(code) => return Ok(code),
                        };
                        match run_role(
                            &mut run,
                            Role::Lead,
                            &settings,
                            &mut out,
                            &ids,
                            profile.as_deref(),
                        )? {
                            Ok(false) => return Ok(0),
                            Err(code) => return Ok(code),
                            Ok(true) => {}
                        }
                        let decision_rel = format!(
                            "{}/review/{}/decision.md",
                            run.issue.docs,
                            status::round_name(run.issue.rounds)
                        );
                        let decision_path = run.issue.root.join(&decision_rel);
                        let verdict = issue::verdict(&decision_path);
                        if verdict == "changes needed" {
                            let counts = issue::tally(&decision_path, "Changes", "change");
                            let counts = if counts.is_empty() {
                                ", 0 changes".to_string()
                            } else {
                                counts
                            };
                            writeln!(out, "Verdict: changes needed{counts}")?;
                            writeln!(out, "Decision: {decision_rel}")?;
                            out.write_all(b"Next: read ")?;
                            out.write_all(decision_rel.as_bytes())?;
                            out.write_all(b", then run ")?;
                            out.write_all(&cruise_command(
                                &run.issue,
                                &run.loop_name,
                                &ids,
                                profile.as_deref(),
                            ))?;
                            writeln!(out, " again")?;
                            return Ok(0);
                        }
                        if verdict == "accepted" {
                            continue;
                        }
                        let step = status::next_step(&run.issue, &run.loop_name);
                        write_next(&mut out, &step)?;
                        return Ok(0);
                    }
                    NextStep::Close | NextStep::Finish => {
                        let settings = match role_settings(
                            &run,
                            &mut table,
                            &file,
                            profile.as_deref(),
                            Role::Closer,
                            &ids,
                        ) {
                            Ok(settings) => settings,
                            Err(code) => return Ok(code),
                        };
                        match run_role(
                            &mut run,
                            Role::Closer,
                            &settings,
                            &mut out,
                            &ids,
                            profile.as_deref(),
                        )? {
                            Ok(true) => {
                                closed_now = true;
                                break;
                            }
                            Ok(false) => return Ok(0),
                            Err(code) => return Ok(code),
                        }
                    }
                }
            }
            if closed_now {
                let report = report::render(&run.issue);
                out.write_all(&report.text)?;
                closed.push((run.issue.id.clone(), report.stats));
            }
        }
        Ok(0)
    })();
    if closed.len() > 1 {
        for (id, stats) in &closed {
            writeln!(out, "{}", stats.line(id))?;
        }
    }
    out.flush()?;
    result
}

#[cfg(test)]
mod tests {
    use super::usage_limit_bytes;

    #[test]
    fn usage_limit_matches_real_agent_limit_messages() {
        assert!(usage_limit_bytes(b"usage limit reached\n", false));
        assert!(usage_limit_bytes(
            b"You've hit your 5-hour limit \xc2\xb7 resets 10:10am (Europe/Warsaw) \xc2\xb7 out of usage credits\n",
            false,
        ));
        assert!(usage_limit_bytes(
            b"You've hit your 5-hour limit \xc2\xb7 resets 8:40pm (Europe/Warsaw)\n",
            false,
        ));
        assert!(usage_limit_bytes(
            br#"API Error: 429 {"type":"error","error":{"type":"rate_limit_error","message":"Too many requests"}}"#,
            false,
        ));
        assert!(usage_limit_bytes(b"API Error: 529 Overloaded\n", false));
        assert!(usage_limit_bytes(
            b"error: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 41m42s.\nAGY_ERROR: {\"short_error\":\"RESOURCE_EXHAUSTED (code 429): Individual quota reached.\",\"status\":\"RESOURCE_EXHAUSTED\",\"error_code\":429}\n",
            false,
        ));
        assert!(usage_limit_bytes(
            br#"{"type":"turn.failed","error":{"message":"You've hit your usage limit for today."}}"#,
            false,
        ));
        assert!(usage_limit_bytes(
            br#"{"type":"result","is_error":true,"result":"RESOURCE_EXHAUSTED: quota exceeded"}"#,
            false,
        ));
        assert!(usage_limit_bytes(
            b"Usage limit reached.\nResets at 3pm.\n",
            false,
        ));
        assert!(usage_limit_bytes(
            b"\x1b[31mError: rate limit exceeded\x1b[0m\n",
            false,
        ));
    }

    #[test]
    fn usage_limit_ignores_quoted_prose_tool_output_and_other_errors() {
        assert!(!usage_limit_bytes(
            b"Read the issue: the next agent is used after a usage limit. I stop here to ask the person first.\n",
            false,
        ));
        assert!(!usage_limit_bytes(
            b"The agent quoted \"usage limit reached\" in its notes.\n",
            false,
        ));
        assert!(!usage_limit_bytes(
            b"usage limit reached\nNow I finished reading the issue.\n",
            false,
        ));
        assert!(!usage_limit_bytes(
            br#"{"type":"item.completed","item":{"type":"command_execution","aggregated_output":"usage limit reached\n"}}"#,
            false,
        ));
        assert!(!usage_limit_bytes(
            br#"{"type":"item.completed","item":{"type":"agent_message","text":"usage limit reached"}}"#,
            false,
        ));
        assert!(!usage_limit_bytes(
            br#"{"type":"result","is_error":false,"result":"usage limit reached"}"#,
            false,
        ));
        assert!(!usage_limit_bytes(b"    usage limit reached\n", false));
        assert!(!usage_limit_bytes(
            b"error[E0425]: cannot find value `usage_limit` in this scope\n",
            false,
        ));
        assert!(!usage_limit_bytes(b"Error: invalid API key\n", false));
        assert!(!usage_limit_bytes(
            br#"API Error: 401 {"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
            false,
        ));
        assert!(!usage_limit_bytes(
            b"AGY_ERROR: {\"status\":\"INVALID_ARGUMENT\",\"error_code\":400}\n",
            false,
        ));
        assert!(!usage_limit_bytes(b"usage limit reached", true));
    }

    #[test]
    fn usage_limit_ignores_agent_prose_that_starts_with_limit_words() {
        assert!(!usage_limit_bytes(
            b"Rate limited requests now get a clear message; I could not finish the handoff.\n",
            false,
        ));
        assert!(!usage_limit_bytes(
            b"Usage limit reached means the agent stops before its handoff.\n",
            false,
        ));
        assert!(usage_limit_bytes(
            b"Claude AI usage limit reached|1765900000\n",
            false,
        ));
        assert!(usage_limit_bytes(
            b"Rate limited. Please try again later.\n",
            false,
        ));
    }

    #[test]
    fn usage_limit_ignores_non_error_json_event_with_limit_words() {
        assert!(!usage_limit_bytes(
            br#"{"type":"agent_message","message":"usage limit reached"}"#,
            false,
        ));
        assert!(!usage_limit_bytes(
            br#"{"type":"agent_message","result":"usage limit reached"}"#,
            false,
        ));
    }
}

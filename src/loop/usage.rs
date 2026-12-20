use serde_json::{Map, Value};
use std::borrow::Cow;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

enum LineKind {
    UsageLimit,
    ErrorOther,
    ContinuationHint,
    Normal,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UsageLimit {
    pub(crate) reset_at: Option<i64>,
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

fn duration_reset_unix(tail: &str, now: i64) -> Option<i64> {
    let rest = tail.strip_prefix("in ")?;
    let digits = rest
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    let amount = rest[..digits].parse::<i64>().ok()?;
    let unit = rest[digits..].trim_start();
    for (word, seconds) in [
        ("minutes", 60),
        ("minute", 60),
        ("seconds", 1),
        ("second", 1),
        ("hours", 3600),
        ("hour", 3600),
    ] {
        if starts_with_phrase(unit, word) {
            return amount.checked_mul(seconds)?.checked_add(now);
        }
    }
    None
}

fn utc_clock_reset_unix(tail: &str, now: i64) -> Option<i64> {
    let pos = tail.find("at ")?;
    let clock = &tail[pos + 3..];
    let bytes = clock.as_bytes();
    if bytes.len() < 8
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || bytes[2] != b':'
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
        || !clock[5..].starts_with(" utc")
    {
        return None;
    }
    let hour = clock[..2].parse::<i64>().ok()?;
    let minute = clock[3..5].parse::<i64>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let day = now.div_euclid(86_400);
    let mut reset = day * 86_400 + hour * 3600 + minute * 60;
    if reset <= now {
        reset += 86_400;
    }
    Some(reset)
}

fn reset_unix(text: &str, now: i64) -> Option<i64> {
    let lower = text.to_ascii_lowercase();
    let pos = lower.find("your limit will reset")?;
    let tail = lower[pos + "your limit will reset".len()..].trim_start();
    if let Some(reset) = duration_reset_unix(tail, now) {
        return Some(reset);
    }
    utc_clock_reset_unix(tail, now)
}

fn usage_limit_result(line: &str, now: i64) -> UsageLimit {
    let line = strip_ansi(line);
    UsageLimit {
        reset_at: reset_unix(&line, now),
    }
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

fn devin_rate_limit_statement(lower: &str) -> bool {
    starts_with_phrase(lower, "agent error: reached free model rate limit")
}

fn error_message_is_usage_limit(text: &str) -> bool {
    let lower = text.trim_start().to_ascii_lowercase();
    if devin_rate_limit_statement(&lower) || starts_with_limit_statement(&lower) {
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

fn pi_error_message_kind(text: &str) -> LineKind {
    let trimmed = text.trim_start();
    if let Some((code, _)) = parse_http_status(trimmed) {
        if code == 529 {
            return LineKind::ErrorOther;
        }
        if code == 429 {
            return LineKind::UsageLimit;
        }
    }
    if matches!(classify_error_tail(trimmed), LineKind::UsageLimit) {
        LineKind::UsageLimit
    } else {
        LineKind::ErrorOther
    }
}

fn pi_final_event_kind(map: &Map<String, Value>) -> Option<LineKind> {
    match map.get("type").and_then(Value::as_str) {
        Some("message_end" | "turn_end" | "message") => {
            let message = map.get("message")?.as_object()?;
            if message.get("role").and_then(Value::as_str) != Some("assistant") {
                return None;
            }
            if message.get("stopReason").and_then(Value::as_str) == Some("error") {
                let text = message
                    .get("errorMessage")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                Some(pi_error_message_kind(text))
            } else {
                Some(LineKind::Normal)
            }
        }
        Some("auto_retry_end") if map.get("success").and_then(Value::as_bool) == Some(false) => {
            let text = map.get("finalError").and_then(Value::as_str).unwrap_or("");
            Some(pi_error_message_kind(text))
        }
        _ => None,
    }
}

fn is_pi_lifecycle_event(map: &Map<String, Value>) -> bool {
    match map.get("type").and_then(Value::as_str) {
        Some("agent_end") => map.get("messages").is_some_and(Value::is_array),
        Some("agent_settled") => map.get("aborted").is_some_and(Value::is_boolean),
        _ => false,
    }
}

fn classify_json_event(map: &Map<String, Value>) -> LineKind {
    if let Some(kind) = pi_final_event_kind(map) {
        return kind;
    }
    if is_pi_lifecycle_event(map) {
        return LineKind::Skip;
    }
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

#[cfg(test)]
fn usage_limit_scan_bytes(bytes: &[u8], truncated_head: bool, now: i64) -> Option<UsageLimit> {
    let bytes = if truncated_head {
        let pos = bytes.iter().position(|b| *b == b'\n')?;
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
            LineKind::UsageLimit => {
                return Some(usage_limit_result(line, now));
            }
            LineKind::ErrorOther | LineKind::ContinuationHint | LineKind::Skip => continue,
            LineKind::Normal => return None,
        }
    }
    None
}

#[cfg(test)]
fn usage_limit_bytes(bytes: &[u8], truncated_head: bool) -> bool {
    usage_limit_scan_bytes(bytes, truncated_head, 0).is_some()
}

struct ReverseLines {
    file: fs::File,
    pos: u64,
    buf: Vec<u8>,
}

impl ReverseLines {
    fn open(path: &Path) -> Option<Self> {
        let file = fs::File::open(path).ok()?;
        let pos = file.metadata().ok()?.len();
        Some(Self {
            file,
            pos,
            buf: Vec::new(),
        })
    }

    fn next_line(&mut self) -> Option<Vec<u8>> {
        const BLOCK: u64 = 64 * 1024;
        loop {
            if let Some(index) = self.buf.iter().rposition(|b| *b == b'\n') {
                let line = self.buf.split_off(index + 1);
                self.buf.pop();
                return Some(line);
            }
            if self.pos == 0 {
                if self.buf.is_empty() {
                    return None;
                }
                return Some(std::mem::take(&mut self.buf));
            }
            let start = self.pos.saturating_sub(BLOCK);
            let mut block = vec![0u8; (self.pos - start) as usize];
            if self.file.seek(SeekFrom::Start(start)).is_err()
                || self.file.read_exact(&mut block).is_err()
            {
                self.pos = 0;
                self.buf.clear();
                return None;
            }
            self.pos = start;
            if let Some(index) = block.iter().rposition(|b| *b == b'\n') {
                let mut line = block.split_off(index + 1);
                block.pop();
                line.extend_from_slice(&self.buf);
                self.buf = block;
                return Some(line);
            }
            block.extend_from_slice(&self.buf);
            self.buf = block;
        }
    }
}

pub(crate) fn usage_limit(log: &Path) -> Option<UsageLimit> {
    let now = billet::clock::unix_now();
    let mut lines = ReverseLines::open(log)?;
    let mut seen = 0;
    while let Some(raw) = lines.next_line() {
        let text = String::from_utf8_lossy(&raw);
        let line = text.trim_end();
        if line.is_empty() {
            continue;
        }
        seen += 1;
        match classify_log_line(line) {
            LineKind::UsageLimit => {
                return Some(usage_limit_result(line, now));
            }
            LineKind::ErrorOther | LineKind::ContinuationHint | LineKind::Skip => {}
            LineKind::Normal => return None,
        }
        if seen >= 4 {
            return None;
        }
    }
    None
}

#[cfg(test)]
fn pi_role_failed_bytes(bytes: &[u8], truncated_head: bool) -> bool {
    let bytes = if truncated_head {
        let Some(pos) = bytes.iter().position(|b| *b == b'\n') else {
            return false;
        };
        &bytes[pos + 1..]
    } else {
        bytes
    };
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines().rev() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(kind) = pi_final_event_kind(&map) {
            return matches!(kind, LineKind::ErrorOther);
        }
    }
    false
}

pub(crate) fn pi_role_failed(log: &Path) -> bool {
    let Some(mut lines) = ReverseLines::open(log) else {
        return false;
    };
    while let Some(raw) = lines.next_line() {
        let text = String::from_utf8_lossy(&raw);
        let line = text.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(kind) = pi_final_event_kind(&map) {
            return matches!(kind, LineKind::ErrorOther);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{
        pi_role_failed, pi_role_failed_bytes, usage_limit, usage_limit_bytes,
        usage_limit_scan_bytes,
    };
    use std::env;
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::process;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_dir(name: &str) -> TestDir {
        let base = env::temp_dir().join("billet-loop-usage-tests");
        fs::create_dir_all(&base).unwrap();
        loop {
            let number = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("{name}-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return TestDir(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", path.display()),
            }
        }
    }

    fn with_large_agent_end(text: &str) -> String {
        let padding = "x".repeat(70_000);
        let mut out = String::new();
        for line in text.lines() {
            if line.contains(r#""type":"agent_end""#) {
                out.push_str(&format!(
                    r#"{{"type":"agent_end","messages":[{{"role":"user","content":"{padding}"}}]}}"#
                ));
            } else {
                out.push_str(line);
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn pi_errors_are_found_before_a_large_agent_end_line() {
        let dir = test_dir("pi-large-agent-end");
        for (name, log, limit, failed) in [
            ("limit", PI_LIMIT, true, false),
            ("401", PI_401, false, true),
            ("529", PI_529, false, true),
            ("done", PI_DONE, false, false),
        ] {
            for (kind, text) in [
                ("small", log.to_string()),
                ("large", with_large_agent_end(log)),
            ] {
                if kind == "large" {
                    assert!(text.len() > 64 * 1024, "{name}");
                }
                let path = dir.0.join(format!("{name}-{kind}"));
                fs::write(&path, text).unwrap();
                assert_eq!(usage_limit(&path).is_some(), limit, "{name} {kind}");
                assert_eq!(pi_role_failed(&path), failed, "{name} {kind}");
            }
        }
    }

    const PI_LIMIT: &str = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"429: {\"message\":\"You've hit your 5-hour limit\",\"type\":\"rate_limit_error\"}"}}
{"type":"turn_end","message":{"role":"assistant","stopReason":"error","errorMessage":"429: {\"message\":\"You've hit your 5-hour limit\",\"type\":\"rate_limit_error\"}"}}
{"type":"agent_end","messages":[]}
{"type":"agent_settled","aborted":false}
"#;

    const PI_401: &str = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"401: {\"error\":{\"message\":\"invalid api key\",\"type\":\"authentication_error\"}}"}}
{"type":"turn_end","message":{"role":"assistant","stopReason":"error","errorMessage":"401: {\"error\":{\"message\":\"invalid api key\",\"type\":\"authentication_error\"}}"}}
{"type":"agent_end","messages":[]}
{"type":"agent_settled","aborted":false}
"#;

    const PI_529: &str = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"529: {\"error\":{\"message\":\"overloaded\",\"type\":\"overloaded_error\"}}"}}
{"type":"turn_end","message":{"role":"assistant","stopReason":"error","errorMessage":"529: {\"error\":{\"message\":\"overloaded\",\"type\":\"overloaded_error\"}}"}}
{"type":"agent_end","messages":[]}
{"type":"agent_settled","aborted":false}
"#;

    const PI_DONE: &str = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"stop","content":[]}}
{"type":"turn_end","message":{"role":"assistant","stopReason":"stop","content":[]}}
{"type":"agent_end","messages":[]}
{"type":"agent_settled","aborted":false}
"#;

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
        assert!(usage_limit_bytes(PI_LIMIT.as_bytes(), false));
        assert!(usage_limit_bytes(
            br#"{"type":"auto_retry_end","success":false,"attempt":3,"finalError":"429: rate_limit_error"}"#,
            false,
        ));
        assert!(usage_limit_bytes(
            b"Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in 11 minutes (at 14:16 UTC).\n",
            false,
        ));
    }

    #[test]
    fn usage_limit_reads_the_devin_reset_time() {
        let minutes = b"Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in 11 minutes (at 14:16 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(minutes, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            Some(1_797_776_160)
        );
        let seconds = b"Error: Agent error: Reached free model rate limit. Your limit will reset in 31 seconds (at 14:21 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(seconds, false, 1_797_776_400).and_then(|limit| limit.reset_at),
            Some(1_797_776_431)
        );
        let clock = b"Error: Agent error: Reached free model rate limit. Your limit will reset at 14:16 UTC.\n";
        assert_eq!(
            usage_limit_scan_bytes(clock, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            Some(1_797_776_160)
        );
        let no_reset = b"Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits.\n";
        assert_eq!(
            usage_limit_scan_bytes(no_reset, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            None
        );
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
        assert!(!usage_limit_bytes(PI_401.as_bytes(), false));
        assert!(!usage_limit_bytes(PI_529.as_bytes(), false));
        assert!(!usage_limit_bytes(PI_DONE.as_bytes(), false));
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
        assert!(!usage_limit_bytes(
            b"The agent says that a free model rate limit resets in 11 minutes and stops at 14:16 UTC.\n",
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
    fn pi_role_failed_flags_only_non_limit_assistant_errors() {
        assert!(pi_role_failed_bytes(PI_401.as_bytes(), false));
        assert!(pi_role_failed_bytes(PI_529.as_bytes(), false));
        assert!(!pi_role_failed_bytes(PI_LIMIT.as_bytes(), false));
        assert!(!pi_role_failed_bytes(PI_DONE.as_bytes(), false));
        let failed_then_done = format!("{PI_401}{PI_DONE}");
        assert!(!pi_role_failed_bytes(failed_then_done.as_bytes(), false));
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

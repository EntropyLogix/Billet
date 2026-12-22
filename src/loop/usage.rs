mod zones;

use serde_json::{Map, Value};
use std::borrow::Cow;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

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

const MAX_JSON_DEPTH: u8 = 6;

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

fn normalize_apostrophes(text: &str) -> Cow<'_, str> {
    if text.contains('\u{2019}') {
        Cow::Owned(text.replace('\u{2019}', "'"))
    } else {
        Cow::Borrowed(text)
    }
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let sb = s.as_bytes();
    let pb = prefix.as_bytes();
    if sb.len() < pb.len() || !sb[..pb.len()].eq_ignore_ascii_case(pb) {
        return None;
    }
    Some(&s[pb.len()..])
}

fn strip_word_prefix_ci<'a>(s: &'a str, word: &str) -> Option<&'a str> {
    let rest = strip_prefix_ci(s, word)?;
    if rest.as_bytes().first().is_some_and(|b| is_word_byte(*b)) {
        return None;
    }
    Some(rest)
}

fn find_phrase_ci(s: &str, phrase: &str, from: usize) -> Option<usize> {
    let sb = s.as_bytes();
    let pb = phrase.as_bytes();
    if pb.is_empty() || from + pb.len() > sb.len() {
        return None;
    }
    let mut i = from;
    while i + pb.len() <= sb.len() {
        if sb[i..i + pb.len()].eq_ignore_ascii_case(pb) {
            let left_ok = i == 0 || !is_word_byte(sb[i - 1]);
            let right_ok = i + pb.len() == sb.len() || !is_word_byte(sb[i + pb.len()]);
            if left_ok && right_ok {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn has_limit_or_quota(rest: &str) -> bool {
    let window = prefix_window(rest, 48);
    has_phrase(window, "limit") || has_phrase(window, "quota")
}

fn compact_duration_reset_unix(rest: &str, recorded_at: i64) -> Option<i64> {
    let mut rest = rest;
    let mut total = 0i64;
    let mut found = false;
    loop {
        rest = rest.trim_start();
        let digits = rest
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            break;
        }
        let amount = rest[..digits].parse::<i64>().ok()?;
        let after_digits = rest[digits..].trim_start();
        let &unit_byte = after_digits.as_bytes().first()?;
        let seconds = match unit_byte.to_ascii_lowercase() {
            b'h' => 3600,
            b'm' => 60,
            b's' => 1,
            _ => return None,
        };
        let remaining = &after_digits[1..];
        if remaining
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        {
            return None;
        }
        total = total.checked_add(amount.checked_mul(seconds)?)?;
        rest = remaining;
        found = true;
    }
    found.then(|| total.checked_add(recorded_at)).flatten()
}

fn parenthesized_utc_clock_reset_unix(
    after_unit: &str,
    recorded_at: i64,
    relative_reset: i64,
) -> Option<i64> {
    let after_open = after_unit.trim_start().strip_prefix('(')?;
    let close = after_open.find(')')?;
    let tail = after_open[..close].trim();
    let rest = strip_word_prefix_ci(tail, "at")?.trim_start();
    let bytes = rest.as_bytes();
    if bytes.len() < 8
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || bytes[2] != b':'
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
        || !bytes[5..].starts_with(b" ")
    {
        return None;
    }
    let zone = rest[5..].trim_start();
    strip_word_prefix_ci(zone, "utc")?;
    let hour = rest[..2].parse::<i64>().ok()?;
    let minute = rest[3..5].parse::<i64>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let day = recorded_at.div_euclid(86_400);
    let base = day
        .checked_mul(86_400)?
        .checked_add(hour.checked_mul(3600)?)?
        .checked_add(minute.checked_mul(60)?)?;
    [base.checked_sub(86_400)?, base, base.checked_add(86_400)?]
        .into_iter()
        .min_by_key(|candidate| candidate.abs_diff(relative_reset))
}

fn duration_reset_unix(tail: &str, recorded_at: i64) -> Option<i64> {
    let rest = strip_word_prefix_ci(tail, "in")?.trim_start();
    if let Some(reset) = compact_duration_reset_unix(rest, recorded_at) {
        return Some(reset);
    }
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
        if let Some(after_unit) = strip_word_prefix_ci(unit, word) {
            let relative_reset = recorded_at.checked_add(amount.checked_mul(seconds)?)?;
            if let Some(reset) =
                parenthesized_utc_clock_reset_unix(after_unit, recorded_at, relative_reset)
            {
                return Some(reset);
            }
            return Some(relative_reset);
        }
    }
    None
}

fn utc_clock_reset_unix(tail: &str, recorded_at: i64) -> Option<i64> {
    let rest = strip_word_prefix_ci(tail, "at")?.trim_start();
    let bytes = rest.as_bytes();
    if bytes.len() < 8
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || bytes[2] != b':'
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
        || !bytes[5..].starts_with(b" ")
    {
        return None;
    }
    let zone = rest[5..].trim_start();
    strip_word_prefix_ci(zone, "utc")?;
    let hour = rest[..2].parse::<i64>().ok()?;
    let minute = rest[3..5].parse::<i64>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let day = recorded_at.div_euclid(86_400);
    let mut reset = day * 86_400 + hour * 3600 + minute * 60;
    if reset <= recorded_at {
        reset += 86_400;
    }
    Some(reset)
}

#[derive(Clone, Debug)]
enum Zone {
    Posix(PosixTz),
}

#[derive(Clone, Debug)]
struct PosixTz {
    std_offset: i32,
    dst: Option<(i32, DstRule, DstRule)>,
}

#[derive(Clone, Copy, Debug)]
struct DstRule {
    kind: DstRuleKind,
    secs: i64,
}

#[derive(Clone, Copy, Debug)]
enum DstRuleKind {
    MonthWeekDay { month: u32, week: u32, day: i64 },
    JulianNoLeap(i64),
    ZeroDay(i64),
}

impl Zone {
    fn offset_at(&self, unix: i64) -> i32 {
        match self {
            Zone::Posix(posix) => posix.offset_at(unix),
        }
    }
}

impl PosixTz {
    fn offset_at(&self, unix: i64) -> i32 {
        let Some((dst_offset, start, end)) = self.dst else {
            return self.std_offset;
        };
        let year = billet::clock::civil_from_days(unix.div_euclid(86_400)).0;
        let start_utc = start.to_utc(year, self.std_offset);
        let end_utc = end.to_utc(year, dst_offset);
        let is_dst = if start_utc <= end_utc {
            unix >= start_utc && unix < end_utc
        } else {
            unix >= start_utc || unix < end_utc
        };
        if is_dst { dst_offset } else { self.std_offset }
    }
}

impl DstRule {
    fn to_utc(self, year: i64, prior_offset: i32) -> i64 {
        let day = match self.kind {
            DstRuleKind::MonthWeekDay { month, week, day } => {
                let first = billet::clock::days_from_civil(year, i64::from(month), 1);
                let first_wd = (first + 4).rem_euclid(7);
                let shift = (day - first_wd).rem_euclid(7);
                let mut target = first + shift + i64::from(week - 1) * 7;
                let dim = i64::from(billet::clock::days_in_month(year, month));
                if week == 5 && target >= first + dim {
                    target -= 7;
                }
                target
            }
            DstRuleKind::JulianNoLeap(j) => {
                let jan1 = billet::clock::days_from_civil(year, 1, 1);
                let leap = billet::clock::days_in_month(year, 2) == 29;
                jan1 + j - 1 + i64::from(leap && j >= 60)
            }
            DstRuleKind::ZeroDay(n) => billet::clock::days_from_civil(year, 1, 1) + n,
        };
        day * 86_400 + self.secs - i64::from(prior_offset)
    }
}

fn parse_posix_name(s: &str) -> Option<&str> {
    if let Some(after) = s.strip_prefix('<') {
        let close = after.find('>')?;
        if close == 0 {
            return None;
        }
        return Some(&after[close + 1..]);
    }
    let len = s.bytes().take_while(|b| b.is_ascii_alphabetic()).count();
    (len >= 1).then(|| &s[len..])
}

fn parse_unsigned(s: &str) -> Option<(i64, &str)> {
    let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    Some((s[..digits].parse::<i64>().ok()?, &s[digits..]))
}

fn parse_hms(s: &str) -> Option<(i64, &str)> {
    let (h, rest) = parse_unsigned(s)?;
    let (m, rest) = if let Some(after) = rest.strip_prefix(':') {
        let (m, rest) = parse_unsigned(after)?;
        if !(0..=59).contains(&m) {
            return None;
        }
        (m, rest)
    } else {
        (0, rest)
    };
    let (sec, rest) = if let Some(after) = rest.strip_prefix(':') {
        let (sec, rest) = parse_unsigned(after)?;
        if !(0..=59).contains(&sec) {
            return None;
        }
        (sec, rest)
    } else {
        (0, rest)
    };
    Some((h.checked_mul(3600)?.checked_add(m * 60 + sec)?, rest))
}

fn parse_posix_offset(s: &str) -> Option<(i32, &str)> {
    let (sign, rest) = if let Some(after) = s.strip_prefix('-') {
        (1i64, after)
    } else if let Some(after) = s.strip_prefix('+') {
        (-1i64, after)
    } else {
        (-1i64, s)
    };
    let (secs, rest) = parse_hms(rest)?;
    if secs > 24 * 3600 + 59 * 60 + 59 {
        return None;
    }
    let offset = i32::try_from(sign * secs).ok()?;
    Some((offset, rest))
}

fn parse_dst_rule(s: &str) -> Option<(DstRule, &str)> {
    let (kind, rest) = if let Some(after) = s.strip_prefix('M') {
        let (month, after) = parse_unsigned(after)?;
        let (week, after) = parse_unsigned(after.strip_prefix('.')?)?;
        let (day, after) = parse_unsigned(after.strip_prefix('.')?)?;
        if !(1..=12).contains(&month) || !(1..=5).contains(&week) || !(0..=6).contains(&day) {
            return None;
        }
        (
            DstRuleKind::MonthWeekDay {
                month: month as u32,
                week: week as u32,
                day,
            },
            after,
        )
    } else if let Some(after) = s.strip_prefix('J') {
        let (j, after) = parse_unsigned(after)?;
        if !(1..=365).contains(&j) {
            return None;
        }
        (DstRuleKind::JulianNoLeap(j), after)
    } else {
        let (n, after) = parse_unsigned(s)?;
        if !(0..=365).contains(&n) {
            return None;
        }
        (DstRuleKind::ZeroDay(n), after)
    };
    let (secs, rest) = if let Some(after) = rest.strip_prefix('/') {
        let (sign, after) = if let Some(tail) = after.strip_prefix('-') {
            (-1i64, tail)
        } else if let Some(tail) = after.strip_prefix('+') {
            (1i64, tail)
        } else {
            (1i64, after)
        };
        let (secs, rest) = parse_hms(after)?;
        (sign * secs, rest)
    } else {
        (2 * 3600, rest)
    };
    Some((DstRule { kind, secs }, rest))
}

fn parse_posix_tz(spec: &str) -> Option<PosixTz> {
    let rest = parse_posix_name(spec)?;
    let (std_offset, rest) = parse_posix_offset(rest)?;
    if rest.is_empty() {
        return Some(PosixTz {
            std_offset,
            dst: None,
        });
    }
    let rest = parse_posix_name(rest)?;
    let (dst_offset, rest) = if rest.is_empty() || rest.starts_with(',') {
        (std_offset.checked_add(3600)?, rest)
    } else {
        parse_posix_offset(rest)?
    };
    let rest = rest.strip_prefix(',')?;
    let (start, rest) = parse_dst_rule(rest)?;
    let (end, rest) = parse_dst_rule(rest.strip_prefix(',')?)?;
    if !rest.is_empty() {
        return None;
    }
    Some(PosixTz {
        std_offset,
        dst: Some((dst_offset, start, end)),
    })
}

fn builtin_zone(name: &str) -> Option<Zone> {
    let index = zones::ZONES
        .binary_search_by(|entry| entry.0.cmp(name))
        .ok()?;
    parse_posix_tz(zones::ZONES[index].1).map(Zone::Posix)
}

fn zone_by_name(name: &str) -> Option<Zone> {
    builtin_zone(name)
}

fn unix_to_local_date(zone: &Zone, unix: i64) -> (i64, u32, u32) {
    let local = unix.saturating_add(i64::from(zone.offset_at(unix)));
    billet::clock::civil_from_days(local.div_euclid(86_400))
}

fn next_local_day(year: i64, month: u32, day: u32) -> (i64, u32, u32) {
    let next = billet::clock::days_from_civil(year, i64::from(month), i64::from(day)) + 1;
    billet::clock::civil_from_days(next)
}

fn local_unix_candidates(
    zone: &Zone,
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<Vec<i64>> {
    if !(1..=12).contains(&month)
        || day < 1
        || day > billet::clock::days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let naive = billet::clock::days_from_civil(year, i64::from(month), i64::from(day))
        .checked_mul(86_400)?
        .checked_add(i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second))?;
    let mut offsets = Vec::new();
    for probe in [
        naive.checked_sub(172_800)?,
        naive.checked_sub(86_400)?,
        naive,
        naive.checked_add(86_400)?,
        naive.checked_add(172_800)?,
    ] {
        let offset = zone.offset_at(probe);
        if !offsets.contains(&offset) {
            offsets.push(offset);
        }
    }
    let mut candidates = Vec::new();
    for offset in offsets {
        let candidate = naive.checked_sub(i64::from(offset))?;
        if zone.offset_at(candidate) == offset && !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    candidates.sort_unstable();
    Some(candidates)
}

fn parse_clock_time(s: &str) -> Option<(u32, u32, u32, &str)> {
    let h_digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if h_digits == 0 || h_digits > 2 {
        return None;
    }
    let hour_raw = s[..h_digits].parse::<u32>().ok()?;
    let after_h = &s[h_digits..];
    let (has_minute, minute, after_num) = if let Some(after_colon) = after_h.strip_prefix(':') {
        let m_digits = after_colon
            .bytes()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if m_digits != 2 {
            return None;
        }
        let minute = after_colon[..2].parse::<u32>().ok()?;
        if minute > 59 {
            return None;
        }
        (true, minute, &after_colon[2..])
    } else {
        (false, 0, after_h)
    };
    let trimmed = after_num.trim_start();
    let meridian = strip_word_prefix_ci(trimmed, "am")
        .map(|rest| (false, rest))
        .or_else(|| strip_word_prefix_ci(trimmed, "pm").map(|rest| (true, rest)));
    if let Some((is_pm, rest)) = meridian {
        if !(1..=12).contains(&hour_raw) {
            return None;
        }
        let hour = match (hour_raw, is_pm) {
            (12, false) => 0,
            (12, true) => 12,
            (h, true) => h + 12,
            (h, false) => h,
        };
        return Some((hour, minute, 0, rest));
    }
    if !has_minute || hour_raw > 23 {
        return None;
    }
    if after_num
        .as_bytes()
        .first()
        .is_some_and(|b| is_word_byte(*b) || *b == b':')
    {
        return None;
    }
    Some((hour_raw, minute, 0, after_num))
}

fn named_zone_clock_reset_unix(tail: &str, recorded_at: i64) -> Option<i64> {
    let rest = strip_word_prefix_ci(tail, "at")
        .map(str::trim_start)
        .unwrap_or(tail);
    let (hour, minute, second, after_time) = parse_clock_time(rest)?;
    let trimmed = after_time.trim_start();
    let after_open = trimmed.strip_prefix('(')?;
    let close = after_open.find(')')?;
    let name = after_open[..close].trim();
    let zone = zone_by_name(name)?;
    let (year, month, day) = unix_to_local_date(&zone, recorded_at);
    let candidates = local_unix_candidates(&zone, year, month, day, hour, minute, second)?;
    if let Some(reset) = candidates
        .iter()
        .copied()
        .find(|&reset| reset >= recorded_at)
    {
        return Some(reset);
    }
    let (ny, nm, nd) = next_local_day(year, month, day);
    local_unix_candidates(&zone, ny, nm, nd, hour, minute, second)?
        .into_iter()
        .next()
}

fn reset_unix_from_text(text: &str, recorded_at: i64) -> Option<i64> {
    for marker in ["your limit will reset", "resets", "reset"] {
        let mut from = 0;
        while let Some(pos) = find_phrase_ci(text, marker, from) {
            let tail = text[pos + marker.len()..].trim_start();
            if let Some(reset) = duration_reset_unix(tail, recorded_at) {
                return Some(reset);
            }
            if let Some(reset) = utc_clock_reset_unix(tail, recorded_at) {
                return Some(reset);
            }
            if let Some(reset) = named_zone_clock_reset_unix(tail, recorded_at) {
                return Some(reset);
            }
            from = pos + marker.len();
        }
    }
    None
}

fn parse_embedded_object(text: &str) -> Option<Map<String, Value>> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with('{') {
        return None;
    }
    match serde_json::from_str::<Value>(trimmed).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

fn retry_after_ms_from_json(map: &Map<String, Value>, depth: u8) -> Option<i64> {
    if depth == 0 {
        return None;
    }
    if let Some(ms) = map.get("retryAfterMs").and_then(Value::as_i64)
        && ms >= 0
    {
        return Some(ms);
    }
    if let Some(err) = map.get("error").and_then(Value::as_object)
        && let Some(ms) = retry_after_ms_from_json(err, depth - 1)
    {
        return Some(ms);
    }
    if let Some(data) = map.get("data").and_then(Value::as_object)
        && let Some(ms) = retry_after_ms_from_json(data, depth - 1)
    {
        return Some(ms);
    }
    if let Some(text) = map.get("message").and_then(Value::as_str)
        && let Some(inner) = parse_embedded_object(text)
        && let Some(ms) = retry_after_ms_from_json(&inner, depth - 1)
    {
        return Some(ms);
    }
    None
}

fn retry_delay_from_json(map: &Map<String, Value>, recorded_at: i64, depth: u8) -> Option<i64> {
    if depth == 0 {
        return None;
    }
    if let Some(delay) = map.get("retryDelay").and_then(Value::as_str)
        && let Some(reset) = compact_duration_reset_unix(delay.trim(), recorded_at)
    {
        return Some(reset);
    }
    if let Some(err) = map.get("error").and_then(Value::as_object)
        && let Some(reset) = retry_delay_from_json(err, recorded_at, depth - 1)
    {
        return Some(reset);
    }
    if let Some(data) = map.get("data").and_then(Value::as_object)
        && let Some(reset) = retry_delay_from_json(data, recorded_at, depth - 1)
    {
        return Some(reset);
    }
    if let Some(details) = map.get("details").and_then(Value::as_array) {
        for detail in details {
            if let Some(detail) = detail.as_object()
                && let Some(reset) = retry_delay_from_json(detail, recorded_at, depth - 1)
            {
                return Some(reset);
            }
        }
    }
    if let Some(text) = map.get("message").and_then(Value::as_str)
        && let Some(inner) = parse_embedded_object(text)
        && let Some(reset) = retry_delay_from_json(&inner, recorded_at, depth - 1)
    {
        return Some(reset);
    }
    None
}

fn collect_error_texts(
    map: &Map<String, Value>,
    include_result: bool,
    depth: u8,
    out: &mut Vec<String>,
) {
    if depth == 0 {
        return;
    }
    let keys: &[&str] = if include_result {
        &["short_error", "message", "detail", "result", "error"]
    } else {
        &["short_error", "message", "detail", "error"]
    };
    for key in keys {
        if let Some(text) = map.get(*key).and_then(Value::as_str) {
            if let Some(inner) = parse_embedded_object(text) {
                collect_error_texts(&inner, false, depth - 1, out);
            } else {
                out.push(text.to_string());
            }
        }
    }
    if let Some(err) = map.get("error").and_then(Value::as_object) {
        collect_error_texts(err, false, depth - 1, out);
    }
    if let Some(data) = map.get("data").and_then(Value::as_object) {
        collect_error_texts(data, false, depth - 1, out);
    }
}

fn reset_from_json(map: &Map<String, Value>, recorded_at: i64) -> Option<i64> {
    if map.get("event").and_then(Value::as_str) == Some("result") {
        let result = map.get("result")?.as_object()?;
        if !result
            .get("status")
            .and_then(Value::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("error"))
        {
            return None;
        }
        return match result.get("error") {
            Some(Value::String(text)) => reset_from_error_tail(text, recorded_at),
            Some(Value::Object(err)) => reset_from_json_error(err, false, recorded_at),
            _ => None,
        };
    }
    if let Some(kind) = pi_final_event_kind(map) {
        if !matches!(kind, LineKind::UsageLimit) {
            return None;
        }
        let text = match map.get("type").and_then(Value::as_str) {
            Some("auto_retry_end") => map.get("finalError").and_then(Value::as_str).unwrap_or(""),
            _ => map
                .get("message")
                .and_then(Value::as_object)
                .and_then(|msg| msg.get("errorMessage"))
                .and_then(Value::as_str)
                .unwrap_or(""),
        };
        return reset_from_error_tail(text, recorded_at);
    }
    let include_result = map.get("type").and_then(Value::as_str) == Some("result")
        && map.get("is_error").and_then(Value::as_bool) == Some(true);
    reset_from_json_error(map, include_result, recorded_at)
}

fn reset_from_json_error(
    map: &Map<String, Value>,
    include_result: bool,
    recorded_at: i64,
) -> Option<i64> {
    if let Some(ms) = retry_after_ms_from_json(map, MAX_JSON_DEPTH) {
        let secs = ms.checked_add(999)?.checked_div(1000)?;
        return recorded_at.checked_add(secs);
    }
    if let Some(reset) = retry_delay_from_json(map, recorded_at, MAX_JSON_DEPTH) {
        return Some(reset);
    }
    let mut parts = Vec::new();
    collect_error_texts(map, include_result, MAX_JSON_DEPTH, &mut parts);
    reset_unix_from_text(&parts.join("\n"), recorded_at)
}

fn reset_from_error_tail(text: &str, recorded_at: i64) -> Option<i64> {
    if let Some(pos) = text.find('{')
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text[pos..])
    {
        return reset_from_json(&map, recorded_at);
    }
    reset_unix_from_text(text, recorded_at)
}

fn usage_limit_result(line: &str, hints: &[String], recorded_at: i64) -> UsageLimit {
    let cleaned = strip_ansi(line);
    let trimmed = cleaned.trim_start();
    let mut reset_at = if trimmed.starts_with('{') {
        match serde_json::from_str::<Value>(trimmed) {
            Ok(Value::Object(map)) => reset_from_json(&map, recorded_at),
            _ => None,
        }
    } else {
        reset_from_error_tail(trimmed, recorded_at)
    };
    if reset_at.is_none() {
        for hint in hints.iter().rev() {
            let hint_clean = strip_ansi(hint);
            if let Some(reset) = reset_unix_from_text(&hint_clean, recorded_at) {
                reset_at = Some(reset);
                break;
            }
        }
    }
    UsageLimit { reset_at }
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
        "your workspace ",
        "your weekly ",
        "your ",
        "individual ",
        "account ",
        "workspace ",
        "organization ",
        "org ",
        "model ",
        "server ",
        "service ",
        "5-hour third-party ",
        "5-hour ",
        "third-party ",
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
        "usage quota has been exceeded",
        "usage quota has been exhausted",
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
        "is out of credits",
        "is out of quota",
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

fn devin_rate_limit_statement_rest(lower: &str) -> Option<&str> {
    const PHRASE: &str = "reached free model rate limit";
    starts_with_phrase(lower, PHRASE).then(|| &lower[PHRASE.len()..])
}

fn is_limit_statement_tail(rest: &str) -> bool {
    let trimmed = rest.trim_start_matches([' ', '\t']);
    trimmed.is_empty()
        || trimmed.strip_prefix(':').is_some_and(|after| {
            limit_statement_rest(after.trim_start()).is_some_and(is_limit_statement_tail)
        })
        || trimmed.starts_with([
            '\n', '\r', '.', '!', ',', ';', '|', '(', ')', '·', '•', '—', '–', '…',
        ])
        || strip_word_prefix_ci(trimmed, "for").is_some()
        || is_continuation_hint(trimmed)
}

fn error_message_is_usage_limit(text: &str) -> bool {
    let lower = normalize_apostrophes(text.trim_start()).to_ascii_lowercase();
    let lower = lower
        .strip_prefix("agent error:")
        .map(str::trim_start)
        .unwrap_or(&lower);
    devin_rate_limit_statement_rest(lower)
        .or_else(|| limit_statement_rest(lower))
        .is_some_and(is_limit_statement_tail)
}

fn json_object_is_usage_limit(map: &Map<String, Value>, depth: u8) -> bool {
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
                    | "provider.rate-limit"
                    | "insufficient_quota"
                    | "usage_limit_exceeded"
                    | "quota_exceeded"
                    | "resource_exhausted"
            )
        }) {
            return true;
        }
    }
    for key in ["error_code", "status_code", "http_status", "status", "code"] {
        if let Some(value) = map.get(key)
            && (matches!(value.as_i64(), Some(429)) || matches!(value.as_str(), Some("429")))
        {
            return true;
        }
    }
    for key in ["message", "short_error", "result", "detail", "error"] {
        if let Some(text) = map.get(key).and_then(Value::as_str) {
            if error_message_is_usage_limit(text) {
                return true;
            }
            if depth > 0
                && let Some(inner) = parse_embedded_object(text)
                && json_error_is_usage_limit_depth(&inner, depth - 1)
            {
                return true;
            }
        }
    }
    false
}

fn json_error_is_usage_limit_depth(map: &Map<String, Value>, depth: u8) -> bool {
    if depth == 0 {
        return false;
    }
    if json_object_is_usage_limit(map, depth) {
        return true;
    }
    if let Some(data) = map.get("data").and_then(Value::as_object)
        && json_object_is_usage_limit(data, depth - 1)
    {
        return true;
    }
    if let Some(err) = map.get("error").and_then(Value::as_object) {
        return json_error_is_usage_limit_depth(err, depth - 1);
    }
    false
}

fn json_error_is_usage_limit(map: &Map<String, Value>) -> bool {
    json_error_is_usage_limit_depth(map, MAX_JSON_DEPTH)
}

fn pi_error_message_kind(text: &str) -> LineKind {
    let trimmed = text.trim_start();
    if let Some((code, rest)) = parse_http_status(trimmed) {
        if code == 529 {
            return LineKind::ErrorOther;
        }
        if code == 429 {
            return LineKind::UsageLimit;
        }
        return classify_error_tail(rest.trim_start_matches([' ', '\t', ':', '-']));
    }
    let tail = strip_prefix_ci(trimmed, "error:")
        .map(str::trim_start)
        .unwrap_or(trimmed);
    classify_error_tail(tail)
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
    if map.get("event").and_then(Value::as_str) == Some("result") {
        let Some(result) = map.get("result").and_then(Value::as_object) else {
            return LineKind::Normal;
        };
        if !result
            .get("status")
            .and_then(Value::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("error"))
        {
            return LineKind::Normal;
        }
        return match result.get("error") {
            Some(Value::String(text)) => {
                if error_message_is_usage_limit(text) {
                    LineKind::UsageLimit
                } else {
                    LineKind::ErrorOther
                }
            }
            Some(Value::Object(err)) => {
                if json_error_is_usage_limit(err) {
                    LineKind::UsageLimit
                } else {
                    LineKind::ErrorOther
                }
            }
            _ => LineKind::ErrorOther,
        };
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
        if code == 429 {
            return LineKind::UsageLimit;
        }
        return classify_error_tail(rest.trim_start_matches([' ', '\t', ':', '-']));
    }
    classify_error_tail(tail)
}

fn classify_http_line(lower: &str) -> Option<LineKind> {
    for prefix in ["http/1.1 429", "http/2 429", "http 429"] {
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
    let lower = normalize_apostrophes(line).to_ascii_lowercase();
    if let Some(tail) = strip_ascii_prefix(line, &lower, "api error:") {
        return classify_api_error_tail(tail);
    }
    for prefix in ["fatal error:", "fatal:", "error:"] {
        if let Some(tail) = strip_ascii_prefix(line, &lower, prefix) {
            return classify_error_tail(tail);
        }
    }
    for prefix in [
        "claude ai:",
        "claude:",
        "codex:",
        "agy:",
        "opencode:",
        "devin:",
        "pi:",
    ] {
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

fn is_agy_error_result(line: &str) -> bool {
    let trimmed = line.trim_start();
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) else {
        return false;
    };
    map.get("event").and_then(Value::as_str) == Some("result")
        && map
            .get("result")
            .and_then(Value::as_object)
            .and_then(|result| result.get("status"))
            .and_then(Value::as_str)
            .is_some_and(|status| status.eq_ignore_ascii_case("error"))
}

fn recorded_time(log: &Path, now: i64) -> i64 {
    if let Some(ended) = log
        .parent()
        .and_then(|dir| crate::issue::value(&dir.join("info"), "ended"))
        .and_then(|text| billet::clock::parse_unix(&text))
    {
        return ended.min(now);
    }
    if let Ok(modified) = fs::metadata(log).and_then(|meta| meta.modified())
        && let Ok(duration) = modified.duration_since(UNIX_EPOCH)
        && let Ok(secs) = i64::try_from(duration.as_secs())
    {
        return secs.min(now);
    }
    now
}

#[cfg(test)]
fn usage_limit_scan_bytes_at(
    bytes: &[u8],
    truncated_head: bool,
    recorded_at: i64,
) -> Option<UsageLimit> {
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
    let mut hints = Vec::new();
    for line in lines.iter().rev().take(4) {
        match classify_log_line(line) {
            LineKind::UsageLimit => {
                return Some(usage_limit_result(line, &hints, recorded_at));
            }
            LineKind::ContinuationHint => hints.push((*line).to_string()),
            LineKind::ErrorOther => {
                if is_agy_error_result(line) {
                    return None;
                }
            }
            LineKind::Skip => continue,
            LineKind::Normal => return None,
        }
    }
    None
}

#[cfg(test)]
fn usage_limit_scan_bytes(bytes: &[u8], truncated_head: bool, now: i64) -> Option<UsageLimit> {
    usage_limit_scan_bytes_at(bytes, truncated_head, now)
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
    let recorded_at = recorded_time(log, now);
    let mut lines = ReverseLines::open(log)?;
    let mut seen = 0;
    let mut hints = Vec::new();
    while let Some(raw) = lines.next_line() {
        let text = String::from_utf8_lossy(&raw);
        let line = text.trim_end();
        if line.is_empty() {
            continue;
        }
        seen += 1;
        match classify_log_line(line) {
            LineKind::UsageLimit => {
                return Some(usage_limit_result(line, &hints, recorded_at));
            }
            LineKind::ContinuationHint => hints.push(line.to_string()),
            LineKind::ErrorOther => {
                if is_agy_error_result(line) {
                    return None;
                }
            }
            LineKind::Skip => {}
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
        builtin_zone, parse_posix_tz, pi_role_failed, pi_role_failed_bytes, usage_limit,
        usage_limit_bytes, usage_limit_scan_bytes, usage_limit_scan_bytes_at, zones,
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
        assert!(!usage_limit_bytes(b"API Error: 529 Overloaded\n", false));
        assert!(!usage_limit_bytes(
            b"API Error: Repeated 529 Overloaded errors. The API is at capacity \xe2\x80\x94 this is usually temporary. Try again in a moment. If it persists, check https://status.claude.com.\n",
            false,
        ));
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
    fn usage_limit_matches_the_narrowed_catalog() {
        for message in [
            "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits",
            "You've hit your 5-hour limit · resets 10:40am (Europe/Warsaw)",
            "You've hit your 5-hour limit · resets 11pm (Europe/Warsaw) · out of usage credits",
            "You've hit your 5-hour limit · resets 12pm (Europe/Warsaw)",
            "You've hit your 5-hour limit · resets 1:40am (Europe/Warsaw)",
            r#"{"type":"error","message":"Your workspace is out of credits. Add credits to continue."}"#,
            r#"{"type":"turn.failed","error":{"message":"Your workspace is out of credits. Add credits to continue."}}"#,
            r#"{"type":"error","message":"Your workspace is out of credits. Ask your workspace owner to refill in order to continue."}"#,
            r#"{"type":"turn.failed","error":{"message":"Your workspace is out of credits. Ask your workspace owner to refill in order to continue."}}"#,
            "error: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h23m12s.",
            "error: 5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in 4h51m48s. (response may be truncated)",
            "Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in 11 minutes (at 14:16 UTC).",
            "Error: Agent error: Your weekly usage quota has been exhausted. Visit https://app.devin.ai/settings/usage to purchase on-demand usage or turn on auto-reload.",
            r#"{"type":"error","error":{"type":"provider.rate-limit","message":"This request would exceed your organization's rate limit of 40,000 input tokens per minute.","status":429,"retryAfterMs":36000}}"#,
            r#"{"type":"error","error":{"type":"provider.rate-limit","message":"This request would exceed your organization's rate limit of 40,000 input tokens per minute."}}"#,
            r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"Error: {\"error\":{\"message\":\"{\\\"error\\\":{\\\"code\\\":429,\\\"message\\\":\\\"You exceeded your current quota, please check your plan and billing details.\\\",\\\"status\\\":\\\"RESOURCE_EXHAUSTED\\\",\\\"details\\\":[{\\\"@type\\\":\\\"type.googleapis.com/google.rpc.RetryInfo\\\",\\\"retryDelay\\\":\\\"36s\\\"}]}}\",\"code\":429,\"status\":\"Too Many Requests\"}}"}}"#,
            r#"{"event":"result","result":{"status":"ERROR","response":"","error":"Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h23m12s."}}"#,
        ] {
            assert!(usage_limit_bytes(message.as_bytes(), false), "{message}");
        }
        assert!(usage_limit_bytes(PI_LIMIT.as_bytes(), false));
    }

    #[test]
    fn usage_limit_reads_agy_final_result_only_when_error() {
        let now = 1_797_775_500;
        let full = concat!(
            "{\"event\":\"step_update\",\"step_update\":{\"state\":\"DONE\",\"step_type\":\"error_message\"}}\n",
            "error: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h23m12s.\n",
            "AGY_ERROR: {\"short_error\":\"RESOURCE_EXHAUSTED (code 429): Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h23m12s.\",\"status\":\"RESOURCE_EXHAUSTED\",\"error_code\":429}\n",
            "{\"event\":\"result\",\"result\":{\"conversation_id\":\"c1\",\"status\":\"ERROR\",\"response\":\"\",\"error\":\"Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h23m12s.\",\"finished_reason\":\"error\"}}\n",
        );
        assert_eq!(
            usage_limit_scan_bytes(full.as_bytes(), false, now).and_then(|limit| limit.reset_at),
            Some(1_797_784_092)
        );
        let third_party = concat!(
            "{\"event\":\"step_update\",\"step_update\":{\"state\":\"DONE\",\"step_type\":\"error_message\"}}\n",
            "error: 5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in 4h51m48s. (response may be truncated)\n",
            "AGY_ERROR: {\"short_error\":\"RESOURCE_EXHAUSTED (code 429): 5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in 4h51m48s.\",\"status\":\"RESOURCE_EXHAUSTED\",\"error_code\":429}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"I'll wait.\",\"error\":\"5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in 4h51m48s. (response may be truncated)\"}}\n",
        );
        assert_eq!(
            usage_limit_scan_bytes(third_party.as_bytes(), false, now)
                .and_then(|limit| limit.reset_at),
            Some(1_797_793_008)
        );
        for non_limit in [
            "error: Individual quota reached. Resets in 2h23m12s.\n{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"error\":\"Permission denied\"}}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"SUCCESS\",\"response\":\"Individual quota reached. Resets in 2h23m12s.\",\"error\":\"\"}}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"usage limit reached. Resets in 10s.\",\"error\":\"Permission denied\"}}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"\",\"error\":\"Request timed out\"}}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"usage limit reached\"}}\n",
        ] {
            assert!(
                usage_limit_scan_bytes(non_limit.as_bytes(), false, now).is_none(),
                "{non_limit}"
            );
        }
    }

    #[test]
    fn usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones() {
        let now = 1_797_753_600;
        for (line, ts, expected) in [
            (
                "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits\n",
                now,
                Some(1_797_757_800),
            ),
            (
                "You've hit your 5-hour limit · resets 11pm (Europe/Warsaw) · out of usage credits\n",
                now,
                Some(1_797_804_000),
            ),
            (
                "You've hit your 5-hour limit · resets 12pm (Europe/Warsaw)\n",
                now,
                Some(1_797_764_400),
            ),
            (
                "You've hit your 5-hour limit · resets 1:40am (Europe/Warsaw)\n",
                now,
                Some(1_797_813_600),
            ),
            (
                "You've hit your 5-hour limit · resets 12am (Europe/Warsaw)\n",
                now,
                Some(1_797_807_600),
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw)\n",
                1_784_098_800,
                Some(1_784_103_000),
            ),
            (
                "You've hit your 5-hour limit · resets 2:50am (Europe/Warsaw)\n",
                1_792_890_000,
                Some(1_792_893_000),
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits\n",
                1_797_757_800,
                Some(1_797_757_800),
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits\n",
                1_797_757_801,
                Some(1_797_844_200),
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw)\n",
                1_784_103_000,
                Some(1_784_103_000),
            ),
            (
                "You've hit your 5-hour limit · resets 2:50am (Europe/Warsaw)\n",
                1_792_889_400,
                Some(1_792_889_400),
            ),
            (
                "You've hit your 5-hour limit · resets 2:50am (Europe/Warsaw)\n",
                1_792_893_000,
                Some(1_792_893_000),
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (No/SuchZone)\n",
                now,
                None,
            ),
            (
                "You've hit your 5-hour limit · resets 10:10am (America/Nowhere)\n",
                now,
                None,
            ),
        ] {
            let got = usage_limit_scan_bytes(line.as_bytes(), false, ts)
                .expect(line)
                .reset_at;
            assert_eq!(got, expected, "{line}");
        }
        let warsaw = builtin_zone("Europe/Warsaw").expect("warsaw builtin");
        assert_eq!(warsaw.offset_at(1_792_889_999), 7200);
        assert_eq!(warsaw.offset_at(1_792_890_000), 3600);
        assert!(builtin_zone("America/Nowhere").is_none());
        assert!(builtin_zone("No/SuchZone").is_none());
    }

    #[test]
    fn builtin_zones_parse_every_rule() {
        assert_eq!(zones::ZONES.len(), 598);
        assert!(zones::ZONES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (name, rule) in zones::ZONES {
            assert!(parse_posix_tz(rule).is_some(), "{name}: {rule}");
            assert!(builtin_zone(name).is_some(), "{name}");
        }
        let reference = 1_800_000_000;
        for (name, same_as) in [
            ("US/Pacific", "America/Los_Angeles"),
            ("Asia/Calcutta", "Asia/Kolkata"),
            ("UTC", "Etc/UTC"),
        ] {
            let zone = builtin_zone(name).expect(name);
            let other = builtin_zone(same_as).expect(same_as);
            assert_eq!(zone.offset_at(reference), other.offset_at(reference));
        }
        assert!(builtin_zone("No/SuchZone").is_none());
    }

    #[test]
    fn parse_posix_tz_reads_all_footer_forms() {
        let kathmandu = parse_posix_tz("<+0545>-5:45").expect("angle name and minutes");
        assert_eq!(kathmandu.offset_at(1_800_000_000), 20_700);
        let no_dst = parse_posix_tz("IST-5:30").expect("no summer time");
        assert_eq!(no_dst.offset_at(1_800_000_000), 19_800);
        let utc = parse_posix_tz("UTC0").expect("utc");
        assert_eq!(utc.offset_at(1_800_000_000), 0);
        let sydney = parse_posix_tz("AEST-10AEDT,M10.1.0,M4.1.0/3").expect("southern");
        assert_eq!(sydney.offset_at(1_799_971_200), 39_600);
        assert_eq!(sydney.offset_at(1_815_609_600), 36_000);
        let nuuk = parse_posix_tz("<-02>2<-01>,M3.5.0/-1,M10.5.0/0").expect("negative time");
        assert_eq!(nuuk.offset_at(1_774_745_999), -7_200);
        assert_eq!(nuuk.offset_at(1_774_746_000), -3_600);
        let jerusalem = parse_posix_tz("IST-2IDT,M3.4.4/26,M10.5.0").expect("over 24 hours");
        assert_eq!(jerusalem.offset_at(1_774_569_599), 7_200);
        assert_eq!(jerusalem.offset_at(1_774_569_600), 10_800);
    }

    #[test]
    fn builtin_zones_read_written_summer_offsets() {
        for (name, january, july) in [
            ("Australia/Lord_Howe", 39_600, 37_800),
            ("Antarctica/Troll", 0, 7_200),
        ] {
            let zone = builtin_zone(name).expect(name);
            assert_eq!(zone.offset_at(1_800_000_000), january, "{name} January");
            assert_eq!(zone.offset_at(1_815_600_000), july, "{name} July");
        }
    }

    #[test]
    fn usage_limit_reads_reset_clocks_in_multiple_zones_and_seasons() {
        for (zone, recorded_at, expected) in [
            ("America/New_York", 1_799_991_000, 1_800_025_800),
            ("America/New_York", 1_815_625_800, 1_815_660_600),
            ("America/Los_Angeles", 1_800_001_800, 1_800_036_600),
            ("America/Los_Angeles", 1_815_636_600, 1_815_671_400),
            ("Europe/London", 1_799_973_000, 1_800_007_800),
            ("Europe/London", 1_815_607_800, 1_815_642_600),
            ("Asia/Kolkata", 1_799_953_200, 1_799_988_000),
            ("Asia/Kolkata", 1_815_591_600, 1_815_626_400),
            ("Asia/Kathmandu", 1_799_952_300, 1_799_987_100),
            ("Asia/Kathmandu", 1_815_590_700, 1_815_625_500),
            ("Australia/Sydney", 1_799_933_400, 1_799_968_200),
            ("Australia/Sydney", 1_815_575_400, 1_815_610_200),
            ("America/Sao_Paulo", 1_799_983_800, 1_800_018_600),
            ("America/Sao_Paulo", 1_815_622_200, 1_815_657_000),
            ("UTC", 1_799_973_000, 1_800_007_800),
            ("UTC", 1_815_611_400, 1_815_646_200),
        ] {
            let line = format!("You've hit your 5-hour limit · resets 10:10am ({zone})\n");
            let got = usage_limit_scan_bytes(line.as_bytes(), false, recorded_at)
                .expect(&line)
                .reset_at;
            assert_eq!(got, Some(expected), "{line}");
        }
    }

    #[test]
    fn usage_limit_reads_reset_clock_on_zone_change_days() {
        for (zone, clock, recorded_at, expected) in [
            ("America/New_York", "4:00am", 1_805_004_000, 1_805_011_200),
            ("America/New_York", "4:00am", 1_825_563_600, 1_825_578_000),
            ("Australia/Sydney", "10:10am", 1_806_764_400, 1_806_797_400),
            ("Australia/Sydney", "10:10am", 1_822_489_200, 1_822_518_600),
        ] {
            let line = format!("You've hit your 5-hour limit · resets {clock} ({zone})\n");
            let got = usage_limit_scan_bytes(line.as_bytes(), false, recorded_at)
                .expect(&line)
                .reset_at;
            assert_eq!(got, Some(expected), "{line}");
        }
    }

    #[test]
    fn usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access() {
        let now = 1_797_753_600;
        let with_wait = r#"{"type":"error","error":{"type":"provider.rate-limit","message":"This request would exceed your organization's rate limit of 40,000 input tokens per minute.","status":429,"retryAfterMs":36000}}"#;
        assert_eq!(
            usage_limit_scan_bytes(with_wait.as_bytes(), false, now)
                .and_then(|limit| limit.reset_at),
            Some(1_797_753_636)
        );
        let rounded = r#"{"type":"error","error":{"type":"provider.rate-limit","message":"Rate limit hit","retryAfterMs":36001}}"#;
        assert_eq!(
            usage_limit_scan_bytes(rounded.as_bytes(), false, now).and_then(|limit| limit.reset_at),
            Some(1_797_753_637)
        );
        let zero_wait = r#"{"type":"error","error":{"type":"provider.rate-limit","message":"Rate limit hit","retryAfterMs":0}}"#;
        assert_eq!(
            usage_limit_scan_bytes(zero_wait.as_bytes(), false, now)
                .and_then(|limit| limit.reset_at),
            Some(now)
        );
        let without_wait = r#"{"type":"error","error":{"type":"provider.rate-limit","message":"This request would exceed your organization's rate limit of 40,000 input tokens per minute."}}"#;
        assert_eq!(
            usage_limit_scan_bytes(without_wait.as_bytes(), false, now).map(|limit| limit.reset_at),
            Some(None)
        );
        let go_access = r#"{"type":"error","error":{"type":"provider.go-access","message":"Your subscription does not include Go access."}}"#;
        assert!(usage_limit_scan_bytes(go_access.as_bytes(), false, now).is_none());
    }

    #[test]
    fn usage_limit_reads_pi_retry_delay_through_both_json_layers() {
        let now = 1_797_775_500;
        let double_encoded = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"Error: {\"error\":{\"message\":\"{\\\"error\\\":{\\\"code\\\":429,\\\"message\\\":\\\"You exceeded your current quota, please check your plan and billing details.\\\",\\\"status\\\":\\\"RESOURCE_EXHAUSTED\\\",\\\"details\\\":[{\\\"@type\\\":\\\"type.googleapis.com/google.rpc.RetryInfo\\\",\\\"retryDelay\\\":\\\"36s\\\"}]}}\",\"code\":429,\"status\":\"Too Many Requests\"}}"}}"#;
        assert_eq!(
            usage_limit_scan_bytes(double_encoded.as_bytes(), false, now)
                .and_then(|limit| limit.reset_at),
            Some(1_797_775_536)
        );
        let direct = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"429: {\"error\":{\"code\":429,\"message\":\"You exceeded your current quota, please check your plan and billing details.\",\"status\":\"Too Many Requests\",\"details\":[{\"@type\":\"type.googleapis.com/google.rpc.RetryInfo\",\"retryDelay\":\"36s\"}]}}"}}"#;
        assert_eq!(
            usage_limit_scan_bytes(direct.as_bytes(), false, now).and_then(|limit| limit.reset_at),
            Some(1_797_775_536)
        );
    }

    #[test]
    fn usage_limit_keeps_recorded_deadline_on_replay() {
        let recorded = 1_797_753_600;
        let after_expiry = recorded + 86_400;
        let agy = b"error: Individual quota reached. Resets in 2h23m12s.\n";
        assert_eq!(
            usage_limit_scan_bytes_at(agy, false, recorded).and_then(|limit| limit.reset_at),
            Some(1_797_762_192)
        );
        let claude = "You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits\n";
        assert_eq!(
            usage_limit_scan_bytes_at(claude.as_bytes(), false, recorded)
                .and_then(|limit| limit.reset_at),
            Some(1_797_757_800)
        );
        let dir = test_dir("replay-info");
        let log = dir.0.join("log");
        fs::write(&log, agy).unwrap();
        fs::write(dir.0.join("info"), "ended=2026-12-20T08:00:00Z\n").unwrap();
        assert_eq!(super::recorded_time(&log, after_expiry), 1_797_753_600);
        let dir_mtime = test_dir("replay-mtime");
        let log_mtime = dir_mtime.0.join("log");
        fs::write(&log_mtime, agy).unwrap();
        fs::File::options()
            .write(true)
            .open(&log_mtime)
            .unwrap()
            .set_modified(
                std::time::UNIX_EPOCH
                    + std::time::Duration::from_secs(u64::try_from(recorded).unwrap()),
            )
            .unwrap();
        assert_eq!(
            super::recorded_time(&log_mtime, after_expiry),
            1_797_753_600
        );
        assert_eq!(
            super::recorded_time(&log_mtime, 1_797_750_000),
            1_797_750_000
        );
    }

    #[test]
    fn usage_limit_reads_compact_reset_durations() {
        let message = b"error: Individual quota reached. Resets in 2h23m12s.\n";
        assert_eq!(
            usage_limit_scan_bytes(message, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            Some(1_797_784_092)
        );
        let message = b"error: Individual quota reached. Resets in 41m42s.\n";
        assert_eq!(
            usage_limit_scan_bytes(message, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            Some(1_797_778_002)
        );
        let bad_unit = b"Error: Individual quota reached. Resets in 2 months.\n";
        assert_eq!(
            usage_limit_scan_bytes(bad_unit, false, 1_797_775_500).map(|limit| limit.reset_at),
            Some(None)
        );
    }

    #[test]
    fn usage_limit_reads_the_devin_reset_time() {
        let minutes = b"Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in 11 minutes (at 14:16 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(minutes, false, 1_797_775_500).and_then(|limit| limit.reset_at),
            Some(1_797_776_160)
        );
        let seconds_with_utc = b"Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in 33 seconds (at 14:21 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(seconds_with_utc, false, 1_797_776_366)
                .and_then(|limit| limit.reset_at),
            Some(1_797_776_460)
        );
        let ended_at_reset = b"Error: Agent error: Reached free model rate limit. Your limit will reset in 1 second (at 14:21 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(ended_at_reset, false, 1_797_776_460)
                .and_then(|limit| limit.reset_at),
            Some(1_797_776_460)
        );
        let rollover = b"Error: Agent error: Reached free model rate limit. Your limit will reset in 12 minutes (at 00:01 UTC).\n";
        assert_eq!(
            usage_limit_scan_bytes(rollover, false, 1_797_810_480).and_then(|limit| limit.reset_at),
            Some(1_797_811_260)
        );
        let duration_only = b"Error: Agent error: Reached free model rate limit. Your limit will reset in 31 seconds.\n";
        assert_eq!(
            usage_limit_scan_bytes(duration_only, false, 1_797_776_400)
                .and_then(|limit| limit.reset_at),
            Some(1_797_776_431)
        );
        let duration_with_trace = b"Error: Agent error: Reached free model rate limit. Your limit will reset in 11 minutes (trace ID: abc).\n";
        assert_eq!(
            usage_limit_scan_bytes(duration_with_trace, false, 1_797_775_500)
                .and_then(|limit| limit.reset_at),
            Some(1_797_776_160)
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
    fn usage_limit_rejects_quota_and_spend_mentions_in_failures() {
        for message in [
            "Error: Quota exceeded check failed: permission denied.\n",
            "Error: Usage limit reached check failed: permission denied.\n",
            "Error: Rate limit exceeded error handler crashed.\n",
            "Error: Agent error: Reached free model rate limit check failed: permission denied.\n",
            "Error: Agent error: Your weekly usage quota has been exhausted check failed: permission denied.\n",
            "Error: Out of credits check failed: timeout.\n",
            "Error: RESOURCE_EXHAUSTED check failed: permission denied.\n",
            r#"{"type":"turn.failed","error":{"message":"Quota exceeded check failed: permission denied."}}"#,
            r#"{"type":"turn.failed","error":{"message":"Quota exceeded: false; startup failed: permission denied."}}"#,
            r#"{"event":"result","result":{"status":"ERROR","error":"Quota exceeded check failed: permission denied."}}"#,
            "Error: Could not check if quota exceeded: permission denied.\n",
            r#"{"type":"turn.failed","error":{"message":"Your request failed because the API key is invalid, not because quota exceeded."}}"#,
            "Error: Could not check if project spend cap exceeded: permission denied.\n",
            "Error: Your request failed because the API key is invalid, not because you reached the spend limit.\n",
            "Error: could not read the spend limit: permission denied.\n",
            "Error: could not update your spend cap: permission denied.\n",
            "Error: invalid spend limit setting.\n",
            "Error: Agent error: Provider refusal: This request was flagged by OpenAI's cyber policy.\n",
            "Error: You've reached the spend page.\n",
            "{\"type\":\"turn.failed\",\"error\":{\"message\":\"could not read the spend limit: permission denied.\"}}\n",
            "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"usage limit reached\",\"error\":\"could not read the spend limit: permission denied.\"}}\n",
            "{\"type\":\"error\",\"error\":{\"name\":\"APIError\",\"data\":{\"message\":\"Invalid API key\",\"statusCode\":401}}}\n",
        ] {
            assert!(!usage_limit_bytes(message.as_bytes(), false), "{message}");
        }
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
    fn usage_limit_reads_pi_errors_with_a_status_before_the_json() {
        let event = |message: &str| {
            format!(
                "{}\n",
                serde_json::json!({"type":"turn_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":message}})
            )
        };
        let balance = event(
            r#"402: {"message":"Insufficient Balance (request_id: 817fe859-f80e-49be-b1ee-ae6fe4380e06)","type":"insufficient_balance_error","param":null,"code":"insufficient_balance_error"}"#,
        );
        assert!(usage_limit_bytes(balance.as_bytes(), false));
        assert!(!pi_role_failed_bytes(balance.as_bytes(), false));
        for other in [
            r#"402: {"message":"Payment method was declined","type":"payment_error"}"#,
            r#"500: {"message":"Insufficient balance check failed","type":"server_error"}"#,
            r#"529: {"message":"Overloaded","type":"overloaded_error"}"#,
        ] {
            let event = event(other);
            assert!(!usage_limit_bytes(event.as_bytes(), false), "{other}");
            assert!(pi_role_failed_bytes(event.as_bytes(), false), "{other}");
        }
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

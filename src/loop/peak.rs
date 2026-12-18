use crate::json::J;

const DAY_NAMES: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Peak {
    blocks: Vec<PeakBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PeakBlock {
    days: u8,
    ranges: Vec<(u16, u16)>,
}

impl Peak {
    pub(crate) fn from_json(prefix: &str, value: &J, out: &mut Vec<String>) -> Option<Peak> {
        let start = out.len();
        let items = match value {
            J::Arr(items) => {
                if items.is_empty() {
                    out.push(format!(
                        "{prefix}: empty list; give at least one peak block"
                    ));
                    return None;
                }
                items
            }
            _ => {
                out.push(format!("{prefix}: not a JSON array"));
                return None;
            }
        };
        let mut blocks = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let q = format!("{prefix}[{index}]");
            let Some(fields) = item.fields() else {
                out.push(format!("{q}: not a JSON object"));
                continue;
            };
            for (key, _) in fields {
                if key != "days" && key != "hours" {
                    out.push(format!("{q}: unknown key {}", J::Str(key.clone()).tojson()));
                }
            }
            let days = match item.get("days") {
                None => {
                    out.push(format!("{q}: no \"days\" key"));
                    None
                }
                Some(J::Str(text)) => match parse_days(text) {
                    Ok(days) => Some(days),
                    Err(problem) => {
                        out.push(format!("{q}.days: {problem}"));
                        None
                    }
                },
                Some(_) => {
                    out.push(format!("{q}.days: not a text"));
                    None
                }
            };
            let ranges = match item.get("hours") {
                None => {
                    out.push(format!("{q}: no \"hours\" key"));
                    None
                }
                Some(J::Arr(items)) => {
                    if items.is_empty() {
                        out.push(format!(
                            "{q}.hours: empty list; give at least one time range"
                        ));
                        None
                    } else {
                        let mut ranges = Vec::new();
                        let mut ok = true;
                        for (i, item) in items.iter().enumerate() {
                            match item.str() {
                                Some(text) => match parse_range(text) {
                                    Ok(range) => ranges.push(range),
                                    Err(problem) => {
                                        out.push(format!("{q}.hours[{i}]: {problem}"));
                                        ok = false;
                                    }
                                },
                                None => {
                                    out.push(format!("{q}.hours[{i}]: not a text"));
                                    ok = false;
                                }
                            }
                        }
                        ok.then_some(ranges)
                    }
                }
                Some(_) => {
                    out.push(format!("{q}.hours: not a JSON array"));
                    None
                }
            };
            if let (Some(days), Some(ranges)) = (days, ranges) {
                blocks.push(PeakBlock { days, ranges });
            }
        }
        if out.len() > start {
            return None;
        }
        let peak = Peak { blocks };
        if !peak.has_free_minute() {
            out.push(format!("{prefix}: no time outside peak hours in a week"));
            return None;
        }
        Some(peak)
    }

    pub(crate) fn parse(text: &str) -> Option<Peak> {
        let mut blocks = Vec::new();
        for block in text.split(';') {
            let (days, hours) = block.trim().split_once(' ')?;
            let days = parse_days(days).ok()?;
            let mut ranges = Vec::new();
            for raw in hours.split(',') {
                ranges.push(parse_range(raw.trim()).ok()?);
            }
            if ranges.is_empty() {
                return None;
            }
            blocks.push(PeakBlock { days, ranges });
        }
        (!blocks.is_empty()).then_some(Peak { blocks })
    }

    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        for (index, block) in self.blocks.iter().enumerate() {
            if index > 0 {
                out.push(';');
            }
            out.push_str(&format_days(block.days));
            out.push(' ');
            for (index, &(start, end)) in block.ranges.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&format_clock(start));
                out.push('-');
                out.push_str(&format_clock(end));
            }
        }
        out
    }

    fn active_at(&self, weekday: u8, minute: u16) -> bool {
        self.blocks.iter().any(|block| {
            block.days & (1 << weekday) != 0
                && block
                    .ranges
                    .iter()
                    .any(|&(start, end)| start <= minute && minute < end)
        })
    }

    pub(crate) fn in_peak(&self, unix: i64) -> bool {
        let days = unix.div_euclid(86_400);
        let weekday = (days + 3).rem_euclid(7) as u8;
        let minute = (unix.rem_euclid(86_400) / 60) as u16;
        self.active_at(weekday, minute)
    }

    pub(crate) fn peak_end(&self, unix: i64) -> Option<i64> {
        if !self.in_peak(unix) {
            return None;
        }
        let base = unix.div_euclid(60) * 60;
        for step in 1..=10_080i64 {
            let candidate = base + step * 60;
            if !self.in_peak(candidate) {
                return Some(candidate);
            }
        }
        None
    }

    fn has_free_minute(&self) -> bool {
        for weekday in 0..7u8 {
            for minute in 0..1440u16 {
                if !self.active_at(weekday, minute) {
                    return true;
                }
            }
        }
        false
    }
}

pub(crate) fn canonical_json(value: &J) -> Option<String> {
    let mut problems = Vec::new();
    Peak::from_json("peak_hours", value, &mut problems).map(|peak| peak.text())
}

fn day_index(name: &str) -> Option<u8> {
    let name = name.trim().to_ascii_lowercase();
    DAY_NAMES
        .iter()
        .position(|day| *day == name)
        .map(|i| i as u8)
}

fn parse_days(text: &str) -> Result<u8, String> {
    if text.trim().is_empty() {
        return Err("empty day list; use mon, tue, wed, thu, fri, sat or sun".to_string());
    }
    let mut mask = 0u8;
    for raw in text.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            return Err("empty day; use mon, tue, wed, thu, fri, sat or sun".to_string());
        }
        if let Some((start, end)) = token.split_once('-') {
            let Some(from) = day_index(start) else {
                return Err(format!(
                    "unknown day {start:?}; use mon, tue, wed, thu, fri, sat or sun"
                ));
            };
            let Some(to) = day_index(end) else {
                return Err(format!(
                    "unknown day {end:?}; use mon, tue, wed, thu, fri, sat or sun"
                ));
            };
            if from > to {
                return Err(format!(
                    "day range {token:?} goes backwards; give the earlier day first"
                ));
            }
            for day in from..=to {
                mask |= 1 << day;
            }
        } else {
            let Some(day) = day_index(token) else {
                return Err(format!(
                    "unknown day {token:?}; use mon, tue, wed, thu, fri, sat or sun"
                ));
            };
            mask |= 1 << day;
        }
    }
    Ok(mask)
}

fn parse_clock(text: &str, allow_24: bool) -> Result<u16, String> {
    let bytes = text.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
    {
        return Err(format!("time {text:?} is not HH:MM in UTC"));
    }
    let hours = u16::from(bytes[0] - b'0') * 10 + u16::from(bytes[1] - b'0');
    let minutes = u16::from(bytes[3] - b'0') * 10 + u16::from(bytes[4] - b'0');
    if minutes > 59 || hours > 24 || (hours == 24 && (!allow_24 || minutes != 0)) {
        return Err(format!("time {text:?} is not HH:MM in UTC"));
    }
    Ok(hours * 60 + minutes)
}

fn parse_range(text: &str) -> Result<(u16, u16), String> {
    let Some((start, end)) = text.trim().split_once('-') else {
        return Err("not a time range; use HH:MM-HH:MM in UTC".to_string());
    };
    let start = parse_clock(start.trim(), false)?;
    let end = parse_clock(end.trim(), true)?;
    if start >= end {
        return Err(format!("range {text:?} must end after it starts"));
    }
    Ok((start, end))
}

fn format_clock(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn format_days(mask: u8) -> String {
    let mut out = String::new();
    let mut day = 0u8;
    let mut first = true;
    while day < 7 {
        if mask & (1 << day) == 0 {
            day += 1;
            continue;
        }
        let start = day;
        while day + 1 < 7 && mask & (1 << (day + 1)) != 0 {
            day += 1;
        }
        if !first {
            out.push(',');
        }
        first = false;
        out.push_str(DAY_NAMES[start as usize]);
        if day > start {
            out.push('-');
            out.push_str(DAY_NAMES[day as usize]);
        }
        day += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(text: &str) -> Peak {
        Peak::parse(text).unwrap()
    }

    #[test]
    fn parse_and_text_keep_days_and_ranges() {
        let value = peak("mon-fri 01:00-04:00,06:00-10:00");
        assert_eq!(value.text(), "mon-fri 01:00-04:00,06:00-10:00");
        let mixed = peak("sun,mon-wed,thu 00:00-24:00");
        assert_eq!(mixed.text(), "mon-thu,sun 00:00-24:00");
        assert!(Peak::parse("").is_none());
        assert!(Peak::parse("mon 04:00-01:00").is_none());
        assert!(Peak::parse("mon 24:00-24:00").is_none());
        assert!(Peak::parse("fri-mon 01:00-02:00").is_none());
        assert!(Peak::parse("mon 01:00").is_none());
    }

    #[test]
    fn peak_checks_days_and_utc_ranges() {
        let value = peak("mon-fri 01:00-04:00,06:00-10:00");
        let at = iso_to_unix;
        assert!(!value.in_peak(at("2026-12-21T00:59:00Z")));
        assert!(value.in_peak(at("2026-12-21T01:00:00Z")));
        assert!(value.in_peak(at("2026-12-21T03:59:59Z")));
        assert!(!value.in_peak(at("2026-12-21T04:00:00Z")));
        assert!(value.in_peak(at("2026-12-25T09:59:59Z")));
        assert!(!value.in_peak(at("2026-12-25T10:00:00Z")));
        assert!(!value.in_peak(at("2026-12-26T02:00:00Z")));
        assert_eq!(
            value.peak_end(at("2026-12-21T03:59:30Z")),
            Some(at("2026-12-21T04:00:00Z"))
        );
        assert_eq!(
            value.peak_end(at("2026-12-25T09:30:00Z")),
            Some(at("2026-12-25T10:00:00Z"))
        );
        let friday = peak("fri 23:00-23:59");
        assert_eq!(
            friday.peak_end(at("2026-12-25T23:30:00Z")),
            Some(at("2026-12-25T23:59:00Z"))
        );
        assert!(!friday.in_peak(at("2026-12-26T23:30:00Z")));
    }

    fn iso_to_unix(iso: &str) -> i64 {
        let digits = |from: usize, len: usize| -> i64 { iso[from..from + len].parse().unwrap() };
        let y = digits(0, 4);
        let m = digits(5, 2);
        let d = digits(8, 2);
        let hh = digits(11, 2);
        let mm = digits(14, 2);
        let ss = digits(17, 2);
        let c = |y: i64, m: i64, d: i64| {
            let y = y - if m <= 2 { 1 } else { 0 };
            let era = y.div_euclid(400);
            let yoe = y - era * 400;
            let doy = (153 * if m > 2 { m - 3 } else { m + 9 } + 2) / 5 + d - 1;
            let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
            era * 146_097 + doe - 719_468
        };
        c(y, m, d) * 86_400 + hh * 3600 + mm * 60 + ss
    }

    #[test]
    fn json_validation_accepts_and_refuses_peak_hours() {
        let valid =
            crate::json::stream(br#"[{"days":"mon-fri","hours":["01:00-04:00","06:00-10:00"]}]"#)
                .unwrap()
                .remove(0);
        let mut out = Vec::new();
        let parsed = Peak::from_json("peak_hours", &valid, &mut out).unwrap();
        assert!(out.is_empty());
        assert_eq!(parsed.text(), "mon-fri 01:00-04:00,06:00-10:00");

        for (text, want) in [
            (
                "[]",
                vec!["peak_hours: empty list; give at least one peak block"],
            ),
            ("{}", vec!["peak_hours: not a JSON array"]),
            (
                r#"[{}]"#,
                vec![
                    "peak_hours[0]: no \"days\" key",
                    "peak_hours[0]: no \"hours\" key",
                ],
            ),
            (
                r#"[{"days":"mon","hours":[]}]"#,
                vec!["peak_hours[0].hours: empty list; give at least one time range"],
            ),
            (
                r#"[{"days":"mon","hours":["04:00-01:00"]}]"#,
                vec!["peak_hours[0].hours[0]: range \"04:00-01:00\" must end after it starts"],
            ),
            (
                r#"[{"days":"xyz","hours":["01:00-02:00"]}]"#,
                vec![
                    "peak_hours[0].days: unknown day \"xyz\"; use mon, tue, wed, thu, fri, sat or sun",
                ],
            ),
            (
                r#"[{"days":"mon-fri","hours":["00:00-24:00"]},{"days":"sat-sun","hours":["00:00-24:00"]}]"#,
                vec!["peak_hours: no time outside peak hours in a week"],
            ),
        ] {
            let value = crate::json::stream(text.as_bytes()).unwrap().remove(0);
            let mut out = Vec::new();
            assert!(
                Peak::from_json("peak_hours", &value, &mut out).is_none(),
                "{text}"
            );
            assert_eq!(out, want, "{text}");
        }
    }

    #[test]
    fn invalid_peak_blocks_report_all_problems() {
        let value = crate::json::stream(
            br#"[{"days":"mon","hours":["01:00-04:00"],"x":1},{"days":"bad","hours":["25:00-26:00"]}]"#,
        )
        .unwrap()
        .remove(0);
        let mut out = Vec::new();
        assert!(Peak::from_json("peak_hours", &value, &mut out).is_none());
        assert_eq!(out.len(), 3, "{out:?}");
        assert!(out[0].contains("unknown key \"x\""), "{out:?}");
        assert!(out[1].contains("unknown day \"bad\""), "{out:?}");
        assert!(out[2].contains("not HH:MM in UTC"), "{out:?}");
    }
}

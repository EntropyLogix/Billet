mod proof;
mod transcript;

use crate::issue::{self, Issue, note_fields, report_counts, value, verdict};
use crate::session_state::SessionState;
use serde_json::Value;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};

fn refuse(message: &[u8]) -> io::Result<u8> {
    crate::refuse(message, None)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub(crate) fn epoch(text: &str) -> Option<i64> {
    let mut rest = &text.as_bytes()[..text.char_indices().nth(19).map_or(text.len(), |(i, _)| i)];
    let mut field = |width: usize, min: i64, max: i64, delim: Option<u8>| {
        let lead = rest
            .iter()
            .take_while(|&&b| crate::text::c_space(b))
            .count();
        rest = &rest[lead..];
        let digits = rest
            .iter()
            .take(width)
            .take_while(|b| b.is_ascii_digit())
            .count();
        let value = std::str::from_utf8(&rest[..digits])
            .ok()?
            .parse::<i64>()
            .ok()?;
        rest = &rest[digits..];
        if let Some(delim) = delim {
            rest = rest.strip_prefix(&[delim])?;
        }
        (min..=max).contains(&value).then_some(value)
    };
    let year = field(4, 0, 9999, Some(b'-'))?;
    let month = field(2, 1, 12, Some(b'-'))?;
    let day = field(2, 1, 31, Some(b'T'))?;
    let hour = field(2, 0, 23, Some(b':'))?;
    let minute = field(2, 0, 59, Some(b':'))?;
    let second = field(2, 0, 61, None)?;
    rest.is_empty()
        .then(|| days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
        .filter(|&seconds| !matches!(seconds, -1 | -2))
}

fn e(value: Option<&Value>) -> Option<i64> {
    value.and_then(Value::as_str).and_then(epoch)
}

fn jtext(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        Some(Value::Bool(b)) => Some(b.to_string()),
        Some(Value::Null) | None => Some("".to_string()),
        Some(_) => None,
    }
}

fn jinterp(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::Null) | None => Some("null".to_string()),
        Some(other) => jtext(Some(other)),
    }
}

fn jempty(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::Null) | None | Some(Value::Bool(false)) => Some("".to_string()),
        Some(other) => jtext(Some(other)),
    }
}

fn jstring(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::Null) | None => Some("".to_string()),
        Some(Value::String(text)) => Some(text.clone()),
        Some(other) => Some(other.to_string()),
    }
}

fn tonumber(value: Option<&Value>) -> Option<f64> {
    match value {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.parse::<f64>().ok(),
        _ => None,
    }
}

fn merge_intervals(mut spans: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    spans.sort_by_key(|s| s.0);
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (start, end) in spans {
        if let Some(last) = out.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
            continue;
        }
        out.push((start, end));
    }
    out
}

fn span(spans: &[(i64, i64)]) -> i64 {
    spans.iter().map(|(a, b)| b - a).sum()
}

fn cut(windows: &[(i64, i64)], active: &[(i64, i64)]) -> i64 {
    windows
        .iter()
        .map(|&(w0, w1)| {
            let overlap: i64 = active
                .iter()
                .map(|&(a0, a1)| (a1.min(w1) - a0.max(w0)).max(0))
                .filter(|v| *v > 0)
                .sum();
            (w1 - w0) - overlap
        })
        .sum()
}

struct Row {
    n: usize,
    v: Value,
}

fn row_get<'a>(row: &'a Row, key: &str) -> Option<&'a Value> {
    row.v.get(key)
}

fn is_good(row: &Row) -> bool {
    let ok = |key: &str| e(row_get(row, key)).is_some();
    let empty_or_ok = |key: &str| match row_get(row, key) {
        None | Some(Value::Null) | Some(Value::Bool(false)) => true,
        Some(Value::String(s)) if s.is_empty() => true,
        other => e(other).is_some(),
    };
    if row_get(row, "role") == Some(&Value::String("supervisor".to_string())) {
        ok("started") && empty_or_ok("run")
    } else {
        ok("started") && ok("ended") && empty_or_ok("part_started")
    }
}

fn rkey(row: &Row) -> Option<String> {
    Some(format!(
        "{}|{}|{}",
        jinterp(row_get(row, "role"))?,
        jinterp(row_get(row, "round"))?,
        jinterp(row_get(row, "started"))?
    ))
}

fn skey(row: &Row) -> Option<String> {
    let session = jempty(row_get(row, "session"))?;
    if !session.is_empty() {
        return Some(session);
    }
    rkey(row)
}

struct Group {
    first: Value,
    n: usize,
    old: bool,
    parts: Vec<(i64, i64)>,
    gaps: Vec<(i64, i64)>,
    exit: String,
    start: i64,
    end: i64,
}

enum Line {
    Head {
        rounds: f64,
        wall: i64,
        active: i64,
        waiting: Option<i64>,
        other: Option<i64>,
    },
    Session {
        role: String,
        round: String,
        agent: String,
        model: String,
        effort: String,
        session: String,
        started: String,
        secs: i64,
    },
    Supervisor {
        agent: String,
        session: String,
        file: Option<String>,
        windows: Vec<(i64, i64)>,
    },
    Failure(String),
}

fn report_data(rows: &[Row], running: &[String]) -> Option<Vec<Line>> {
    let mut all = Vec::new();
    for row in rows {
        if is_good(row) {
            all.push(row);
        }
    }
    let mut roles = Vec::new();
    let mut sups = Vec::new();
    for row in &all {
        let role = row_get(row, "role") == Some(&Value::String("supervisor".to_string()));
        if !role {
            let key = rkey(row)?;
            if !running.iter().any(|k| k == &key) {
                roles.push(*row);
            }
        } else {
            sups.push(*row);
        }
    }
    if roles.is_empty() {
        return Some(Vec::new());
    }
    let mut grouped: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for row in &roles {
        grouped.entry(skey(row)?).or_default().push(row);
    }
    let mut groups: Vec<Group> = Vec::new();
    for (_key, mut g) in grouped {
        g.sort_by_key(|row| row.n);
        let old = g.iter().any(|row| match row_get(row, "part_started") {
            None | Some(Value::Null) => true,
            Some(Value::String(s)) => s.is_empty(),
            _ => false,
        });
        let parts: Vec<(i64, i64)> = if old {
            let start = e(row_get(g[0], "started"))?;
            let end = g.iter().filter_map(|row| e(row_get(row, "ended"))).max()?;
            vec![(start, end)]
        } else {
            let mut parts: Vec<(i64, i64)> = g
                .iter()
                .map(|row| Some((e(row_get(row, "part_started"))?, e(row_get(row, "ended"))?)))
                .collect::<Option<Vec<_>>>()?;
            parts.sort_by_key(|p| p.0);
            parts
        };
        let mut parts = parts;
        parts.sort_by_key(|p| p.0);
        let gaps = if old {
            Vec::new()
        } else {
            (1..parts.len())
                .filter_map(|i| {
                    let (end, start) = (parts[i - 1].1, parts[i].0);
                    (start > end).then_some((end, start))
                })
                .collect()
        };
        let exit = jstring(g.last().and_then(|row| row_get(row, "exit")))?;
        groups.push(Group {
            first: g[0].v.clone(),
            n: g[0].n,
            old,
            start: e(row_get(g[0], "started"))?,
            end: parts.iter().map(|p| p.1).max()?,
            parts,
            gaps,
            exit,
        });
    }
    groups.sort_by_key(|g| (g.start, g.n));
    let act = merge_intervals(groups.iter().flat_map(|g| g.parts.clone()).collect());
    let wt = merge_intervals(groups.iter().flat_map(|g| g.gaps.clone()).collect());
    let t0 = groups
        .iter()
        .map(|g| g.start)
        .chain(sups.iter().filter_map(|row| e(row_get(row, "started"))))
        .min()?;
    let t1 = groups.iter().map(|g| g.end).max()?;
    let wall = t1 - t0;
    let active = span(&act);
    let waiting = cut(&wt, &act);
    let old = groups.iter().any(|g| g.old);
    let other = (wall - active - waiting).max(0);
    let rounds = all
        .iter()
        .filter(|row| row_get(row, "role") != Some(&Value::String("supervisor".to_string())))
        .filter_map(|row| tonumber(row_get(row, "round")))
        .fold(0.0f64, f64::max);
    let mut lines = vec![Line::Head {
        rounds,
        wall,
        active,
        waiting: (!old).then_some(waiting),
        other: (!old).then_some(other),
    }];
    for g in &groups {
        lines.push(Line::Session {
            role: jinterp(g.first.get("role"))?,
            round: jinterp(g.first.get("round"))?,
            agent: jinterp(g.first.get("agent"))?,
            model: jinterp(g.first.get("model"))?,
            effort: jinterp(g.first.get("effort"))?,
            session: jtext(g.first.get("session"))?,
            started: jinterp(g.first.get("started"))?,
            secs: span(&g.parts),
        });
    }
    let mut sup_groups: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for row in &sups {
        sup_groups.entry(skey(row)?).or_default().push(row);
    }
    let mut sup_sorted: Vec<Vec<&Row>> = sup_groups.into_values().collect();
    for g in &mut sup_sorted {
        g.sort_by_key(|row| row.n);
    }
    sup_sorted.sort_by_key(|g| g[0].n);
    for g in sup_sorted {
        let mut runs: Vec<String> = g
            .iter()
            .filter_map(|row| jempty(row_get(row, "run")))
            .filter(|r| !r.is_empty())
            .collect();
        runs.sort();
        runs.dedup();
        let windows: Vec<(i64, i64)> = runs
            .iter()
            .filter_map(|r| {
                let z = roles
                    .iter()
                    .filter(|row| jempty(row_get(row, "run")).as_deref() == Some(r.as_str()))
                    .filter_map(|row| e(row_get(row, "ended")))
                    .max()?;
                Some((epoch(r)?, z))
            })
            .collect();
        let file = g.iter().rev().find_map(|row| {
            let file = jempty(row_get(row, "session_file"))?;
            (!file.is_empty()).then_some(file)
        });
        lines.push(Line::Supervisor {
            agent: jinterp(g[0].v.get("agent"))?,
            session: jtext(g[0].v.get("session"))?,
            file,
            windows,
        });
    }
    let mut events: Vec<(i64, usize, String)> = Vec::new();
    for g in &groups {
        if g.exit.bytes().all(|b| b.is_ascii_digit()) && !g.exit.is_empty() && g.exit != "0" {
            events.push((
                g.end,
                g.n,
                format!(
                    "{} {} failed",
                    jinterp(g.first.get("role"))?,
                    jinterp(g.first.get("round"))?
                ),
            ));
        }
    }
    let mut by_rr: BTreeMap<(String, String), Vec<&Group>> = BTreeMap::new();
    for g in &groups {
        let key = (
            jinterp(g.first.get("role"))?,
            jinterp(g.first.get("round"))?,
        );
        by_rr.entry(key).or_default().push(g);
    }
    for (_key, mut q) in by_rr {
        q.sort_by_key(|g| (g.start, g.n));
        for i in 1..q.len() {
            let prev = &q[i - 1].exit;
            let retried =
                (prev.bytes().all(|b| b.is_ascii_digit()) && !prev.is_empty() && prev != "0")
                    || prev == "stopped"
                    || prev == "gone";
            if retried {
                events.push((
                    q[i].start,
                    q[i].n,
                    format!(
                        "{} {} started again",
                        jinterp(q[i].first.get("role"))?,
                        jinterp(q[i].first.get("round"))?
                    ),
                ));
            }
        }
    }
    events.sort_by_key(|e| (e.0, e.1));
    for (_, _, text) in events {
        lines.push(Line::Failure(text));
    }
    Some(lines)
}

fn clock(secs: i64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m{:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h{:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

fn num(n: i64) -> String {
    if n < 1000 {
        format!("{n}")
    } else if n < 999_950 {
        let k = (n + 50) / 100;
        format!("{}.{:01}k", k / 10, k % 10)
    } else {
        let k = (n + 50_000) / 100_000;
        format!("{}.{:01}M", k / 10, k % 10)
    }
}

fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[derive(Default, Clone, Copy)]
struct Cell {
    sum: i64,
    known: usize,
    unknown: usize,
}

impl Cell {
    fn add(&mut self, value: Option<i64>) {
        match value {
            Some(v) => {
                self.sum += v;
                self.known += 1;
            }
            None => self.unknown += 1,
        }
    }

    fn shown(&self) -> String {
        if self.known == 0 {
            "n/a".to_string()
        } else {
            format!(
                "{}{}",
                num(self.sum),
                if self.unknown > 0 { "+" } else { "" }
            )
        }
    }
}

type Head = (f64, i64, i64, Option<i64>, Option<i64>);

fn table(
    id: &str,
    running: usize,
    lines: &[Line],
    cells: &[Option<[Option<i64>; 4]>],
    meta: &[Option<(Option<String>, Option<String>)>],
) -> String {
    let mut head: Option<Head> = None;
    struct TRow {
        role: String,
        round: String,
        count: usize,
        agent: String,
        model: String,
        effort: String,
        secs: i64,
        cells: [Cell; 4],
        sup: bool,
    }
    let mut order: Vec<usize> = Vec::new();
    let mut trows: Vec<TRow> = Vec::new();
    let mut at: BTreeMap<(u8, String, String, String, String, String), usize> = BTreeMap::new();
    for (index, line) in lines.iter().enumerate() {
        match line {
            Line::Head {
                rounds,
                wall,
                active,
                waiting,
                other,
            } => {
                head = Some((*rounds, *wall, *active, *waiting, *other));
            }
            Line::Session {
                role,
                round,
                agent,
                model,
                effort,
                session: _,
                started: _,
                secs,
            } => {
                let key = (
                    0u8,
                    role.clone(),
                    round.clone(),
                    agent.clone(),
                    model.clone(),
                    effort.clone(),
                );
                let r = *at.entry(key).or_insert_with(|| {
                    order.push(trows.len());
                    trows.push(TRow {
                        role: role.clone(),
                        round: round.clone(),
                        count: 0,
                        agent: if agent.is_empty() {
                            "-".to_string()
                        } else {
                            agent.clone()
                        },
                        model: if model.is_empty() {
                            "-".to_string()
                        } else {
                            model.clone()
                        },
                        effort: if effort.is_empty() {
                            "-".to_string()
                        } else {
                            effort.clone()
                        },
                        secs: 0,
                        cells: Default::default(),
                        sup: false,
                    });
                    trows.len() - 1
                });
                trows[r].count += 1;
                trows[r].secs += secs;
                for (j, cell) in cells[index].unwrap_or_default().iter().enumerate() {
                    trows[r].cells[j].add(*cell);
                }
            }
            Line::Supervisor { agent, .. } => {
                let key = (
                    1u8,
                    "supervisor".to_string(),
                    agent.clone(),
                    String::new(),
                    String::new(),
                    String::new(),
                );
                let r = *at.entry(key).or_insert_with(|| {
                    order.push(trows.len());
                    trows.push(TRow {
                        role: "supervisor".to_string(),
                        round: "-".to_string(),
                        count: 0,
                        agent: agent.clone(),
                        model: "n/a".to_string(),
                        effort: "n/a".to_string(),
                        secs: 0,
                        cells: Default::default(),
                        sup: true,
                    });
                    trows.len() - 1
                });
                trows[r].count += 1;
                for (j, cell) in cells[index].unwrap_or_default().iter().enumerate() {
                    trows[r].cells[j].add(*cell);
                }
                if let Some((model, effort)) = &meta[index] {
                    if let Some(model) = model {
                        trows[r].model = model.clone();
                    }
                    if let Some(effort) = effort {
                        trows[r].effort = effort.clone();
                    }
                }
            }
            Line::Failure(_) => {}
        }
    }
    let (rounds, wall, active, waiting, other) = head.unwrap_or_default();
    let mut text = format!(
        "Run of {id}: {}, {}, wall time {}, active {}, waiting {}, other {}",
        plural(rounds as i64, "review round", "review rounds"),
        plural(
            trows.iter().map(|r| r.count).sum::<usize>() as i64,
            "session",
            "sessions"
        ),
        clock(wall),
        clock(active),
        waiting.map_or("n/a".to_string(), clock),
        other.map_or("n/a".to_string(), clock),
    );
    if running > 0 {
        text.push_str(&format!(
            ", {} still running",
            plural(running as i64, "session", "sessions")
        ));
    }
    text.push_str("\n\n");
    let headers = [
        "Role",
        "Round",
        "Sessions",
        "Agent",
        "Model",
        "Effort",
        "Time",
        "Input",
        "Output",
        "Cache read",
        "Cache write",
    ];
    let mut grid: Vec<[String; 11]> = Vec::new();
    let plain: Vec<usize> = order.iter().copied().filter(|r| !trows[*r].sup).collect();
    let sup: Vec<usize> = order.iter().copied().filter(|r| trows[*r].sup).collect();
    let mut total = [Cell::default(); 4];
    let mut total_count = 0usize;
    let mut total_time = 0i64;
    for r in plain.iter().chain(sup.iter()) {
        let row = &trows[*r];
        total_count += row.count;
        if !row.sup {
            total_time += row.secs;
        }
        let mut line: [String; 11] = Default::default();
        line[0] = row.role.clone();
        line[1] = row.round.clone();
        line[2] = row.count.to_string();
        line[3] = row.agent.clone();
        line[4] = row.model.clone();
        line[5] = row.effort.clone();
        line[6] = if row.sup {
            "-".to_string()
        } else {
            clock(row.secs)
        };
        for (j, cell) in row.cells.iter().enumerate() {
            line[7 + j] = cell.shown();
            total[j].sum += cell.sum;
            total[j].known += cell.known;
            total[j].unknown += cell.unknown;
        }
        grid.push(line);
    }
    let mut total_line: [String; 11] = Default::default();
    total_line[0] = "Total".to_string();
    total_line[2] = total_count.to_string();
    total_line[6] = clock(total_time);
    for (j, cell) in total.iter().enumerate() {
        total_line[7 + j] = cell.shown();
    }
    grid.push(total_line);
    let mut width = [0usize; 11];
    for (c, h) in headers.iter().enumerate() {
        width[c] = h.len();
    }
    for line in &grid {
        for (c, v) in line.iter().enumerate() {
            width[c] = width[c].max(v.len());
        }
    }
    for line in std::iter::once(headers.iter().map(|h| h.to_string()).collect::<Vec<_>>())
        .chain(grid.iter().map(|l| l.to_vec()))
    {
        let mut row = String::new();
        for (c, v) in line.iter().enumerate() {
            if c > 0 {
                row.push_str("  ");
            }
            let pad = width[c].saturating_sub(v.len());
            if c == 2 || c >= 6 {
                row.push_str(&" ".repeat(pad));
                row.push_str(v);
            } else {
                row.push_str(v);
                row.push_str(&" ".repeat(pad));
            }
        }
        text.push_str(row.trim_end_matches(' '));
        text.push('\n');
    }
    text
}

fn report_verdicts(issue: &Issue, rounds: i64, out: &mut String) {
    let found: Vec<&str> = issue
        .notes
        .split_terminator('\n')
        .filter_map(|line| {
            let (_, who, text) = note_fields(line)?;
            (who == "contract-auditor")
                .then(|| text.strip_prefix("contract audit: "))
                .flatten()
        })
        .collect();
    let total = found.len();
    for (index, text) in found.iter().enumerate() {
        let mut line = format!("contract audit {}: {text}", index + 1);
        if index + 1 == total
            && issue.path("contract-audit.md").is_file()
            && matches!(*text, "changes needed" | "accepted with notes")
        {
            line.push_str(&report_counts(&issue.path("contract-audit.md"), "Findings"));
        }
        out.push_str(&line);
        out.push('\n');
    }
    for n in 1..=rounds {
        let label = format!("{n:02}");
        let decision = issue.path(&format!("review/round-{label}/decision.md"));
        let text = if decision.is_file() {
            verdict(&decision)
        } else {
            "none".to_string()
        };
        match text.as_str() {
            "none" | "in progress" => out.push_str(&format!("round {label}: no decision\n")),
            "changes needed" | "accepted with notes" => out.push_str(&format!(
                "round {label}: {text}{}\n",
                report_counts(&decision, "Changes")
            )),
            _ => out.push_str(&format!("round {label}: {text}\n")),
        }
    }
}

fn report_questions(issue: &Issue, out: &mut String) {
    let dir = issue.path("questions");
    let count = fs::read_dir(&dir)
        .map(|list| {
            let mut files: Vec<_> = list
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    let name = p.file_name().map(|n| n.as_encoded_bytes()).unwrap_or(b"");
                    !name.starts_with(b".") && name.ends_with(b".md")
                })
                .collect();
            files.sort();
            let mut joined = Vec::new();
            for path in files {
                if let Ok(bytes) = fs::read(&path) {
                    joined.extend(bytes);
                }
            }
            crate::text::lines(&joined)
                .filter(|line| *line == b"## Question")
                .count()
        })
        .unwrap_or(0);
    out.push_str(&format!("questions to the person: {count}\n"));
}

fn report_failures(failures: &[String], out: &mut String) {
    if failures.is_empty() {
        out.push_str("sessions failed or started again: 0\n");
    } else {
        out.push_str(&format!(
            "sessions failed or started again: {} ({})\n",
            failures.len(),
            failures.join(", ")
        ));
    }
}

fn report_commit(issue: &Issue, state: &SessionState, out: &mut Vec<u8>) {
    if let Some(line) = proof::code_commits(issue) {
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
        return;
    }
    let mut held = Vec::new();
    for dir in state.session_dirs() {
        if value(&dir.join("info"), "role").as_deref() != Some("closer") {
            continue;
        }
        held = fs::read(dir.join("result"))
            .ok()
            .and_then(|result| issue::last_value(&result, b"", b"Not committed: "))
            .unwrap_or_default();
    }
    if held.is_empty() {
        out.extend_from_slice(b"commit: none\n");
    } else {
        out.extend_from_slice(b"commit: none (");
        out.extend_from_slice(&held);
        out.extend_from_slice(b")\n");
    }
}

pub(crate) struct Stats {
    rounds: i64,
    sessions: usize,
    wall: i64,
}

impl Stats {
    pub(crate) fn line(&self, id: &str) -> String {
        format!(
            "Closed {id}: {}, {}, wall time {}",
            plural(self.rounds, "review round", "review rounds"),
            plural(self.sessions as i64, "session", "sessions"),
            clock(self.wall),
        )
    }
}

pub(crate) struct Report {
    pub text: Vec<u8>,
    pub stats: Stats,
}

fn no_sessions(issue: &Issue) -> Report {
    let mut out = format!("Run of {}: no sessions yet\n", issue.id);
    if issue.rounds > 0 {
        out.push('\n');
        report_verdicts(issue, issue.rounds, &mut out);
    }
    Report {
        text: out.into_bytes(),
        stats: Stats {
            rounds: issue.rounds,
            sessions: 0,
            wall: 0,
        },
    }
}

pub(crate) fn render(issue: &Issue) -> Report {
    let state = SessionState::new(issue);
    let sessions = issue.path("sessions.jsonl");
    if !sessions.is_file() {
        return no_sessions(issue);
    }
    let bytes = fs::read(&sessions).unwrap_or_default();
    let mut rows = Vec::new();
    for (n, line) in crate::text::lines(&bytes).enumerate() {
        if let Ok(v) = serde_json::from_str::<Value>(&String::from_utf8_lossy(line))
            && v.is_object()
        {
            rows.push(Row { n, v });
        }
    }
    let mut running_keys = Vec::new();
    for dir in state.session_dirs() {
        if state.session_running(&dir) {
            running_keys.push(state.report_key(&dir));
        }
    }
    let running_n = running_keys.len();
    let Some(mut lines) = report_data(&rows, &running_keys) else {
        return no_sessions(issue);
    };
    if lines.is_empty() {
        return no_sessions(issue);
    }
    let mut stats = Stats {
        rounds: issue.rounds,
        sessions: 0,
        wall: 0,
    };
    for line in &mut lines {
        match line {
            Line::Head { rounds, wall, .. } => {
                *rounds = (*rounds).max(issue.rounds as f64);
                stats.rounds = *rounds as i64;
                stats.wall = *wall;
            }
            Line::Session { .. } => stats.sessions += 1,
            _ => {}
        }
    }
    let mut logs_by_session = BTreeMap::<String, std::path::PathBuf>::new();
    let mut logs_by_row = BTreeMap::<(String, String, String), std::path::PathBuf>::new();
    for dir in state.session_dirs() {
        let log = dir.join("log");
        if !log.is_file() {
            continue;
        }
        let info = dir.join("info");
        let role = value(&info, "role").unwrap_or_default();
        let round = value(&info, "round").unwrap_or_default();
        let started = value(&info, "started").unwrap_or_default();
        let session = value(&info, "sid").unwrap_or_default();
        if !session.is_empty() {
            logs_by_session.insert(session, log.clone());
        }
        if !role.is_empty() && !round.is_empty() && !started.is_empty() {
            logs_by_row.insert((role, round, started), log);
        }
    }
    let mut cells: Vec<Option<[Option<i64>; 4]>> = Vec::with_capacity(lines.len());
    let mut meta: Vec<Option<(Option<String>, Option<String>)>> = Vec::with_capacity(lines.len());
    let mut failures = Vec::new();
    for line in &lines {
        match line {
            Line::Session {
                role,
                round,
                agent,
                session,
                started,
                ..
            } => {
                let log = (!session.is_empty())
                    .then(|| logs_by_session.get(session))
                    .flatten()
                    .or_else(|| logs_by_row.get(&(role.clone(), round.clone(), started.clone())));
                let tokens = transcript::tokens(
                    agent,
                    session,
                    None,
                    log.map(|p| p.as_path()),
                    Some(&issue.root),
                    false,
                );
                meta.push(tokens.as_ref().map(|t| (t.model.clone(), t.effort.clone())));
                cells.push(tokens.map(|t| t.counts));
            }
            Line::Supervisor {
                agent,
                session,
                file,
                windows,
            } => {
                let file = file
                    .as_deref()
                    .map(|file| transcript::pi_path(std::path::Path::new(file), Some(&issue.root)));
                let tokens = transcript::tokens(
                    agent,
                    session,
                    Some(windows),
                    file.as_deref(),
                    Some(&issue.root),
                    true,
                );
                meta.push(tokens.as_ref().map(|t| (t.model.clone(), t.effort.clone())));
                cells.push(tokens.map(|t| t.counts));
            }
            Line::Head { .. } => {
                cells.push(None);
                meta.push(None);
            }
            Line::Failure(text) => {
                failures.push(text.clone());
                cells.push(None);
                meta.push(None);
            }
        }
    }
    let mut out = table(&issue.id, running_n, &lines, &cells, &meta);
    out.push('\n');
    report_verdicts(issue, stats.rounds, &mut out);
    report_questions(issue, &mut out);
    report_failures(&failures, &mut out);
    let mut text = out.into_bytes();
    report_commit(issue, &state, &mut text);
    let added = crate::proposals::added(issue);
    text.extend_from_slice(&crate::proposals::line(&added));
    text.push(b'\n');
    Report { text, stats }
}

pub fn run(args: &[OsString]) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(path) => path,
        Err(code) => return Ok(code),
    };
    if args.len() != 1 {
        return refuse(b"usage: blt-loop report ID");
    }
    {
        let id = args[0].as_encoded_bytes();
        if id.is_empty() || id[0] == b'-' || id.iter().any(|b| b.is_ascii_whitespace()) {
            return refuse(b"usage: blt-loop report ID");
        }
    }
    let issue = match issue::load(args[0].as_os_str(), &here) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    io::stdout().write_all(&render(&issue).text).map(|_| 0)
}

#[cfg(test)]
mod tests {
    use super::epoch;

    #[test]
    fn epoch_ignores_a_stamp_with_a_multibyte_second() {
        assert_eq!(epoch("2026-01-01T00:00:é"), None);
        assert_eq!(epoch("2026-01-01T00:00:00"), Some(1_767_225_600));
    }

    #[test]
    fn epoch_keeps_glibc_seconds_and_short_fields() {
        assert_eq!(epoch("2026-01-01T23:59:61Z"), Some(1_767_312_001));
        assert_eq!(epoch(" 2026-01-02T11:00:5Z"), Some(1_767_351_605));
        assert_eq!(epoch("2026-01-01T23:59:62Z"), None);
    }
}

use super::{
    GENERAL, MARK, R, cat, day_ok, exists, find_last, fsp, glob_md, has_cntrl, is_file, join,
    name_ok, plain_dir, plain_file, read, records, split_dot,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::{fs, io};

pub(super) const MARK2: &[u8] = b"<!-- blt-loop navigator v2 -->";
pub(super) const STATE: &[u8] = b".state.json";
const FREE_LINE: &[u8] = b"<!-- blt-loop free line -->";

pub(super) type CheckedFiles = BTreeMap<Vec<u8>, fs::File>;

#[derive(Clone)]
pub(super) struct Closed {
    pub date: Vec<u8>,
    pub summary: Vec<u8>,
}

#[derive(Clone)]
pub(super) struct Decision {
    pub number: u64,
    pub date: Vec<u8>,
    pub text: Vec<u8>,
    pub closed: Option<Vec<u8>>,
    pub replaced_by: Option<u64>,
}

#[derive(Clone)]
pub(super) struct Thread {
    pub number: u64,
    pub date: Vec<u8>,
    pub topic: Vec<u8>,
    pub text: Vec<u8>,
    pub closed: Option<Vec<u8>>,
    pub result: Option<Vec<u8>>,
    pub moved_to: Option<(Vec<u8>, u64)>,
    pub orphan: bool,
}

#[derive(Clone)]
pub(super) enum Row {
    Decision(Decision),
    Line(Vec<u8>),
}

#[derive(Clone)]
pub(super) struct Topic {
    pub summary: Option<Vec<u8>>,
    pub closed: Option<Closed>,
    pub head: Vec<Vec<u8>>,
    pub rows: Vec<Row>,
    pub tail: Vec<Vec<u8>>,
    pub legacy: bool,
}

impl Topic {
    pub(super) fn decision(&self, number: u64) -> Option<&Decision> {
        self.rows.iter().find_map(|row| match row {
            Row::Decision(d) if d.number == number => Some(d),
            _ => None,
        })
    }

    pub(super) fn open_decisions(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| matches!(row, Row::Decision(d) if d.closed.is_none()))
            .count()
    }

    pub(super) fn legacy_decisions(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| matches!(row, Row::Decision(_)))
            .count()
    }
}

#[derive(Clone)]
pub(super) struct Chapter {
    pub dir: Vec<u8>,
    pub name: Vec<u8>,
    pub about: Vec<u8>,
    pub closed: Option<Closed>,
    pub topics: BTreeMap<Vec<u8>, Topic>,
    pub threads: BTreeMap<u64, Thread>,
    pub has_history: bool,
}

impl Chapter {
    pub(super) fn open_threads(&self) -> Vec<u64> {
        self.threads
            .values()
            .filter(|t| t.closed.is_none())
            .map(|t| t.number)
            .collect()
    }

    pub(super) fn closed_threads(&self) -> Vec<u64> {
        self.threads
            .values()
            .filter(|t| t.closed.is_some())
            .map(|t| t.number)
            .collect()
    }

    pub(super) fn thread_in_force(&self, t: &Thread) -> bool {
        t.closed.is_none()
            && self.closed.is_none()
            && !t.orphan
            && self
                .topics
                .get(&t.topic)
                .is_some_and(|topic| topic.closed.is_none())
    }

    pub(super) fn topic_threads(&self, name: &[u8]) -> Vec<u64> {
        self.threads
            .values()
            .filter(|t| !t.orphan && t.topic == name)
            .map(|t| t.number)
            .collect()
    }
}

#[derive(Clone, Default)]
pub(super) struct Meta {
    pub saved: bool,
    pub decision_high: u64,
    pub legacy: BTreeMap<String, Vec<u64>>,
    pub chain: BTreeMap<u64, u64>,
    pub thread_high: BTreeMap<String, u64>,
    pub retired: BTreeSet<String>,
    pub pause: Option<String>,
    pub thread_ids: BTreeMap<String, String>,
}

impl Meta {
    pub(super) fn same(&self, other: &Meta) -> bool {
        self.decision_high == other.decision_high
            && self.legacy == other.legacy
            && self.chain == other.chain
            && self.thread_high == other.thread_high
            && self.retired == other.retired
            && self.pause == other.pause
            && self.thread_ids == other.thread_ids
    }

    pub(super) fn chain_root(&self, id: u64) -> u64 {
        self.chain.get(&id).copied().unwrap_or(id)
    }

    pub(super) fn reserve_moved_target(
        &mut self,
        from_ch: &[u8],
        from_n: u64,
        to_ch: &[u8],
        to_n: u64,
    ) {
        let key = String::from_utf8_lossy(to_ch).into_owned();
        let high = self.thread_high.entry(key).or_default();
        *high = (*high).max(to_n);
        let target = thread_id(to_ch, to_n);
        if !self.thread_ids.contains_key(&target) {
            let holder = thread_id(from_ch, from_n);
            let owner = self.thread_ids.get(&holder).cloned().unwrap_or(holder);
            self.thread_ids.insert(target, owner);
        }
    }

    pub(super) fn keep_thread_high(&mut self, chap: &Chapter) -> u64 {
        self.remember_thread_ids(chap);
        for t in chap.threads.values() {
            if let Some((mch, n)) = &t.moved_to {
                self.reserve_moved_target(&chap.name, t.number, mch, *n);
            }
        }
        let seed = thread_seed(chap);
        let key = String::from_utf8_lossy(&chap.name);
        let high = seed.max(self.thread_high.get(key.as_ref()).copied().unwrap_or(0));
        if high != 0 {
            self.thread_high.insert(key.into_owned(), high);
        }
        high
    }

    pub(super) fn remember_thread_ids(&mut self, chap: &Chapter) {
        for n in chap.threads.keys() {
            let id = thread_id(&chap.name, *n);
            self.thread_ids.entry(id.clone()).or_insert(id);
        }
    }
}

pub(super) fn thread_id(chapter: &[u8], number: u64) -> String {
    format!("{}.T{}", String::from_utf8_lossy(chapter), number)
}

fn number_of(text: &[u8]) -> Option<u64> {
    if text.is_empty() || !text.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(text)
        .ok()?
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0 && *n < i64::MAX as u64)
}

fn close_words(line: &[u8]) -> Option<Closed> {
    let rest = line.strip_prefix(b"Closed ")?;
    if rest.len() < 13 || !day_ok(&rest[..10]) || &rest[10..12] != b": " {
        return None;
    }
    let summary = &rest[12..];
    if summary.is_empty() || has_cntrl(summary) {
        return None;
    }
    Some(Closed {
        date: rest[..10].to_vec(),
        summary: summary.to_vec(),
    })
}

pub(super) fn parse_about(bytes: &[u8]) -> Option<(Vec<u8>, Option<Closed>)> {
    let lines = records(bytes);
    let v2 = lines.first() == Some(&MARK2);
    if !(v2 || lines.first() == Some(&MARK)) {
        return None;
    }
    match lines.len() {
        2 if !lines[1].is_empty() && !has_cntrl(lines[1]) => Some((lines[1].to_vec(), None)),
        3 if v2 && !lines[1].is_empty() && !has_cntrl(lines[1]) => {
            close_words(lines[2]).map(|closed| (lines[1].to_vec(), Some(closed)))
        }
        _ => None,
    }
}

fn index_row(line: &[u8]) -> Option<Vec<u8>> {
    let rest = line.strip_prefix(b"- ")?;
    let colon = rest.iter().position(|b| *b == b':')?;
    let name = &rest[..colon];
    if !name_ok(name) {
        return None;
    }
    let rest = rest[colon..].strip_prefix(b": decisions ")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let rest = rest[digits..].strip_prefix(b", open threads ")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    match &rest[digits..] {
        b"" => Some(name.to_vec()),
        tail if tail.starts_with(b"; ") && tail.len() > 2 && !has_cntrl(&tail[2..]) => {
            Some(name.to_vec())
        }
        _ => None,
    }
}

fn index_closed_row(line: &[u8]) -> Option<Vec<u8>> {
    let rest = line.strip_prefix(b"- ")?;
    let colon = rest.iter().position(|b| *b == b':')?;
    let name = &rest[..colon];
    if !name_ok(name) {
        return None;
    }
    let tail = rest[colon..].strip_prefix(b": closed ")?;
    if tail.len() < 13 || !day_ok(&tail[..10]) || &tail[10..12] != b": " || has_cntrl(&tail[12..]) {
        return None;
    }
    Some(name.to_vec())
}

fn index_total(line: &[u8]) -> Option<u64> {
    let rest = line
        .strip_prefix(b"Open threads: ")?
        .strip_suffix(b" (open.md)")?;
    if rest.is_empty() || !rest.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(rest).ok()?.parse::<u64>().ok()
}

pub(super) fn parse_index(bytes: &[u8]) -> Option<(Vec<Vec<u8>>, u64)> {
    let lines = records(bytes);
    let v2 = lines.first() == Some(&MARK2);
    if !(v2 || lines.first() == Some(&MARK)) || lines.len() < 6 {
        return None;
    }
    let head: [&[u8]; 6] = [
        lines[0],
        b"# Notes index",
        b"",
        b"Made by blt-loop navigator. Do not edit.",
        b"",
        b"Topics:",
    ];
    if lines[..6] != head {
        return None;
    }
    let (mut rows, mut none, mut gap, mut total) = (false, false, false, None);
    let mut names: Vec<Vec<u8>> = Vec::new();
    for line in &lines[6..] {
        let named = index_row(line).or_else(|| v2.then(|| index_closed_row(line)).flatten());
        if !rows && *line == b"- none" {
            rows = true;
            none = true;
        } else if !none && !gap && named.is_some() {
            let name = named?;
            if names.contains(&name) {
                return None;
            }
            names.push(name);
            rows = true;
        } else if rows && !gap && line.is_empty() {
            gap = true;
        } else if gap && total.is_none() {
            total = Some(index_total(line)?);
        } else {
            return None;
        }
    }
    total.map(|n| (names, n))
}

type ThreadParts<'a> = (bool, u64, &'a [u8], &'a [u8], &'a [u8]);

fn thread_parts(line: &[u8]) -> Option<ThreadParts<'_>> {
    let open = if line.starts_with(b"- [ ] T") {
        true
    } else if line.starts_with(b"- [x] T") {
        false
    } else {
        return None;
    };
    let rest = &line[7..];
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || rest.get(digits) != Some(&b' ') {
        return None;
    }
    let number = number_of(&rest[..digits])?;
    let rest = &rest[digits + 1..];
    if rest.len() < 11 || !day_ok(&rest[..10]) || rest[10] != b' ' {
        return None;
    }
    let after = &rest[11..];
    let name = after
        .iter()
        .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'-')
        .count();
    if name == 0
        || !(after[0].is_ascii_lowercase() || after[0].is_ascii_digit())
        || after[name..].len() < 3
        || !after[name..].starts_with(b": ")
    {
        return None;
    }
    Some((
        open,
        number,
        &rest[..10],
        &after[..name],
        &after[name + 2..],
    ))
}

fn moved_label(text: &[u8]) -> Option<(Vec<u8>, u64)> {
    let (ch, id) = split_dot(text)?;
    if !name_ok(ch) || id.len() < 2 || id[0] != b'T' {
        return None;
    }
    Some((ch.to_vec(), number_of(&id[1..])?))
}

type LegacyClose = (Vec<u8>, Option<Vec<u8>>, Option<(Vec<u8>, u64)>);

fn legacy_close(text: &[u8]) -> Result<LegacyClose, ()> {
    if let Some(inner) = text.strip_suffix(b")") {
        let done = find_last(inner, b" (done ");
        if let Some(at) = find_last(inner, b" (moved to ").filter(|at| Some(*at) > done) {
            let tail = &inner[at + 11..];
            let Some(space) = tail.iter().position(|b| *b == b' ') else {
                return Err(());
            };
            let (dest, day) = (&tail[..space], &tail[space + 1..]);
            return match moved_label(dest) {
                Some(moved) if day_ok(day) => {
                    Ok((text[..at].to_vec(), Some(day.to_vec()), Some(moved)))
                }
                _ => Err(()),
            };
        }
        if let Some(at) = done {
            let day = &inner[at + 7..];
            return if day_ok(day) {
                Ok((text[..at].to_vec(), Some(day.to_vec()), None))
            } else {
                Err(())
            };
        }
    }
    Ok((text.to_vec(), Some(Vec::new()), None))
}

pub(super) fn parse_open(bytes: &[u8]) -> Result<Vec<Thread>, ()> {
    let lines = records(bytes);
    let v2 = lines.first() == Some(&MARK2);
    if !(v2 || lines.first() == Some(&MARK))
        || lines.get(1) != Some(&b"# Open threads".as_slice())
        || lines.get(2) != Some(&b"".as_slice())
    {
        return Err(());
    }
    let mut out = Vec::new();
    let mut i = 3;
    while i < lines.len() {
        if lines[i].is_empty() {
            i += 1;
            continue;
        }
        let Some((open, n, date, topic, text)) = thread_parts(lines[i]) else {
            return Err(());
        };
        if v2 && !open {
            return Err(());
        }
        i += 1;
        let mut thread = Thread {
            number: n,
            date: date.to_vec(),
            topic: topic.to_vec(),
            text: text.to_vec(),
            closed: None,
            result: None,
            moved_to: None,
            orphan: false,
        };
        if !open {
            let (text, closed, moved) = legacy_close(&thread.text)?;
            thread.text = text;
            thread.closed = closed;
            thread.orphan = moved.is_some();
            thread.moved_to = moved;
        }
        if v2 && i < lines.len() && lines[i] == b"  orphan" {
            thread.orphan = true;
            i += 1;
        }
        out.push(thread);
    }
    Ok(out)
}

fn tag<'a>(line: Option<&&'a [u8]>, prefix: &[u8]) -> Option<&'a [u8]> {
    line.and_then(|l| l.strip_prefix(prefix))
}

pub(super) fn parse_history(bytes: &[u8]) -> Result<Vec<Thread>, ()> {
    let lines = records(bytes);
    if lines.first() != Some(&MARK2)
        || lines.get(1) != Some(&b"# Closed threads".as_slice())
        || lines.get(2) != Some(&b"".as_slice())
    {
        return Err(());
    }
    let mut out = Vec::new();
    let mut i = 3;
    while i < lines.len() {
        let Some((open, n, date, topic, text)) = thread_parts(lines[i]) else {
            return Err(());
        };
        if open {
            return Err(());
        }
        i += 1;
        let Some(closed) = tag(lines.get(i), b"  closed") else {
            return Err(());
        };
        let closed = if closed.is_empty() {
            Vec::new()
        } else {
            let day = closed.strip_prefix(b" ").ok_or(())?;
            if !day_ok(day) {
                return Err(());
            }
            day.to_vec()
        };
        i += 1;
        let mut result = None;
        if let Some(text) = tag(lines.get(i), b"  result ") {
            if text.is_empty() || has_cntrl(text) {
                return Err(());
            }
            result = Some(text.to_vec());
            i += 1;
        }
        let mut moved = None;
        if let Some(dest) = tag(lines.get(i), b"  moved to ") {
            moved = Some(moved_label(dest).ok_or(())?);
            i += 1;
        }
        let mut orphan = false;
        if lines.get(i) == Some(&b"  orphan".as_slice()) {
            orphan = true;
            i += 1;
        }
        out.push(Thread {
            number: n,
            date: date.to_vec(),
            topic: topic.to_vec(),
            text: text.to_vec(),
            closed: Some(closed),
            result,
            moved_to: moved,
            orphan,
        });
    }
    Ok(out)
}

fn parse_decision(line: &[u8]) -> Option<Result<Decision, ()>> {
    let rest = line.strip_prefix(b"- ")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || rest.get(digits..digits + 2) != Some(b" (") {
        return None;
    }
    Some((|| {
        let number = number_of(&rest[..digits]).ok_or(())?;
        let inner = &rest[digits + 2..];
        if inner.len() < 10 || !day_ok(&inner[..10]) {
            return Err(());
        }
        let date = inner[..10].to_vec();
        let mut at = 10;
        let mut closed = None;
        if inner[at..].starts_with(b"; closed ") {
            at += 9;
            if inner.len() < at + 10 || !day_ok(&inner[at..at + 10]) {
                return Err(());
            }
            closed = Some(inner[at..at + 10].to_vec());
            at += 10;
        }
        let mut replaced_by = None;
        if inner[at..].starts_with(b"; replaced by decision ") {
            at += 23;
            let digits = inner[at..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            replaced_by = Some(number_of(&inner[at..at + digits]).ok_or(())?);
            at += digits;
        }
        let text = inner[at..].strip_prefix(b"): ").ok_or(())?;
        if text.is_empty() || has_cntrl(text) {
            return Err(());
        }
        Ok(Decision {
            number,
            date,
            text: text.to_vec(),
            closed,
            replaced_by,
        })
    })())
}

fn legacy_decision(line: &[u8]) -> Option<Decision> {
    if line.len() < 14
        || !line.starts_with(b"- ")
        || !day_ok(&line[2..12])
        || &line[12..14] != b": "
        || has_cntrl(&line[14..])
    {
        return None;
    }
    Some(Decision {
        number: 0,
        date: line[2..12].to_vec(),
        text: line[14..].to_vec(),
        closed: None,
        replaced_by: None,
    })
}

pub(super) fn parse_topic(bytes: &[u8], stem: &[u8], ids: Option<&[u64]>) -> Result<Topic, ()> {
    let lines = records(bytes);
    let legacy = lines.first() == Some(&MARK);
    if !(legacy || lines.first() == Some(&MARK2)) {
        return Err(());
    }
    if lines.get(1).copied() != Some(cat(&[b"# ", stem]).as_slice())
        || lines.get(2) != Some(&b"".as_slice())
    {
        return Err(());
    }
    let mut at = 3;
    let mut summary = None;
    let mut closed = None;
    if !legacy {
        if let Some(text) = tag(lines.get(at), b"Summary: ") {
            if text.is_empty() || has_cntrl(text) {
                return Err(());
            }
            summary = Some(text.to_vec());
            at += 1;
        }
        if let Some(c) = lines.get(at).and_then(|line| close_words(line)) {
            closed = Some(c);
            at += 1;
        }
    }
    let dec_at = lines
        .iter()
        .position(|line| *line == b"## Decisions")
        .ok_or(())?;
    if dec_at < at {
        return Err(());
    }
    let head = lines[at.min(dec_at)..dec_at]
        .iter()
        .map(|line| {
            if legacy {
                line.to_vec()
            } else {
                line.strip_prefix(FREE_LINE).unwrap_or(line).to_vec()
            }
        })
        .collect();
    let stop = lines[dec_at + 1..]
        .iter()
        .position(|line| line.starts_with(b"# ") || line.starts_with(b"## "))
        .map_or(lines.len(), |pos| dec_at + 1 + pos);
    let mut rows = Vec::new();
    let mut used = 0usize;
    for line in &lines[dec_at + 1..stop] {
        if legacy {
            if let Some(mut d) = legacy_decision(line) {
                d.number = ids.and_then(|ids| ids.get(used)).copied().unwrap_or(0);
                used += 1;
                rows.push(Row::Decision(d));
                continue;
            }
        } else if let Some(line) = line.strip_prefix(FREE_LINE) {
            rows.push(Row::Line(line.to_vec()));
            continue;
        } else {
            match parse_decision(line) {
                Some(Ok(d)) => {
                    rows.push(Row::Decision(d));
                    continue;
                }
                Some(Err(())) => return Err(()),
                None => {}
            }
        }
        rows.push(Row::Line(line.to_vec()));
    }
    if ids.is_some_and(|ids| ids.len() != used) {
        return Err(());
    }
    let tail = lines[stop..].iter().map(|line| line.to_vec()).collect();
    Ok(Topic {
        summary,
        closed,
        head,
        rows,
        tail,
        legacy,
    })
}

fn decision_bytes(d: &Decision) -> Vec<u8> {
    let mut out = cat(&[b"- ", d.number.to_string().as_bytes(), b" (", &d.date]);
    if let Some(closed) = &d.closed {
        out.extend_from_slice(&cat(&[b"; closed ", closed]));
    }
    if let Some(n) = d.replaced_by {
        out.extend_from_slice(&cat(&[
            b"; replaced by decision ",
            n.to_string().as_bytes(),
        ]));
    }
    out.extend_from_slice(&cat(&[b"): ", &d.text]));
    out
}

fn write_free_line(out: &mut Vec<u8>, line: &[u8], looks_structured: bool) {
    if looks_structured || line.starts_with(FREE_LINE) {
        out.extend_from_slice(FREE_LINE);
    }
    out.extend_from_slice(line);
}

pub(super) fn topic_bytes(name: &[u8], topic: &Topic) -> Vec<u8> {
    let mut out = cat(&[MARK2, b"\n# ", name, b"\n\n"]);
    if let Some(summary) = &topic.summary {
        out.extend_from_slice(&cat(&[b"Summary: ", summary, b"\n"]));
    }
    if let Some(closed) = &topic.closed {
        out.extend_from_slice(&cat(&[
            b"Closed ",
            &closed.date,
            b": ",
            &closed.summary,
            b"\n",
        ]));
    }
    for line in &topic.head {
        write_free_line(
            &mut out,
            line,
            line.starts_with(b"Summary: ") || close_words(line).is_some(),
        );
        out.push(b'\n');
    }
    out.extend_from_slice(b"## Decisions\n");
    for row in &topic.rows {
        match row {
            Row::Decision(d) => out.extend_from_slice(&decision_bytes(d)),
            Row::Line(line) => write_free_line(&mut out, line, parse_decision(line).is_some()),
        }
        out.push(b'\n');
    }
    for line in &topic.tail {
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

pub(super) fn about_bytes(about: &[u8], closed: Option<&Closed>) -> Vec<u8> {
    match closed {
        Some(c) => cat(&[
            MARK2,
            b"\n",
            about,
            b"\nClosed ",
            &c.date,
            b": ",
            &c.summary,
            b"\n",
        ]),
        None => cat(&[MARK, b"\n", about, b"\n"]),
    }
}

pub(super) fn current_bytes(name: &[u8]) -> Vec<u8> {
    cat(&[MARK, b"\n", name, b"\n"])
}

fn thread_row(t: &Thread, open: bool) -> Vec<u8> {
    cat(&[
        if open { b"- [ ] T" } else { b"- [x] T" },
        t.number.to_string().as_bytes(),
        b" ",
        &t.date,
        b" ",
        &t.topic,
        b": ",
        &t.text,
        b"\n",
    ])
}

pub(super) fn open_bytes(chap: &Chapter) -> Vec<u8> {
    let mut out = cat(&[MARK2, b"\n# Open threads\n\n"]);
    for t in chap.threads.values().filter(|t| t.closed.is_none()) {
        out.extend_from_slice(&thread_row(t, true));
        if t.orphan {
            out.extend_from_slice(b"  orphan\n");
        }
    }
    out
}

pub(super) fn history_bytes(chap: &Chapter) -> Vec<u8> {
    let mut out = cat(&[MARK2, b"\n# Closed threads\n\n"]);
    for t in chap.threads.values().filter(|t| t.closed.is_some()) {
        out.extend_from_slice(&thread_row(t, false));
        out.extend_from_slice(&cat(&[
            b"  closed",
            &t.closed
                .as_deref()
                .filter(|d| !d.is_empty())
                .map_or_else(Vec::new, |d| cat(&[b" ", d])),
            b"\n",
        ]));
        if let Some(result) = &t.result {
            out.extend_from_slice(&cat(&[b"  result ", result, b"\n"]));
        }
        if let Some((ch, n)) = &t.moved_to {
            out.extend_from_slice(&cat(&[
                b"  moved to ",
                ch,
                b".T",
                n.to_string().as_bytes(),
                b"\n",
            ]));
        }
        if t.orphan {
            out.extend_from_slice(b"  orphan\n");
        }
    }
    out
}

pub(super) fn index_bytes(chap: &Chapter) -> Vec<u8> {
    let mut out = cat(&[
        MARK2,
        b"\n# Notes index\n\nMade by blt-loop navigator. Do not edit.\n\nTopics:\n",
    ]);
    if chap.topics.is_empty() {
        out.extend_from_slice(b"- none\n");
    }
    for (name, topic) in &chap.topics {
        if let Some(c) = &topic.closed {
            out.extend_from_slice(&cat(&[
                b"- ",
                name,
                b": closed ",
                &c.date,
                b": ",
                &c.summary,
                b"\n",
            ]));
            continue;
        }
        let threads = chap
            .threads
            .values()
            .filter(|t| t.topic == *name && chap.thread_in_force(t))
            .count();
        out.extend_from_slice(
            format!(
                "- {}: decisions {}, open threads {threads}",
                String::from_utf8_lossy(name),
                topic.open_decisions()
            )
            .as_bytes(),
        );
        if let Some(summary) = &topic.summary {
            out.extend_from_slice(&cat(&[b"; ", summary]));
        }
        out.push(b'\n');
    }
    let total = chap
        .threads
        .values()
        .filter(|t| chap.thread_in_force(t))
        .count();
    out.extend_from_slice(format!("\nOpen threads: {total} (open.md)\n").as_bytes());
    out
}

pub(super) fn meta_bytes(meta: &Meta) -> Vec<u8> {
    use serde_json::{Map, Value, json};
    let numbers = |map: &BTreeMap<String, u64>| {
        map.iter()
            .map(|(k, v)| (k.clone(), json!(v)))
            .collect::<Map<_, Value>>()
    };
    let mut out = Map::new();
    out.insert("version".to_string(), json!(1));
    out.insert("decision_high".to_string(), json!(meta.decision_high));
    out.insert(
        "legacy".to_string(),
        Value::Object(
            meta.legacy
                .iter()
                .map(|(k, v)| (k.clone(), json!(v)))
                .collect(),
        ),
    );
    out.insert(
        "chain".to_string(),
        Value::Object(
            meta.chain
                .iter()
                .map(|(k, v)| (k.to_string(), json!(v)))
                .collect(),
        ),
    );
    out.insert(
        "thread_high".to_string(),
        Value::Object(numbers(&meta.thread_high)),
    );
    out.insert(
        "retired".to_string(),
        Value::Array(meta.retired.iter().map(|name| json!(name)).collect()),
    );
    out.insert("pause".to_string(), json!(meta.pause));
    out.insert("thread_ids".to_string(), json!(meta.thread_ids));
    let mut bytes = serde_json::to_vec_pretty(&Value::Object(out)).expect("meta is serializable");
    bytes.push(b'\n');
    bytes
}

fn as_u64(value: Option<&serde_json::Value>) -> Option<u64> {
    value?.as_u64()
}

pub(super) fn parse_meta(bytes: &[u8]) -> Option<Meta> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let obj = value.as_object()?;
    if obj.len() != 7 + usize::from(obj.contains_key("thread_ids")) {
        return None;
    }
    if as_u64(obj.get("version"))? != 1 {
        return None;
    }
    let decision_high = as_u64(obj.get("decision_high"))?;
    let legacy = obj
        .get("legacy")?
        .as_object()?
        .iter()
        .map(|(k, v)| {
            let ids = v
                .as_array()?
                .iter()
                .map(|n| n.as_u64().filter(|n| *n > 0))
                .collect::<Option<Vec<u64>>>()?;
            Some((k.clone(), ids))
        })
        .collect::<Option<BTreeMap<String, Vec<u64>>>>()?;
    let chain = obj
        .get("chain")?
        .as_object()?
        .iter()
        .map(|(k, v)| Some((number_of(k.as_bytes())?, v.as_u64().filter(|n| *n > 0)?)))
        .collect::<Option<BTreeMap<u64, u64>>>()?;
    let thread_high = obj
        .get("thread_high")?
        .as_object()?
        .iter()
        .map(|(k, v)| Some((k.clone(), v.as_u64()?)))
        .collect::<Option<BTreeMap<String, u64>>>()?;
    let retired = obj
        .get("retired")?
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect::<Option<BTreeSet<String>>>()?;
    let pause = match obj.get("pause")? {
        serde_json::Value::Null => None,
        serde_json::Value::String(text) => Some(text.clone()),
        _ => return None,
    };
    let thread_ids = match obj.get("thread_ids") {
        None => BTreeMap::new(),
        Some(v) => v
            .as_object()?
            .iter()
            .map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect::<Option<BTreeMap<String, String>>>()?,
    };
    Some(Meta {
        saved: true,
        decision_high,
        legacy,
        chain,
        thread_high,
        retired,
        pause,
        thread_ids,
    })
}

pub(super) fn read_meta(dir: &[u8]) -> Result<Option<Meta>, Vec<u8>> {
    let file = join(dir, STATE);
    match fs::symlink_metadata(fsp(&file)) {
        Ok(meta) if meta.file_type().is_file() => {}
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(None);
        }
        _ => return Err(file),
    }
    match read(&file).and_then(|bytes| parse_meta(&bytes)) {
        Some(meta) => Ok(Some(meta)),
        None => Err(file),
    }
}

pub(super) fn scan(dir: &[u8], chapters: &[Vec<u8>]) -> Result<Meta, Vec<u8>> {
    let mut meta = Meta::default();
    let mut next = 1u64;
    let mut v2_seen = false;
    let mut order = vec![GENERAL.to_vec()];
    order.extend(chapters.iter().cloned());
    for ch in &order {
        let tdir = if *ch == GENERAL {
            join(dir, b"topics")
        } else {
            cat(&[dir, b"/chapters/", ch, b"/topics"])
        };
        let files = if !exists(&tdir) {
            Vec::new()
        } else if !plain_dir(&tdir) {
            return Err(tdir);
        } else {
            glob_md(&tdir).map_err(|_| tdir.clone())?
        };
        for file in &files {
            let item = join(&tdir, file);
            let stem = &file[..file.len() - 3];
            let Some(bytes) = read(&item) else {
                return Err(item);
            };
            let topic = parse_topic(&bytes, stem, None).map_err(|()| item.clone())?;
            if !topic.legacy {
                v2_seen = true;
                for row in &topic.rows {
                    if let Row::Decision(d) = row {
                        meta.decision_high = meta.decision_high.max(d.number);
                    }
                }
                continue;
            }
            let count = topic.legacy_decisions() as u64;
            if count > 0 {
                let key = format!(
                    "{}.{}",
                    String::from_utf8_lossy(ch),
                    String::from_utf8_lossy(stem)
                );
                let mut ids = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    ids.push(next);
                    next += 1;
                }
                meta.legacy.insert(key, ids);
            }
        }
    }
    if v2_seen && !meta.legacy.is_empty() {
        return Err(join(dir, STATE));
    }
    meta.decision_high = meta.decision_high.max(next - 1);
    Ok(meta)
}

pub(super) fn thread_seed(chap: &Chapter) -> u64 {
    chap.threads.keys().max().copied().unwrap_or(0)
}

fn read_note(path: &[u8], checked: Option<&mut CheckedFiles>) -> Option<Vec<u8>> {
    let Some(checked) = checked else {
        return read(path);
    };
    let mut file = fs::File::open(fsp(path)).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    checked.insert(path.to_vec(), file);
    Some(bytes)
}

pub(super) fn load_threads(
    dir: &[u8],
    foreign: &dyn Fn(&[u8]) -> u8,
    mut checked: Option<&mut CheckedFiles>,
) -> R<(BTreeMap<u64, Thread>, bool)> {
    let open_file = join(dir, b"open.md");
    let mut threads = BTreeMap::new();
    match plain_file(&open_file)
        .then(|| read_note(&open_file, checked.as_deref_mut()))
        .flatten()
    {
        Some(bytes) => match parse_open(&bytes) {
            Ok(list) => {
                for t in list {
                    if threads.insert(t.number, t).is_some() {
                        return Err(foreign(&open_file));
                    }
                }
            }
            Err(()) => return Err(foreign(&open_file)),
        },
        None => return Err(foreign(&open_file)),
    }
    let history_file = join(dir, b"history.md");
    let has_history = match fs::symlink_metadata(fsp(&history_file)) {
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(_) => return Err(foreign(&history_file)),
    };
    if has_history {
        match plain_file(&history_file)
            .then(|| read_note(&history_file, checked))
            .flatten()
        {
            Some(bytes) => match parse_history(&bytes) {
                Ok(list) => {
                    for t in list {
                        if threads.insert(t.number, t).is_some() {
                            return Err(foreign(&history_file));
                        }
                    }
                }
                Err(()) => return Err(foreign(&history_file)),
            },
            None => return Err(foreign(&history_file)),
        }
    }
    Ok((threads, has_history))
}

pub(super) fn load(
    dir: &[u8],
    name: &[u8],
    meta: &Meta,
    foreign: &dyn Fn(&[u8]) -> u8,
    read_failed: &dyn Fn(&[u8]) -> u8,
    mut checked: Option<&mut CheckedFiles>,
) -> R<Chapter> {
    let about_file = join(dir, b"about.md");
    let (about, closed) = if name == GENERAL && !exists(&about_file) {
        (b"project-wide notes".to_vec(), None)
    } else {
        match plain_file(&about_file)
            .then(|| read_note(&about_file, checked.as_deref_mut()))
            .flatten()
            .and_then(|bytes| parse_about(&bytes))
        {
            Some((about, closed)) if !(name == GENERAL && closed.is_some()) => (about, closed),
            _ => return Err(foreign(&about_file)),
        }
    };
    let index_file = join(dir, b"index.md");
    let declared = match plain_file(&index_file)
        .then(|| read_note(&index_file, checked.as_deref_mut()))
        .flatten()
        .and_then(|bytes| parse_index(&bytes))
    {
        Some((names, _)) => names,
        None => return Err(foreign(&index_file)),
    };
    let (mut threads, has_history) = load_threads(dir, foreign, checked.as_deref_mut())?;
    let tdir = join(dir, b"topics");
    let files = if !exists(&tdir) {
        Vec::new()
    } else if !plain_dir(&tdir) {
        return Err(foreign(&tdir));
    } else {
        glob_md(&tdir).map_err(|_| read_failed(&tdir))?
    };
    for file in &files {
        let stem = &file[..file.len() - 3];
        let item = join(&tdir, file);
        if !declared.iter().any(|name| name.as_slice() == stem) || !plain_file(&item) {
            return Err(foreign(&item));
        }
    }
    for name in &declared {
        let item = cat(&[&tdir, b"/", name, b".md"]);
        if !is_file(&item) {
            return Err(foreign(&item));
        }
    }
    let mut topics = BTreeMap::new();
    for file in &files {
        let item = join(&tdir, file);
        let stem = file[..file.len() - 3].to_vec();
        let key = format!(
            "{}.{}",
            String::from_utf8_lossy(name),
            String::from_utf8_lossy(&stem)
        );
        let ids = meta.legacy.get(&key);
        let Some(bytes) = read_note(&item, checked.as_deref_mut()) else {
            return Err(foreign(&item));
        };
        let topic = match parse_topic(&bytes, &stem, ids.map(Vec::as_slice)) {
            Ok(topic) => topic,
            Err(()) => return Err(foreign(&item)),
        };
        if (topic.legacy && meta.saved && ids.is_none() && topic.legacy_decisions() != 0)
            || (!topic.legacy && ids.is_some())
        {
            return Err(foreign(&join(dir, STATE)));
        }
        topics.insert(stem, topic);
    }
    for t in threads.values_mut() {
        if !t.orphan {
            t.orphan = t.moved_to.is_some() || !topics.contains_key(&t.topic);
        }
    }
    Ok(Chapter {
        dir: dir.to_vec(),
        name: name.to_vec(),
        about,
        closed,
        topics,
        threads,
        has_history,
    })
}

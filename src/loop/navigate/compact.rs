use super::load;
use super::talk::{self, DayFile, Kind, Pieces};
use super::transcripts;
use super::{Nav, R, deny};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub(super) const ROLE: &str = include_str!("../../../loop/roles/compact.md");

const ABOUT: &str = "Made by `blt-loop navigate compact`. `navigate load` reads each section below in place of its parts of the day file; `navigate load --full` reads the day files.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Show,
    Draft,
    Write,
    Drop,
}

pub(super) fn parse_command(args: &[&[u8]]) -> Option<(Option<String>, Action)> {
    let (day, rest) = match args.split_first() {
        Some((first, rest)) if !first.starts_with(b"--") => {
            let text = std::str::from_utf8(first).ok()?;
            if !billet::clock::valid_date(text) {
                return None;
            }
            (Some(text.to_string()), rest)
        }
        _ => (None, args),
    };
    let action = match rest {
        [] => Action::Show,
        [b"--draft"] => Action::Draft,
        [b"--write"] => Action::Write,
        [b"--drop"] => Action::Drop,
        _ => return None,
    };
    Some((day, action))
}

pub(super) fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Person => "person",
        Kind::Navigator(None) => "navigator",
        _ => "report",
    }
}

fn part_id(name: &str, kind: Kind, raw: &str) -> String {
    let mut bytes = name.as_bytes().to_vec();
    bytes.push(b'\n');
    bytes.extend_from_slice(kind_word(kind).as_bytes());
    bytes.push(b'\n');
    bytes.extend_from_slice(words(raw).as_bytes());
    let hash = fnv1a(&bytes);
    format!("{:08x}", (hash >> 32) ^ (hash & 0xffff_ffff))
}

fn part_ids(name: &str, pieces: &Pieces) -> Vec<Option<String>> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    pieces
        .items
        .iter()
        .map(|item| {
            let kept = item.kept.as_ref()?;
            let id = part_id(name, kept.kind, &kept.raw);
            let count = seen.entry(id.clone()).or_default();
            *count += 1;
            Some(if *count == 1 {
                id
            } else {
                format!("{id}-{count}")
            })
        })
        .collect()
}

pub(super) fn words(raw: &str) -> &str {
    let rest = raw.split_once('\n').map_or("", |(_, rest)| rest);
    rest.strip_suffix('\n').unwrap_or(rest)
}

struct FileView {
    name: String,
    agent: String,
    sid: String,
    pieces: Pieces,
    ids: Vec<Option<String>>,
}

pub(super) struct DayView {
    day: String,
    files: Vec<FileView>,
}

struct Placed {
    file: usize,
    start: usize,
    end: usize,
    text: String,
}

impl DayView {
    pub(super) fn new(day: &str, files: &[&DayFile]) -> DayView {
        let files = files
            .iter()
            .map(|file| {
                let name = file
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let agent = file
                    .key
                    .split_once(':')
                    .map_or(file.key.as_str(), |(agent, _)| agent)
                    .to_string();
                let pieces = talk::pieces(file);
                let ids = part_ids(&name, &pieces);
                FileView {
                    name,
                    agent,
                    sid: file.sid.clone(),
                    pieces,
                    ids,
                }
            })
            .collect();
        DayView {
            day: day.to_string(),
            files,
        }
    }

    fn find(&self, id: &str) -> Option<(usize, usize)> {
        self.files.iter().enumerate().find_map(|(index, file)| {
            file.ids
                .iter()
                .position(|item| item.as_deref() == Some(id))
                .map(|item| (index, item))
        })
    }

    pub(super) fn normal_text(&self) -> String {
        self.text_with(&[])
    }

    fn text_with(&self, placed: &[Placed]) -> String {
        let mut text = format!("\n# {}\n", self.day);
        let parts: Vec<String> = self
            .files
            .iter()
            .enumerate()
            .map(|(index, file)| {
                if file.pieces.items.is_empty() {
                    return String::new();
                }
                let mut out = file.pieces.head.clone();
                let mut item = 0;
                while item < file.pieces.items.len() {
                    match placed
                        .iter()
                        .find(|place| place.file == index && place.start == item)
                    {
                        Some(place) => {
                            out.push_str(&place.text);
                            item = place.end + 1;
                        }
                        None => {
                            out.push_str(&file.pieces.items[item].text);
                            item += 1;
                        }
                    }
                }
                out
            })
            .filter(|text| !text.is_empty())
            .collect();
        text.push_str(&parts.join("\n"));
        text
    }

    fn range_text(&self, file: usize, start: usize, end: usize) -> String {
        self.files[file].pieces.items[start..=end]
            .iter()
            .map(|item| item.text.as_str())
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Whole,
    Short,
    Pointer,
    Mixed,
}

impl Form {
    fn parse(text: &str) -> Option<Form> {
        match text {
            "whole" => Some(Form::Whole),
            "short" => Some(Form::Short),
            "pointer" => Some(Form::Pointer),
            "mixed" => Some(Form::Mixed),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Form::Whole => "whole",
            Form::Short => "short",
            Form::Pointer => "pointer",
            Form::Mixed => "mixed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Quote {
    id: String,
    from: Option<String>,
    to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TextLine {
    Plain(String),
    Quote(Quote),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Quote,
    From,
    To,
}

fn text_lines(lines: &[(usize, String)], problems: &mut Vec<String>) -> Vec<TextLine> {
    let mut out = Vec::new();
    let mut last = None;
    for (number, line) in lines {
        if let Some(rest) = line.strip_prefix('\\') {
            out.push(TextLine::Plain(rest.to_string()));
            last = None;
            continue;
        }
        if let Some(id) = line.strip_prefix("Quote: ") {
            out.push(TextLine::Quote(Quote {
                id: id.trim().to_string(),
                from: None,
                to: None,
            }));
            last = Some(Last::Quote);
            continue;
        }
        let (is_from, bytes) = if let Some(bytes) = line.strip_prefix("From: ") {
            (true, bytes)
        } else if let Some(bytes) = line.strip_prefix("To: ") {
            (false, bytes)
        } else {
            out.push(TextLine::Plain(line.clone()));
            last = None;
            continue;
        };
        let quote = match out.last_mut() {
            Some(TextLine::Quote(quote)) => Some(quote),
            _ => None,
        };
        match (last, is_from, quote) {
            (Some(Last::Quote), true, Some(quote)) => {
                quote.from = Some(bytes.to_string());
                last = Some(Last::From);
            }
            (Some(Last::Quote | Last::From), false, Some(quote)) => {
                quote.to = Some(bytes.to_string());
                last = Some(Last::To);
            }
            (Some(Last::From), true, _) | (Some(Last::To), false, _) => {
                problems.push(format!("line {number}: From or To given twice"));
            }
            _ => problems.push(format!("line {number}: From or To not under a Quote")),
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
struct Section {
    topic: String,
    range: Option<String>,
    proposal: Option<String>,
    choice: Option<String>,
    text: Option<Vec<String>>,
    lines: Vec<TextLine>,
}

struct Draft {
    sections: Vec<Section>,
    problems: Vec<String>,
}

fn split_lines(input: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = input.split('\n').collect();
    if input.ends_with('\n') || input.is_empty() {
        lines.pop();
    }
    lines
}

fn parse_draft(input: &str) -> Draft {
    let mut sections: Vec<Section> = Vec::new();
    let mut texts: Vec<Vec<(usize, String)>> = Vec::new();
    let mut problems = Vec::new();
    let mut in_text = false;
    for (index, line) in split_lines(input).into_iter().enumerate() {
        let number = index + 1;
        if let Some(topic) = line.strip_prefix("# ") {
            sections.push(Section {
                topic: topic.trim().to_string(),
                ..Section::default()
            });
            texts.push(Vec::new());
            in_text = false;
            continue;
        }
        let (Some(section), Some(text)) = (sections.last_mut(), texts.last_mut()) else {
            if !line.trim().is_empty() {
                problems.push(format!("line {number}: text before the first section"));
            }
            continue;
        };
        let text_line = line.trim_end() == "Text:";
        if in_text && !text_line {
            text.push((number, line.to_string()));
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        if text_line {
            if section.text.is_some() {
                problems.push(format!("line {number}: given twice"));
                continue;
            }
            section.text = Some(Vec::new());
            in_text = true;
            continue;
        }
        let slot = match line.split_once(':') {
            Some(("Range", value)) => Some((&mut section.range, value)),
            Some(("Proposal", value)) => Some((&mut section.proposal, value)),
            Some(("Choice", value)) => Some((&mut section.choice, value)),
            _ => None,
        };
        match slot {
            Some((slot, _)) if slot.is_some() => {
                problems.push(format!("line {number}: given twice"));
            }
            Some((slot, value)) => *slot = Some(value.trim().to_string()),
            None => problems.push(format!("line {number}: unknown line")),
        }
    }
    for (section, mut text) in sections.iter_mut().zip(texts) {
        while text.last().is_some_and(|(_, line)| line.trim().is_empty()) {
            text.pop();
        }
        if section.text.is_some() {
            section.lines = text_lines(&text, &mut problems);
            section.text = Some(text.into_iter().map(|(_, line)| line).collect());
        }
    }
    let mut lines: Vec<(usize, String)> = problems
        .into_iter()
        .map(|line| {
            let number = line
                .strip_prefix("line ")
                .and_then(|rest| rest.split(':').next())
                .and_then(|digits| digits.parse().ok())
                .unwrap_or(0);
            (number, line)
        })
        .collect();
    lines.sort_by_key(|(number, _)| *number);
    Draft {
        sections,
        problems: lines.into_iter().map(|(_, line)| line).collect(),
    }
}

#[derive(Clone)]
struct Earlier {
    number: usize,
    file: usize,
    start: usize,
    end: usize,
    key: (String, usize, usize),
}

struct Checked {
    file: usize,
    start: usize,
    end: usize,
    form: Form,
    taken: Vec<String>,
}

struct Outcome {
    reasons: Vec<String>,
    place: Option<Earlier>,
    checked: Option<Checked>,
}

fn count_in(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let (hay, need) = (haystack.as_bytes(), needle.as_bytes());
    (0..=hay.len().saturating_sub(need.len()))
        .filter(|at| hay[*at..].starts_with(need))
        .count()
}

fn take<'a>(words: &'a str, quote: &Quote) -> Result<&'a str, String> {
    let bytes = words.as_bytes();
    let id = &quote.id;
    let (start, from_end) = match &quote.from {
        None => (0, 0),
        Some(from) => match count_in(words, from) {
            0 => return Err(format!("From not found in {id}")),
            1 => {
                let at = words.find(from.as_str()).unwrap_or(0);
                (at, at + from.len())
            }
            count => return Err(format!("From found {count} times in {id}")),
        },
    };
    let end = match &quote.to {
        None => words.len(),
        Some(to) if to.is_empty() => return Err(format!("To not found in {id}")),
        Some(to) => (start..=bytes.len().saturating_sub(to.len()))
            .find(|at| bytes[*at..].starts_with(to.as_bytes()) && at + to.len() >= from_end)
            .map(|at| at + to.len())
            .ok_or_else(|| format!("To not found in {id}"))?,
    };
    words
        .get(start..end)
        .ok_or_else(|| format!("To not found in {id}"))
}

fn check(view: &DayView, section: &Section, earlier: &[Earlier], number: usize) -> Outcome {
    let mut reasons = Vec::new();
    if section.topic.is_empty() {
        reasons.push("no topic".to_string());
    }
    let range = match &section.range {
        None => {
            reasons.push("no Range".to_string());
            None
        }
        Some(value) => {
            let ids: Vec<&str> = value.split_whitespace().collect();
            if ids.len() == 2 {
                let (first, last) = (view.find(ids[0]), view.find(ids[1]));
                if first.is_none() {
                    reasons.push(format!("unknown ID {}", ids[0]));
                }
                if last.is_none() && ids[1] != ids[0] {
                    reasons.push(format!("unknown ID {}", ids[1]));
                }
                match (first, last) {
                    (Some(first), Some(last)) if first.0 != last.0 => {
                        reasons.push(format!("{} and {} in different day files", ids[0], ids[1]));
                        None
                    }
                    (Some(first), Some(last)) if first.1 > last.1 => {
                        reasons.push(format!("{} after {}", ids[0], ids[1]));
                        None
                    }
                    (Some(first), Some(last)) => Some((first.0, first.1, last.1)),
                    _ => None,
                }
            } else {
                reasons.push("bad Range".to_string());
                None
            }
        }
    };
    let proposal = match &section.proposal {
        None => {
            reasons.push("no Proposal".to_string());
            None
        }
        Some(value) => {
            let form = Form::parse(value);
            if form.is_none() {
                reasons.push("bad Proposal".to_string());
            }
            form
        }
    };
    let form = match &section.choice {
        None => proposal,
        Some(value) => {
            let form = Form::parse(value);
            if form.is_none() {
                reasons.push("bad Choice".to_string());
            }
            form
        }
    };
    let place = range.map(|(file, start, end)| Earlier {
        number,
        file,
        start,
        end,
        key: (
            view.files[file].pieces.items[start].from.clone(),
            file,
            start,
        ),
    });
    if let Some(place) = &place {
        let overlap = earlier.iter().find(|item| {
            item.file == place.file && !(place.end < item.start || place.start > item.end)
        });
        if let Some(item) = overlap {
            reasons.push(format!("overlaps section {}", item.number));
        } else if let Some(item) = earlier.iter().find(|item| place.key < item.key) {
            reasons.push(format!("before section {} in time", item.number));
        }
    }
    let mut taken = Vec::new();
    if let Some(form) = form
        && form != Form::Whole
    {
        match &section.text {
            None => reasons.push("no Text".to_string()),
            Some(text) if text.is_empty() => reasons.push("empty Text".to_string()),
            Some(text) => {
                let quotes: Vec<&Quote> = section
                    .lines
                    .iter()
                    .filter_map(|line| match line {
                        TextLine::Quote(quote) => Some(quote),
                        TextLine::Plain(_) => None,
                    })
                    .collect();
                match form {
                    Form::Pointer if text.len() != 1 => {
                        reasons.push("pointer text not one line".to_string());
                    }
                    _ => {}
                }
                match form {
                    Form::Pointer if !quotes.is_empty() => {
                        reasons.push("quote in a pointer text".to_string());
                    }
                    Form::Short if !quotes.is_empty() => {
                        reasons.push("quote in a short text".to_string());
                    }
                    Form::Mixed if quotes.is_empty() => {
                        reasons.push("mixed text with no quote".to_string());
                    }
                    _ => {}
                }
                if form == Form::Mixed {
                    for quote in quotes {
                        let Some((file, item)) = view.find(&quote.id) else {
                            reasons.push(format!("quote of unknown ID {}", quote.id));
                            continue;
                        };
                        if let Some(place) = &place
                            && (file != place.file || item < place.start || item > place.end)
                        {
                            reasons.push(format!("quote of {} not in this section", quote.id));
                            continue;
                        }
                        let raw = view.files[file].pieces.items[item]
                            .kept
                            .as_ref()
                            .map_or("", |kept| kept.raw.as_str());
                        match take(words(raw), quote) {
                            Ok(piece) => taken.push(piece.to_string()),
                            Err(reason) => reasons.push(reason),
                        }
                    }
                }
            }
        }
    }
    let checked = match (&place, form) {
        (Some(place), Some(form)) if reasons.is_empty() => Some(Checked {
            file: place.file,
            start: place.start,
            end: place.end,
            form,
            taken,
        }),
        _ => None,
    };
    Outcome {
        reasons,
        place,
        checked,
    }
}

fn check_draft(view: &DayView, draft: &Draft) -> Result<Vec<Checked>, Vec<String>> {
    let mut problems = draft.problems.clone();
    if draft.sections.is_empty() {
        problems.push("no section".to_string());
    }
    let mut earlier = Vec::new();
    let mut done = Vec::new();
    for (index, section) in draft.sections.iter().enumerate() {
        let number = index + 1;
        let outcome = check(view, section, &earlier, number);
        for reason in &outcome.reasons {
            problems.push(format!("section {number} \"{}\": {reason}", section.topic));
        }
        if let Some(place) = outcome.place {
            earlier.push(place);
        }
        if let Some(checked) = outcome.checked {
            done.push(checked);
        }
    }
    if problems.is_empty() {
        Ok(done)
    } else {
        Err(problems)
    }
}

fn kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

fn lines_of(text: &str) -> usize {
    text.strip_suffix('\n').unwrap_or(text).split('\n').count()
}

fn time_and_kind(view: &DayView, id: &str) -> String {
    view.find(id)
        .and_then(|(file, item)| {
            let item = &view.files[file].pieces.items[item];
            let kept = item.kept.as_ref()?;
            Some(format!("{} {}", item.from, talk::kind_name(kept.kind)))
        })
        .unwrap_or_default()
}

fn quote_ids(section: &Section) -> impl Iterator<Item = &str> {
    section.lines.iter().filter_map(|line| match line {
        TextLine::Quote(quote) => Some(quote.id.as_str()),
        TextLine::Plain(_) => None,
    })
}

fn render(view: &DayView, section: &Section, checked: &Checked) -> String {
    let file = &view.files[checked.file];
    if checked.form == Form::Whole {
        return view.range_text(checked.file, checked.start, checked.end);
    }
    let intro = format!(
        "(Short form of the talk \"{}\", {}-{}, original in {})",
        section.topic,
        file.pieces.items[checked.start].from,
        file.pieces.items[checked.end].to,
        file.name
    );
    if checked.form == Form::Pointer {
        let text = match section.lines.first() {
            Some(TextLine::Plain(line)) => line.as_str(),
            _ => "",
        };
        return format!("\n{intro} {text}\n");
    }
    let mut out = format!("\n{intro}\n");
    let mut taken = checked.taken.iter();
    for line in &section.lines {
        match line {
            TextLine::Plain(text) => {
                out.push_str(text);
                out.push('\n');
            }
            TextLine::Quote(quote) => {
                let piece = taken.next().map_or("", String::as_str);
                out.push_str(&format!(
                    "## {}, quote, lines: {}\n{piece}",
                    time_and_kind(view, &quote.id),
                    lines_of(piece)
                ));
                if !piece.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
    }
    out
}

fn placed(view: &DayView, sections: &[(&Section, &Checked)]) -> Vec<Placed> {
    sections
        .iter()
        .map(|(section, checked)| Placed {
            file: checked.file,
            start: checked.start,
            end: checked.end,
            text: render(view, section, checked),
        })
        .collect()
}

fn cell(text: &str) -> String {
    text.replace('\\', "\\\\").replace('|', "\\|")
}

fn table(view: &DayView, sections: &[(&Section, &Checked)]) -> String {
    let mut out = String::from(
        "| No. | Time | Topic | Before | Proposal | Choice | After |\n| --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for (index, (section, checked)) in sections.iter().enumerate() {
        let items = &view.files[checked.file].pieces.items;
        out.push_str(&format!(
            "| {} | {}-{} | {} | {} | {} | {} | {} |\n",
            index + 1,
            items[checked.start].from,
            items[checked.end].to,
            cell(&section.topic),
            kb(view
                .range_text(checked.file, checked.start, checked.end)
                .len()),
            section.proposal.as_deref().unwrap_or("-"),
            section.choice.as_deref().unwrap_or("-"),
            kb(render(view, section, checked).len())
        ));
    }
    for (index, file) in view.files.iter().enumerate() {
        let mut item = 0;
        while item < file.pieces.items.len() {
            if let Some((_, checked)) = sections
                .iter()
                .find(|(_, checked)| checked.file == index && checked.start == item)
            {
                item = checked.end + 1;
                continue;
            }
            let start = item;
            while item < file.pieces.items.len()
                && !sections
                    .iter()
                    .any(|(_, checked)| checked.file == index && checked.start == item)
            {
                item += 1;
            }
            out.push_str(&format!(
                "{}-{} in no section: loaded in the normal way\n",
                file.pieces.items[start].from,
                file.pieces.items[item - 1].to
            ));
        }
    }
    out.push_str(&format!(
        "Before: {}, after: {}\n",
        kb(view.normal_text().len()),
        kb(view.text_with(&placed(view, sections)).len())
    ));
    out
}

fn with_id(item_text: &str, id: &str) -> String {
    let body = item_text.strip_prefix('\n').unwrap_or(item_text);
    match body.split_once('\n') {
        Some((heading, rest)) => format!("\n{heading} [{id}]\n{rest}"),
        None => format!("\n{body} [{id}]"),
    }
}

fn view_text(view: &DayView, sections: &[(&Section, &Checked)]) -> String {
    let mut text = format!("\n# {}\n", view.day);
    let mut parts = Vec::new();
    for (index, file) in view.files.iter().enumerate() {
        if file.pieces.items.is_empty() {
            continue;
        }
        let mut out = file.pieces.head.clone();
        for (item, piece) in file.pieces.items.iter().enumerate() {
            for (number, (section, checked)) in sections.iter().enumerate() {
                if checked.file == index && checked.start == item {
                    out.push_str(&format!(
                        "\n>>> Section {} \"{}\": {} to {}, proposal {}, choice {}\n",
                        number + 1,
                        section.topic,
                        file.ids[checked.start].as_deref().unwrap_or("-"),
                        file.ids[checked.end].as_deref().unwrap_or("-"),
                        section.proposal.as_deref().unwrap_or("-"),
                        section.choice.as_deref().unwrap_or("-")
                    ));
                }
            }
            match &file.ids[item] {
                Some(id) => out.push_str(&with_id(&piece.text, id)),
                None => out.push_str(&piece.text),
            }
            for (number, (_, checked)) in sections.iter().enumerate() {
                if checked.file == index && checked.end == item {
                    out.push_str(&format!("\n<<< End of section {}\n", number + 1));
                }
            }
        }
        parts.push(out);
    }
    text.push_str(&parts.join("\n"));
    text
}

fn start_of(words: &str) -> String {
    words
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(60)
        .collect()
}

fn index_text(view: &DayView) -> String {
    let mut out = format!(
        "# Index of {}\nOne line for each kept part: ID TIME KIND SIZE START (SIZE in bytes, START the first 60 letters of the words), and each line in brackets.\n",
        view.day
    );
    for file in &view.files {
        if file.pieces.items.is_empty() {
            continue;
        }
        out.push_str(&format!("\nDay file: {}\n", file.name));
        for (item, piece) in file.pieces.items.iter().enumerate() {
            match (&piece.kept, &file.ids[item]) {
                (Some(kept), Some(id)) => {
                    let kind = kind_word(kept.kind);
                    out.push_str(&format!(
                        "{id} {} {kind} {} {}\n",
                        piece.from,
                        kept.raw.len(),
                        start_of(words(&kept.raw))
                    ));
                }
                _ => {
                    out.push_str(piece.text.trim_matches('\n'));
                    out.push('\n');
                }
            }
        }
    }
    out
}

struct Stored {
    topic: String,
    file: String,
    range: String,
    choice: Form,
    text: Vec<String>,
    copies: Vec<String>,
}

struct CompactFile {
    day: String,
    sections: Vec<Stored>,
}

impl Stored {
    fn section(&self, problems: &mut Vec<String>) -> Section {
        let text = (self.choice != Form::Whole).then(|| self.text.clone());
        let numbered: Vec<(usize, String)> = self
            .text
            .iter()
            .enumerate()
            .map(|(index, line)| (index + 1, line.clone()))
            .collect();
        let lines = if text.is_some() {
            text_lines(&numbered, problems)
        } else {
            Vec::new()
        };
        Section {
            topic: self.topic.clone(),
            range: Some(self.range.clone()),
            proposal: Some(self.choice.name().to_string()),
            choice: Some(self.choice.name().to_string()),
            text,
            lines,
        }
    }
}

fn compact_text(view: &DayView, sections: &[(&Section, &Checked)]) -> String {
    let mut out = format!("# Compact of the talk of {}\n\n{ABOUT}\n", view.day);
    for file in &view.files {
        let Some(first) = file.pieces.items.first() else {
            continue;
        };
        let last = &file.pieces.items[file.pieces.items.len() - 1];
        out.push_str(&format!(
            "\n## Day file {}\nAgent: {}\nSession: {}\nTime: {}-{}\n",
            file.name, file.agent, file.sid, first.from, last.to
        ));
    }
    for (index, (section, checked)) in sections.iter().enumerate() {
        let file = &view.files[checked.file];
        out.push_str(&format!(
            "\n## Section {}\nTopic: {}\nDay file: {}\nRange: {} {}\nTime: {}-{}\nProposal: {}\nChoice: {}\n",
            index + 1,
            section.topic,
            file.name,
            file.ids[checked.start].as_deref().unwrap_or("-"),
            file.ids[checked.end].as_deref().unwrap_or("-"),
            file.pieces.items[checked.start].from,
            file.pieces.items[checked.end].to,
            section.proposal.as_deref().unwrap_or("-"),
            checked.form.name()
        ));
        if checked.form == Form::Whole {
            continue;
        }
        let text = section.text.as_deref().unwrap_or_default();
        out.push_str(&format!("Text, lines: {}\n", text.len()));
        for line in text {
            out.push_str(line);
            out.push('\n');
        }
        for (number, (piece, id)) in checked.taken.iter().zip(quote_ids(section)).enumerate() {
            out.push_str(&format!(
                "Quote {}: {} {id}, bytes: {}\n{piece}\n",
                number + 1,
                time_and_kind(view, id),
                piece.len()
            ));
        }
    }
    out
}

struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn line(&mut self) -> Result<&'a str, String> {
        let (line, rest) = self
            .rest
            .split_once('\n')
            .ok_or_else(|| "it ends in the middle of a line".to_string())?;
        self.rest = rest;
        Ok(line)
    }

    fn field(&mut self, name: &str) -> Result<&'a str, String> {
        let line = self.line()?;
        line.strip_prefix(name)
            .and_then(|rest| rest.strip_prefix(": "))
            .ok_or_else(|| format!("no {name} line"))
    }

    fn bytes(&mut self, count: usize) -> Result<&'a str, String> {
        let piece = self
            .rest
            .get(..count)
            .ok_or_else(|| "a quote is cut".to_string())?;
        let rest = self.rest[count..]
            .strip_prefix('\n')
            .ok_or_else(|| "a quote is cut".to_string())?;
        self.rest = rest;
        Ok(piece)
    }
}

fn number_after(line: &str, prefix: &str) -> Option<usize> {
    let digits = line.strip_prefix(prefix)?;
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

fn read_compact(text: &str) -> Result<CompactFile, String> {
    let mut cursor = Cursor { rest: text };
    let day = cursor
        .line()?
        .strip_prefix("# Compact of the talk of ")
        .filter(|day| billet::clock::valid_date(day))
        .ok_or_else(|| "no title line".to_string())?
        .to_string();
    if !cursor.line()?.is_empty() || cursor.line()? != ABOUT {
        return Err("no line about the file".to_string());
    }
    let mut files: Vec<String> = Vec::new();
    let mut sections: Vec<Stored> = Vec::new();
    while !cursor.rest.is_empty() {
        let line = cursor.line()?;
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix("## Day file ") {
            cursor.field("Agent")?;
            cursor.field("Session")?;
            cursor.field("Time")?;
            files.push(name.to_string());
            continue;
        }
        if number_after(line, "## Section ") != Some(sections.len() + 1) {
            return Err(format!("unknown line {line:?}"));
        }
        let topic = cursor.field("Topic")?.to_string();
        let file = cursor.field("Day file")?.to_string();
        let range = cursor.field("Range")?.to_string();
        if !files.contains(&file) {
            return Err(format!(
                "section {} is in {file}, a day file it does not name",
                sections.len() + 1
            ));
        }
        cursor.field("Time")?;
        Form::parse(cursor.field("Proposal")?)
            .ok_or_else(|| format!("bad Proposal in section {}", sections.len() + 1))?;
        let choice = Form::parse(cursor.field("Choice")?)
            .ok_or_else(|| format!("bad Choice in section {}", sections.len() + 1))?;
        let mut text = Vec::new();
        let mut copies = Vec::new();
        if choice != Form::Whole {
            let count = number_after(cursor.line()?, "Text, lines: ")
                .ok_or_else(|| format!("no Text line in section {}", sections.len() + 1))?;
            for _ in 0..count {
                text.push(cursor.line()?.to_string());
            }
            let numbered: Vec<(usize, String)> = text.iter().cloned().enumerate().collect();
            let quotes = text_lines(&numbered, &mut Vec::new())
                .iter()
                .filter(|line| matches!(line, TextLine::Quote(_)))
                .count();
            for number in 1..=quotes {
                let size = cursor
                    .line()?
                    .strip_prefix(&format!("Quote {number}: "))
                    .and_then(|rest| rest.rsplit_once(", bytes: "))
                    .and_then(|(_, size)| number_after(size, ""))
                    .ok_or_else(|| {
                        format!("no Quote {number} in section {}", sections.len() + 1)
                    })?;
                copies.push(cursor.bytes(size)?.to_string());
            }
        }
        sections.push(Stored {
            topic,
            file,
            range,
            choice,
            text,
            copies,
        });
    }
    Ok(CompactFile { day, sections })
}

fn check_stored(
    view: &DayView,
    stored: &Stored,
    earlier: &[Earlier],
    number: usize,
) -> (Section, Outcome) {
    let mut problems = Vec::new();
    let section = stored.section(&mut problems);
    let mut outcome = check(view, &section, earlier, number);
    outcome.reasons.splice(0..0, problems);
    if let Some(checked) = &outcome.checked {
        if view.files[checked.file].name != stored.file {
            outcome
                .reasons
                .push(format!("range not in {}", stored.file));
        }
        for ((taken, copy), id) in checked
            .taken
            .iter()
            .zip(&stored.copies)
            .zip(quote_ids(&section))
        {
            if taken != copy {
                outcome.reasons.push(format!("quote of {id} changed"));
            }
        }
    }
    if !outcome.reasons.is_empty() {
        outcome.checked = None;
    }
    (section, outcome)
}

fn compact_path(dir: &Path, day: &str) -> PathBuf {
    dir.join("talks").join(format!("{day}.compact.md"))
}

#[derive(Default)]
pub(super) struct CompactDay {
    pub(super) text: Option<String>,
    pub(super) warnings: Vec<String>,
    pub(super) file: bool,
}

fn compact_of_day(raw: Vec<u8>, day: &str) -> Result<CompactFile, String> {
    let file = String::from_utf8(raw)
        .map_err(|_| "it is not UTF-8".to_string())
        .and_then(|text| read_compact(&text))?;
    if file.day == day {
        Ok(file)
    } else {
        Err(format!("it is of {}", file.day))
    }
}

pub(super) fn compact_day(dir: &Path, view: &DayView) -> CompactDay {
    let path = compact_path(dir, &view.day);
    let mut warnings = Vec::new();
    let raw = match fs::read(&path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return CompactDay {
                warnings,
                ..CompactDay::default()
            };
        }
        Err(error) => {
            warnings.push(format!(
                "Compact file of {} not used: cannot read {}: {error}",
                view.day,
                path.display()
            ));
            return CompactDay {
                warnings,
                ..CompactDay::default()
            };
        }
    };
    let file = match compact_of_day(raw, &view.day) {
        Ok(file) => file,
        Err(reason) => {
            warnings.push(format!(
                "Compact file of {} not used: cannot read {}: {reason}",
                view.day,
                path.display()
            ));
            return CompactDay {
                warnings,
                ..CompactDay::default()
            };
        }
    };
    let mut earlier = Vec::new();
    let mut used: Vec<(Section, Checked)> = Vec::new();
    for (index, stored) in file.sections.iter().enumerate() {
        let (section, outcome) = check_stored(view, stored, &earlier, index + 1);
        if let Some(place) = outcome.place.clone()
            && outcome.reasons.is_empty()
        {
            earlier.push(place);
        }
        match outcome.checked {
            Some(checked) => used.push((section, checked)),
            None => warnings.push(format!(
                "Compact file of {}: section {} \"{}\" not used, read in the normal way: {}",
                view.day,
                index + 1,
                stored.topic,
                outcome.reasons.join("; ")
            )),
        }
    }
    if used.is_empty() {
        return CompactDay {
            text: None,
            warnings,
            file: true,
        };
    }
    let pairs: Vec<(&Section, &Checked)> = used.iter().map(|(s, c)| (s, c)).collect();
    CompactDay {
        text: Some(view.text_with(&placed(view, &pairs))),
        warnings,
        file: true,
    }
}

fn draft_from(view: &DayView, file: &CompactFile) -> (Option<String>, Vec<String>) {
    let mut earlier = Vec::new();
    let mut out = String::new();
    let mut left = Vec::new();
    for (index, stored) in file.sections.iter().enumerate() {
        let (section, outcome) = check_stored(view, stored, &earlier, index + 1);
        if outcome.checked.is_none() {
            left.push(format!(
                "Left out: section {} \"{}\": {}",
                index + 1,
                stored.topic,
                outcome.reasons.join("; ")
            ));
            continue;
        }
        if let Some(place) = outcome.place {
            earlier.push(place);
        }
        out.push_str(&format!(
            "# {}\nRange: {}\nProposal: {}\nChoice: {}\n",
            section.topic,
            stored.range,
            stored.choice.name(),
            stored.choice.name()
        ));
        if stored.choice != Form::Whole {
            out.push_str("Text:\n");
            for line in &stored.text {
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push('\n');
    }
    ((!out.is_empty()).then_some(out), left)
}

pub(super) fn drafts(dir: &Path) -> Vec<String> {
    let mut days: Vec<String> = fs::read_dir(dir.join("compact"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let day = name.strip_suffix(".md")?;
            billet::clock::valid_date(day).then(|| day.to_string())
        })
        .collect();
    days.sort();
    days
}

fn unreadable(what: &str, path: &Path, error: &io::Error, next: &str) -> u8 {
    deny(&[
        format!("cannot read {what} {}: {error}", path.display()).as_bytes(),
        next.as_bytes(),
    ])
}

fn read_lines(index: &Path, view: &Path) -> String {
    format!(
        "Read {} now, whole.\nWhen this talk is not in your context (another session, an older day, after a compaction), read {} too, whole, in parts if needed.\n",
        index.display(),
        view.display()
    )
}

impl Nav {
    pub(super) fn compact(&mut self, day: Option<String>, action: Action) -> R<()> {
        let dir = transcripts::state_dir(&self.root_path);
        let current = transcripts::current_session();
        let owner = current.as_ref().map(|session| load::owner(&dir, session));
        let other = owner.as_ref().and_then(load::Owner::line);
        let joining = current
            .as_ref()
            .zip(owner.as_ref())
            .filter(|_| other.is_none());
        let (mut warnings, files) = load::refreshed(&self.root_path, &dir, joining);
        if let Some(line) = &other {
            self.emit(line.as_bytes());
        }
        let day = day.unwrap_or_else(load::today);
        let list: Vec<&DayFile> = files.iter().filter(|file| file.day == day).collect();
        let loop_name = String::from_utf8_lossy(&self.loop_name).into_owned();
        if !list.iter().any(|file| talk::has_talk(file)) {
            print_warnings(&warnings);
            return Err(deny(&[
                format!("no talk on {day}").as_bytes(),
                format!("Next: run {loop_name} navigate load --list to see the days with talk")
                    .as_bytes(),
            ]));
        }
        let view = DayView::new(&day, &list);
        let work = dir.join("compact");
        let draft_path = work.join(format!("{day}.md"));
        let view_path = work.join(format!("{day}.view.md"));
        let index_path = work.join(format!("{day}.index.md"));
        let file_path = compact_path(&dir, &day);
        let again = format!(
            "Next: fix the draft, then run {loop_name} navigate compact {day} --draft again"
        );
        let fix_write = format!(
            "Next: fix the problem, then run {loop_name} navigate compact {day} --write again"
        );
        match action {
            Action::Drop => {
                let line = match fs::remove_file(&draft_path) {
                    Ok(()) => format!("Draft removed: {}\n", draft_path.display()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        format!("No draft of a compact for {day}.\n")
                    }
                    Err(error) => {
                        print_warnings(&warnings);
                        return Err(deny(&[format!(
                            "cannot remove {}: {error}",
                            draft_path.display()
                        )
                        .as_bytes()]));
                    }
                };
                let mut out = String::new();
                for warning in &warnings {
                    out.push_str(warning);
                    out.push('\n');
                }
                out.push_str(&line);
                self.emit(out.as_bytes());
                return Ok(());
            }
            Action::Write => {
                let input = match fs::read(&draft_path) {
                    Ok(input) => input,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        print_warnings(&warnings);
                        return Err(deny(&[
                            format!("no draft of a compact for {day}").as_bytes(),
                            format!("Next: run {loop_name} navigate compact {day}, then give the draft with --draft").as_bytes(),
                        ]));
                    }
                    Err(error) => {
                        print_warnings(&warnings);
                        return Err(unreadable("the draft", &draft_path, &error, &fix_write));
                    }
                };
                let mut draft = parse_draft(&String::from_utf8_lossy(&input));
                if let Err(problems) = check_draft(&view, &draft) {
                    print_warnings(&warnings);
                    return Err(refused(&problems, &again));
                }
                for section in &mut draft.sections {
                    if section.choice.is_none() {
                        section.choice = Some(Form::Whole.name().to_string());
                    }
                }
                let checked = match check_draft(&view, &draft) {
                    Ok(checked) => checked,
                    Err(problems) => {
                        print_warnings(&warnings);
                        return Err(refused(&problems, &again));
                    }
                };
                let pairs: Vec<(&Section, &Checked)> =
                    draft.sections.iter().zip(checked.iter()).collect();
                let text = compact_text(&view, &pairs);
                let old = match fs::read(&file_path) {
                    Ok(bytes) => Some(bytes),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                    Err(error) => {
                        print_warnings(&warnings);
                        return Err(unreadable(
                            "the compact file",
                            &file_path,
                            &error,
                            &fix_write,
                        ));
                    }
                };
                if let Err(error) = talk::private_dir(&dir.join("talks"))
                    .and_then(|()| talk::write_private(&file_path, text.as_bytes()))
                {
                    print_warnings(&warnings);
                    return Err(deny(&[format!(
                        "cannot write {}: {error}",
                        file_path.display()
                    )
                    .as_bytes()]));
                }
                if let Err(error) = fs::remove_file(&draft_path) {
                    let put_back = match &old {
                        Some(bytes) => talk::write_private(&file_path, bytes),
                        None => fs::remove_file(&file_path),
                    };
                    print_warnings(&warnings);
                    let mut lines = vec![format!(
                        "cannot remove the draft {}: {error}",
                        draft_path.display()
                    )];
                    match put_back {
                        Ok(()) => lines.push(format!(
                            "The compact file is as before: {}",
                            file_path.display()
                        )),
                        Err(error) => lines.push(format!(
                            "cannot put back the compact file {}: {error}",
                            file_path.display()
                        )),
                    }
                    lines.push(fix_write.clone());
                    let lines: Vec<&[u8]> = lines.iter().map(|line| line.as_bytes()).collect();
                    return Err(deny(&lines));
                }
                let mut out = String::new();
                for warning in &warnings {
                    out.push_str(warning);
                    out.push('\n');
                }
                out.push_str(&table(&view, &pairs));
                out.push_str(&format!("Compact file: {}\n", file_path.display()));
                self.emit(out.as_bytes());
                return Ok(());
            }
            Action::Draft | Action::Show => {}
        }
        let mut left = Vec::new();
        let mut new_draft = None;
        if action == Action::Draft {
            let mut input = Vec::new();
            if let Err(error) = io::stdin().read_to_end(&mut input) {
                print_warnings(&warnings);
                return Err(deny(
                    &[format!("cannot read the draft: {error}").as_bytes()],
                ));
            }
            let text = String::from_utf8_lossy(&input).into_owned();
            if let Err(problems) = check_draft(&view, &parse_draft(&text)) {
                print_warnings(&warnings);
                return Err(refused(&problems, &again));
            }
            new_draft = Some(text);
        } else if !draft_path.exists() && file_path.exists() {
            let made = fs::read(&file_path)
                .map_err(|error| error.to_string())
                .and_then(|raw| compact_of_day(raw, &day));
            match made {
                Ok(file) => {
                    let (text, lines) = draft_from(&view, &file);
                    left = lines;
                    new_draft = text;
                }
                Err(reason) => warnings.push(format!(
                    "No draft made from the compact file: cannot read {}: {reason}",
                    file_path.display()
                )),
            }
        }
        let next = match action {
            Action::Draft => format!(
                "Next: fix the problem, then give the draft again with {loop_name} navigate compact {day} --draft"
            ),
            _ => {
                format!("Next: fix the problem, then run {loop_name} navigate compact {day} again")
            }
        };
        let draft = match &new_draft {
            Some(text) => Some(parse_draft(text)),
            None => match fs::read(&draft_path) {
                Ok(raw) => Some(parse_draft(&String::from_utf8_lossy(&raw))),
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => {
                    print_warnings(&warnings);
                    return Err(unreadable("the draft", &draft_path, &error, &next));
                }
            },
        };
        let checked = draft.as_ref().map(|draft| check_draft(&view, draft));
        let pairs: Vec<(&Section, &Checked)> = match (&draft, &checked) {
            (Some(draft), Some(Ok(checked))) => draft.sections.iter().zip(checked.iter()).collect(),
            _ => Vec::new(),
        };
        let view_bytes = view_text(&view, &pairs);
        let index_bytes = index_text(&view);
        let mut files: Vec<(&Path, &[u8])> = vec![
            (&view_path, view_bytes.as_bytes()),
            (&index_path, index_bytes.as_bytes()),
        ];
        if let Some(text) = &new_draft {
            files.push((&draft_path, text.as_bytes()));
        }
        let written = talk::private_dir(&work)
            .map_err(|error| vec![format!("cannot write {}: {error}", work.display())])
            .and_then(|()| write_in_step(&files));
        if let Err(mut lines) = written {
            print_warnings(&warnings);
            lines.push(next);
            let lines: Vec<&[u8]> = lines.iter().map(|line| line.as_bytes()).collect();
            return Err(deny(&lines));
        }
        let shown = |path: &Path, there: bool| {
            if there {
                path.display().to_string()
            } else {
                "none".to_string()
            }
        };
        let mut out = format!(
            "Role:  compact\nRoot:  {}\nDay:   {day}\nDraft: {}\nCompact file: {}\n",
            String::from_utf8_lossy(&self.root),
            shown(&draft_path, draft.is_some()),
            shown(&file_path, file_path.exists())
        );
        for line in warnings.iter().chain(&left) {
            out.push_str(line);
            out.push('\n');
        }
        let read = read_lines(&index_path, &view_path);
        let table_text = match &checked {
            None => None,
            Some(Ok(_)) => Some(table(&view, &pairs)),
            Some(Err(problems)) => {
                let mut text = String::from("The draft does not pass the checks now:\n");
                for problem in problems {
                    text.push_str(problem);
                    text.push('\n');
                }
                Some(text)
            }
        };
        if action == Action::Draft {
            if let Some(table_text) = table_text {
                out.push_str("\n--- table ---\n\n");
                out.push_str(&table_text);
            }
            self.emit(out.as_bytes());
            return Ok(());
        }
        out.push_str(&read);
        out.push_str("\n--- instructions ---\n\n");
        let mut bytes = out.into_bytes();
        bytes.extend_from_slice(&self.render(ROLE.as_bytes()));
        if let Some(table_text) = table_text {
            bytes.extend_from_slice(b"\n--- table ---\n\n");
            bytes.extend_from_slice(table_text.as_bytes());
        }
        bytes.extend_from_slice(b"\n");
        bytes.extend_from_slice(read.as_bytes());
        self.emit(&bytes);
        Ok(())
    }
}

fn write_in_step(files: &[(&Path, &[u8])]) -> Result<(), Vec<String>> {
    let (before, _) = files.split_at(files.len().saturating_sub(1));
    let mut old = Vec::new();
    for (path, _) in before {
        match fs::read(path) {
            Ok(bytes) => old.push(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => old.push(None),
            Err(error) => return Err(vec![format!("cannot write {}: {error}", path.display())]),
        }
    }
    for (done, (path, bytes)) in files.iter().enumerate() {
        let Err(error) = talk::write_private(path, bytes) else {
            continue;
        };
        let mut lines = vec![format!("cannot write {}: {error}", path.display())];
        for ((path, _), old) in files[..done].iter().zip(&old) {
            let back = match old {
                Some(bytes) => talk::write_private(path, bytes),
                None => fs::remove_file(path),
            };
            if let Err(error) = back {
                lines.push(format!("cannot put back {}: {error}", path.display()));
            }
        }
        return Err(lines);
    }
    Ok(())
}

fn print_warnings(warnings: &[String]) {
    let mut err = Vec::new();
    for line in warnings {
        err.extend_from_slice(line.as_bytes());
        err.push(b'\n');
    }
    let _ = io::stderr().write_all(&err);
}

fn refused(problems: &[String], next: &str) -> u8 {
    let mut lines: Vec<Vec<u8>> = vec![b"draft refused".to_vec()];
    lines.extend(problems.iter().map(|line| line.as_bytes().to_vec()));
    lines.push(next.as_bytes().to_vec());
    deny(&lines.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-15";

    fn day_text(sid: &str, parts: &[(&str, Kind, &str)]) -> String {
        let mut text =
            format!("# {DAY}\nAgent: claude\nSession: {sid}\nTranscript: /home/a/{sid}.jsonl\n");
        for (time, kind, words) in parts {
            text.push('\n');
            if *kind == Kind::Work {
                text.push_str(&format!("## {time} work: {words}\n"));
            } else {
                text.push_str(&talk::part_text(time, *kind, words));
            }
        }
        text
    }

    fn first_file() -> String {
        day_text(
            "s1",
            &[
                ("10:00", Kind::Person, "alpha beta gamma"),
                ("10:01", Kind::Navigator(None), "beta again beta"),
                ("10:02", Kind::Work, "Bash: ls"),
                ("10:03", Kind::Person, "zażółć gęślą jaźń"),
                ("10:04", Kind::Navigator(None), "  lead and trail  "),
                (
                    "10:05",
                    Kind::Person,
                    "line one\n## 10:00 person\nline three",
                ),
            ],
        )
    }

    fn second_file() -> String {
        day_text("s2", &[("10:30", Kind::Person, "other file")])
    }

    fn view_of(texts: &[(&str, String)]) -> DayView {
        let files: Vec<DayFile> = texts
            .iter()
            .map(|(sid, text)| talk::test_day_file(DAY, sid, text))
            .collect();
        let refs: Vec<&DayFile> = files.iter().collect();
        DayView::new(DAY, &refs)
    }

    fn view() -> DayView {
        view_of(&[("s1", first_file()), ("s2", second_file())])
    }

    fn ids(view: &DayView) -> Vec<String> {
        view.files
            .iter()
            .flat_map(|file| file.ids.iter().flatten().cloned())
            .collect()
    }

    fn problems(view: &DayView, draft: &str) -> Vec<String> {
        match check_draft(view, &parse_draft(draft)) {
            Ok(_) => Vec::new(),
            Err(problems) => problems,
        }
    }

    #[test]
    fn part_ids_are_fixed_change_with_one_byte_and_number_equal_parts() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        let name = "2026-12-15-claude-s1.md";
        let id = part_id(name, Kind::Person, "## 10:00 person\nhello\n");
        assert_eq!(
            id,
            format!("{:08x}", {
                let hash = fnv1a(b"2026-12-15-claude-s1.md\nperson\nhello");
                (hash >> 32) ^ (hash & 0xffff_ffff)
            })
        );
        assert_eq!(part_id(name, Kind::Person, "## 10:00 person\nhello\n"), id);
        assert_eq!(part_id(name, Kind::Person, "## 11:00 person\nhello\n"), id);
        assert_eq!(
            part_id(name, Kind::Person, "## 09:00 person, lines: 1\nhello"),
            id
        );
        assert_ne!(part_id(name, Kind::Person, "## 10:00 person\nhellp\n"), id);
        assert_ne!(
            part_id(name, Kind::Navigator(None), "## 10:00 navigator\nhello\n"),
            id
        );
        assert_eq!(
            part_id(
                name,
                Kind::Navigator(Some("task")),
                "## 10:00 navigator, turn: task\nhello\n"
            ),
            part_id(
                name,
                Kind::Navigator(Some("channel")),
                "## 10:00 navigator, turn: channel\nhello\n"
            )
        );
        assert_ne!(
            part_id(
                name,
                Kind::Navigator(Some("task")),
                "## 10:00 navigator, turn: task\nhello\n"
            ),
            id
        );
        assert_ne!(
            part_id(
                "2026-12-15-claude-s2.md",
                Kind::Person,
                "## 10:00 person\nhello\n"
            ),
            id
        );
        let same = day_text(
            "s1",
            &[
                ("10:00", Kind::Person, "same"),
                ("10:00", Kind::Person, "same"),
                ("10:01", Kind::Person, "other"),
                ("10:00", Kind::Person, "same"),
            ],
        );
        let view = view_of(&[("s1", same)]);
        let first = part_id(name, Kind::Person, "## 10:00 person\nsame\n");
        assert_eq!(
            ids(&view),
            vec![
                first.clone(),
                format!("{first}-2"),
                part_id(name, Kind::Person, "## 10:01 person\nother\n"),
                format!("{first}-3"),
            ]
        );
        assert!(
            ids(&view)[2].len() == 8
                && ids(&view)[2]
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
    }

    #[test]
    fn words_of_a_part_leave_out_the_heading_and_one_final_newline() {
        assert_eq!(words("## 10:00 person\nab\n"), "ab");
        assert_eq!(words("## 10:00 person\nab\n\n"), "ab\n");
        assert_eq!(words("## 10:00 person\na\nb"), "a\nb");
        assert_eq!(words("## 10:00 person"), "");
        assert_eq!(
            words("## 10:05 person, lines: 3\nline one\n## 10:00 person\nline three\n"),
            "line one\n## 10:00 person\nline three"
        );
    }

    #[test]
    fn each_draft_problem_has_its_line() {
        let view = view();
        let id = ids(&view);
        let (p1, p2, p3, p4, p5, q1) = (&id[0], &id[1], &id[2], &id[3], &id[4], &id[5]);
        let cases: Vec<(String, Vec<String>)> = vec![
            (
                format!("intro\n# T\nRange: {p1} {p1}\nProposal: whole\n"),
                vec!["line 1: text before the first section".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: whole\nWhat\nText\n"),
                vec!["line 4: unknown line".into(), "line 5: unknown line".into()],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p1}\nRange: {p1} {p1}\nProposal: whole\nProposal: whole\nChoice: whole\nChoice: short\n"
                ),
                vec![
                    "line 3: given twice".into(),
                    "line 5: given twice".into(),
                    "line 7: given twice".into(),
                ],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p1}\nProposal: short\nText:\nfirst text\nText:\nsecond text\nText:  \n"
                ),
                vec!["line 6: given twice".into(), "line 8: given twice".into()],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p1}\nProposal: mixed\nText:\nFrom: x\nQuote: {p1}\nTo: gamma\nTo: gamma\nQuote: {p1}\nFrom: alpha\nFrom: beta\nplain\nTo: x\nQuote: {p1}\nTo: beta\nFrom: alpha\n"
                ),
                vec![
                    "line 5: From or To not under a Quote".into(),
                    "line 8: From or To given twice".into(),
                    "line 11: From or To given twice".into(),
                    "line 13: From or To not under a Quote".into(),
                    "line 16: From or To not under a Quote".into(),
                ],
            ),
            (String::new(), vec!["no section".into()]),
            ("\n\n".into(), vec!["no section".into()]),
            (
                "# \nProposal: whole\n".into(),
                vec![
                    "section 1 \"\": no topic".into(),
                    "section 1 \"\": no Range".into(),
                ],
            ),
            (
                format!("# T\nRange: {p1}\n"),
                vec![
                    "section 1 \"T\": bad Range".into(),
                    "section 1 \"T\": no Proposal".into(),
                ],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: big\nChoice: tiny\n"),
                vec![
                    "section 1 \"T\": bad Proposal".into(),
                    "section 1 \"T\": bad Choice".into(),
                ],
            ),
            (
                format!("# T\nRange: zzzzzzzz {p1}\nProposal: whole\n"),
                vec!["section 1 \"T\": unknown ID zzzzzzzz".into()],
            ),
            (
                format!("# T\nRange: {p1} {q1}\nProposal: whole\n"),
                vec![format!(
                    "section 1 \"T\": {p1} and {q1} in different day files"
                )],
            ),
            (
                format!("# T\nRange: {p2} {p1}\nProposal: whole\n"),
                vec![format!("section 1 \"T\": {p2} after {p1}")],
            ),
            (
                format!(
                    "# A\nRange: {p1} {p3}\nProposal: whole\n# B\nRange: {p3} {p4}\nProposal: whole\n"
                ),
                vec!["section 2 \"B\": overlaps section 1".into()],
            ),
            (
                format!(
                    "# A\nRange: {p3} {p3}\nProposal: whole\n# B\nRange: {p1} {p1}\nProposal: whole\n"
                ),
                vec!["section 2 \"B\": before section 1 in time".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: short\n"),
                vec!["section 1 \"T\": no Text".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: whole\nChoice: short\nText:\n\n\n"),
                vec!["section 1 \"T\": empty Text".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: pointer\nText:\none\ntwo\n"),
                vec!["section 1 \"T\": pointer text not one line".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: short\nText:\nQuote: {p1}\n"),
                vec!["section 1 \"T\": quote in a short text".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: pointer\nText:\nQuote: {p1}\n"),
                vec!["section 1 \"T\": quote in a pointer text".into()],
            ),
            (
                format!("# T\nRange: {p1} {p1}\nProposal: mixed\nText:\nno quote\n"),
                vec!["section 1 \"T\": mixed text with no quote".into()],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p2}\nProposal: mixed\nText:\nQuote: zzzzzzzz\nQuote: {p3}\nQuote: {p1}\nFrom: delta\nQuote: {p2}\nFrom: beta\nQuote: {p1}\nTo: omega\n"
                ),
                vec![
                    "section 1 \"T\": quote of unknown ID zzzzzzzz".into(),
                    format!("section 1 \"T\": quote of {p3} not in this section"),
                    format!("section 1 \"T\": From not found in {p1}"),
                    format!("section 1 \"T\": From found 2 times in {p2}"),
                    format!("section 1 \"T\": To not found in {p1}"),
                ],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p1}\nProposal: mixed\nText:\nQuote: {p1}\nFrom: alphb\nQuote: {p1}\nTo: gammb\n"
                ),
                vec![
                    format!("section 1 \"T\": From not found in {p1}"),
                    format!("section 1 \"T\": To not found in {p1}"),
                ],
            ),
            (
                format!(
                    "# T\nRange: {p1} {p5}\nProposal: mixed\nText:\nQuote: {p3}\nFrom: gęś\nTo: jaź\nQuote: {p4}\nQuote: {p5}\n"
                ),
                Vec::new(),
            ),
        ];
        for (draft, expected) in cases {
            assert_eq!(problems(&view, &draft), expected, "{draft}");
        }
    }

    fn quote(id: &str, from: Option<&str>, to: Option<&str>) -> Quote {
        Quote {
            id: id.to_string(),
            from: from.map(str::to_string),
            to: to.map(str::to_string),
        }
    }

    #[test]
    fn quotes_take_bytes_from_the_words() {
        let q = |from, to| quote("x", from, to);
        assert_eq!(
            take("zażółć gęślą jaźń", &q(Some("gęś"), Some("jaź"))),
            Ok("gęślą jaź")
        );
        assert_eq!(
            take("zażółć gęślą jaźń", &q(Some("ół"), None)),
            Ok("ółć gęślą jaźń")
        );
        assert_eq!(
            take("  lead and trail  ", &q(None, None)),
            Ok("  lead and trail  ")
        );
        assert_eq!(
            take("  lead and trail  ", &q(Some("  lead"), Some("trail  "))),
            Ok("  lead and trail  ")
        );
        assert_eq!(
            take("  lead and trail  ", &q(Some(" and"), None)),
            Ok(" and trail  ")
        );
        assert_eq!(take("a b a b", &q(Some("b a"), Some("a"))), Ok("b a"));
        assert_eq!(take("a b a b", &q(Some("b a"), Some("b"))), Ok("b a b"));
        assert_eq!(take("a b a b", &q(None, Some("b"))), Ok("a b"));
        assert_eq!(
            take("aaa", &q(Some("aa"), None)),
            Err("From found 2 times in x".to_string())
        );
        assert_eq!(
            take("abc", &q(Some(""), None)),
            Err("From not found in x".to_string())
        );
        assert_eq!(
            take("abc", &q(None, Some(""))),
            Err("To not found in x".to_string())
        );
        assert_eq!(
            take(
                "line one\n## 10:00 person\nline three",
                &q(Some("## 10"), None)
            ),
            Ok("## 10:00 person\nline three")
        );
    }

    #[test]
    fn escaped_text_lines_stay_text() {
        let view = view();
        let p1 = &ids(&view)[0];
        let draft = parse_draft(&format!(
            "# T\nRange: {p1} {p1}\nProposal: short\nText:\n\\Quote: x\n\\From: y\n\\To: z\n\\# h\n\\\\w\n\\Text:\nplain\n# U\n"
        ));
        assert!(draft.problems.is_empty(), "{:?}", draft.problems);
        assert_eq!(
            draft.sections[0].lines,
            vec![
                TextLine::Plain("Quote: x".into()),
                TextLine::Plain("From: y".into()),
                TextLine::Plain("To: z".into()),
                TextLine::Plain("# h".into()),
                TextLine::Plain("\\w".into()),
                TextLine::Plain("Text:".into()),
                TextLine::Plain("plain".into()),
            ]
        );
        assert_eq!(
            draft.sections[0].text.as_deref().unwrap(),
            [
                "\\Quote: x",
                "\\From: y",
                "\\To: z",
                "\\# h",
                "\\\\w",
                "\\Text:",
                "plain"
            ]
        );
        assert_eq!(draft.sections.len(), 2);
        let section = &draft.sections[0];
        let outcome = check(&view, section, &[], 1);
        let rendered = render(&view, section, outcome.checked.as_ref().unwrap());
        assert!(
            rendered.ends_with("\nQuote: x\nFrom: y\nTo: z\n# h\n\\w\nText:\nplain\n"),
            "{rendered}"
        );
    }

    fn mixed_draft(view: &DayView) -> String {
        let id = ids(view);
        let (p1, p2, p3, p4, p5, q1) = (&id[0], &id[1], &id[2], &id[3], &id[4], &id[5]);
        format!(
            "# Private\nRange: {p1} {p1}\nProposal: whole\n\n# Code\nRange: {p2} {p2}\nProposal: pointer\nChoice: pointer\nText:\nWe read the code.\n\n# Words\nRange: {p3} {p5}\nProposal: mixed\nChoice: mixed\nText:\nThe person said:\nQuote: {p3}\nFrom: gęś\nTo: jaź\n\\Quote: text\nQuote: {p4}\nQuote: {p5}\n\n# Other\nRange: {q1} {q1}\nProposal: short\nText:\nAn other session.\n"
        )
    }

    fn written(view: &DayView, draft: &str) -> String {
        let mut draft = parse_draft(draft);
        for section in &mut draft.sections {
            if section.choice.is_none() {
                section.choice = Some("whole".into());
            }
        }
        let checked = check_draft(view, &draft).unwrap();
        let pairs: Vec<(&Section, &Checked)> = draft.sections.iter().zip(checked.iter()).collect();
        compact_text(view, &pairs)
    }

    #[test]
    fn the_compact_file_is_read_back_exactly_and_gives_the_same_draft() {
        let view = view();
        let text = written(&view, &mixed_draft(&view));
        for machine in ["/state/", "/home/", "Transcript"] {
            assert!(!text.contains(machine), "{text}");
        }
        assert!(text.contains("## Day file 2026-12-15-claude-s1.md\nAgent: claude\nSession: s1\nTime: 10:00-10:05\n"), "{text}");
        assert!(text.contains("## Day file 2026-12-15-claude-s2.md\nAgent: claude\nSession: s2\nTime: 10:30-10:30\n"), "{text}");
        let id = ids(&view);
        for (number, head, piece) in [
            (1, format!("10:03 person {}", id[2]), "gęślą jaź"),
            (
                2,
                format!("10:04 navigator {}", id[3]),
                "  lead and trail  ",
            ),
            (
                3,
                format!("10:05 person {}", id[4]),
                "line one\n## 10:00 person\nline three",
            ),
        ] {
            let block = format!(
                "\nQuote {number}: {head}, bytes: {}\n{piece}\n",
                piece.len()
            );
            assert!(text.contains(&block), "{block}\n{text}");
        }
        let file = read_compact(&text).unwrap();
        assert_eq!(file.day, DAY);
        assert_eq!(file.sections.len(), 4);
        let words_section = &file.sections[2];
        assert_eq!(
            words_section.copies,
            vec![
                "gęślą jaź".to_string(),
                "  lead and trail  ".to_string(),
                "line one\n## 10:00 person\nline three".to_string()
            ]
        );
        assert_eq!(file.sections[0].choice, Form::Whole);
        let (draft, left) = draft_from(&view, &file);
        assert!(left.is_empty(), "{left:?}");
        let draft = draft.unwrap();
        let again = written(&view, &draft);
        assert_eq!(
            again,
            text.replace(
                "Proposal: short\nChoice: whole",
                "Proposal: whole\nChoice: whole"
            )
        );
        let parsed = parse_draft(&draft);
        let first = parse_draft(&mixed_draft(&view));
        for (new, old) in parsed.sections.iter().zip(&first.sections) {
            assert_eq!(new.topic, old.topic);
            assert_eq!(new.range, old.range);
            let choice = old.choice.clone().unwrap_or_else(|| "whole".into());
            assert_eq!(new.choice.as_deref(), Some(choice.as_str()));
            assert_eq!(new.proposal.as_deref(), Some(choice.as_str()));
            if choice != "whole" {
                assert_eq!(new.text, old.text);
            }
        }
        let compact = compact_text_for(&view, &text);
        assert!(
            compact.contains("\n(Short form of the talk \"Code\", 10:01-10:01, original in 2026-12-15-claude-s1.md) We read the code.\n"),
            "{compact}"
        );
        assert!(
            compact.contains("The person said:\n## 10:03 person, quote, lines: 1\ngęślą jaź\nQuote: text\n## 10:04 navigator, quote, lines: 1\n  lead and trail  \n## 10:05 person, quote, lines: 3\nline one\n## 10:00 person\nline three\n"),
            "{compact}"
        );
    }

    fn compact_text_for(view: &DayView, text: &str) -> String {
        let file = read_compact(text).unwrap();
        let mut earlier = Vec::new();
        let mut used = Vec::new();
        for (index, stored) in file.sections.iter().enumerate() {
            let (section, outcome) = check_stored(view, stored, &earlier, index + 1);
            earlier.extend(outcome.place.clone());
            used.push((section, outcome.checked.unwrap()));
        }
        let pairs: Vec<(&Section, &Checked)> = used.iter().map(|(s, c)| (s, c)).collect();
        view.text_with(&placed(view, &pairs))
    }

    #[test]
    fn a_changed_section_is_left_out_of_a_new_draft() {
        let view = view();
        let text = written(&view, &mixed_draft(&view));
        let changed = text.replacen("gęślą jaź", "gęślą jaż", 1);
        let file = read_compact(&changed).unwrap();
        let p3 = &ids(&view)[2];
        let (draft, left) = draft_from(&view, &file);
        assert_eq!(
            left,
            vec![format!(
                "Left out: section 3 \"Words\": quote of {p3} changed"
            )]
        );
        let draft = parse_draft(&draft.unwrap());
        assert_eq!(
            draft
                .sections
                .iter()
                .map(|s| s.topic.as_str())
                .collect::<Vec<_>>(),
            ["Private", "Code", "Other"]
        );
        let new_first = first_file().replace("line three", "line 3");
        let newer = view_of(&[("s1", new_first), ("s2", second_file())]);
        let (_, left) = draft_from(&newer, &read_compact(&text).unwrap());
        assert_eq!(left.len(), 1, "{left:?}");
        assert!(
            left[0].starts_with("Left out: section 3 \"Words\": unknown ID "),
            "{left:?}"
        );
        let checked = check_draft(&newer, &draft).unwrap();
        let pairs: Vec<(&Section, &Checked)> = draft.sections.iter().zip(checked.iter()).collect();
        let table = table(&newer, &pairs);
        assert!(
            table.contains("\n10:02-10:05 in no section: loaded in the normal way\n"),
            "{table}"
        );
    }

    #[test]
    fn a_compact_file_that_is_cut_or_changed_is_not_read() {
        let view = view();
        let text = written(&view, &mixed_draft(&view));
        assert!(read_compact(&text[..text.len() - 3]).is_err());
        assert!(read_compact(&text.replacen(", bytes: 18\n", ", bytes: 99\n", 1)).is_err());
        assert!(read_compact(&text.replacen("## Section 2", "## Section 5", 1)).is_err());
        assert!(read_compact(&text.replacen("Choice: mixed", "Choice: big", 1)).is_err());
        assert!(
            read_compact(&text.replacen(
                "## Day file 2026-12-15-claude-s2.md",
                "## Day file other.md",
                1
            ))
            .is_err()
        );
    }
}

use super::batch::Batch;
use super::model;
use super::{
    Nav, R, cat, deny, deny_lines, exists, fsp, has_cntrl, has_unicode_line_break, join, name_ok,
    plain_dir, plain_file, read, records, split_dot, today,
};
use std::fs;
use std::io::Read;

pub(super) const ROLE: &str = include_str!("../../../loop/roles/brainstorm.md");

const HEADINGS: [&[u8]; 5] = [
    b"## Question",
    b"## Options",
    b"## Choice",
    b"## Open points",
    b"## Next",
];

#[derive(Clone)]
pub(super) struct Closed {
    pub(super) date: Vec<u8>,
    pub(super) summary: Vec<u8>,
}

#[derive(Clone)]
pub(super) struct Brainstorm {
    pub(super) file: Vec<u8>,
    pub(super) label: Vec<u8>,
    pub(super) chapter: Vec<u8>,
    pub(super) topic: Vec<u8>,
    pub(super) date: Vec<u8>,
    pub(super) number: Option<u64>,
    pub(super) id: Vec<u8>,
    pub(super) closed: Option<Closed>,
    pub(super) body: Vec<u8>,
    pub(super) raw: Vec<u8>,
    prefix: Vec<u8>,
    suffix: Vec<u8>,
}

fn date_ok(bytes: &[u8]) -> bool {
    bytes.len() == 10
        && std::str::from_utf8(bytes)
            .ok()
            .is_some_and(billet::clock::valid_date)
}

fn parse_state(line: &[u8]) -> Option<Option<Closed>> {
    if line == b"State: open" {
        return Some(None);
    }
    let rest = line.strip_prefix(b"State: closed ")?;
    if rest.len() < 12 || !date_ok(&rest[..10]) || &rest[10..12] != b": " {
        return None;
    }
    let summary = &rest[12..];
    if summary.is_empty()
        || has_cntrl(summary)
        || has_unicode_line_break(summary)
        || String::from_utf8_lossy(summary).chars().count() > 150
    {
        return None;
    }
    Some(Some(Closed {
        date: rest[..10].to_vec(),
        summary: summary.to_vec(),
    }))
}

fn state_line(closed: Option<&Closed>) -> Vec<u8> {
    match closed {
        Some(c) => cat(&[b"State: closed ", &c.date, b": ", &c.summary]),
        None => b"State: open".to_vec(),
    }
}

pub(super) fn parse(name: &[u8], raw: &[u8]) -> Option<Brainstorm> {
    let stem = name.strip_suffix(b".md")?;
    if stem.len() < 12 || !date_ok(&stem[..10]) || stem[10] != b'-' {
        return None;
    }
    let file_date = &stem[..10];
    let rest = &stem[11..];
    let (file_chapter, file_topic_part) = split_dot(rest)?;
    if !name_ok(file_chapter) || file_topic_part.is_empty() {
        return None;
    }
    let lines = records(raw);
    if lines.len() < 7 || lines[0] != model::MARK2 || !lines[2].is_empty() || !lines[6].is_empty() {
        return None;
    }
    let topic = lines[1].strip_prefix(b"# Brainstorm ")?;
    if !name_ok(topic) {
        return None;
    }
    let chapter = lines[3].strip_prefix(b"Chapter: ")?;
    if !name_ok(chapter) || chapter != file_chapter {
        return None;
    }
    let date = lines[4].strip_prefix(b"Date: ")?;
    if !date_ok(date) || date != file_date {
        return None;
    }
    let closed = parse_state(lines[5])?;
    let number = if file_topic_part == topic {
        None
    } else {
        let digits = file_topic_part.strip_prefix(topic)?.strip_prefix(b"-")?;
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let n: u64 = std::str::from_utf8(digits).ok()?.parse().ok()?;
        if n < 2 || n.to_string().as_bytes() != digits {
            return None;
        }
        Some(n)
    };
    let date = date.to_vec();
    let id = match number {
        Some(n) => cat(&[&date, b"-", n.to_string().as_bytes()]),
        None => date.clone(),
    };
    let mut body = Vec::new();
    for (i, line) in lines[7..].iter().enumerate() {
        if i > 0 {
            body.push(b'\n');
        }
        body.extend_from_slice(line);
    }
    let mut ends = [0usize; 6];
    let mut scan = 0usize;
    for slot in &mut ends {
        let nl = raw[scan..].iter().position(|b| *b == b'\n')?;
        *slot = scan + nl;
        scan = *slot + 1;
    }
    let prefix = raw[..=ends[4]].to_vec();
    let suffix = raw[ends[5] + 1..].to_vec();
    if !suffix.starts_with(b"\n") {
        return None;
    }
    Some(Brainstorm {
        file: name.to_vec(),
        label: cat(&[chapter, b".", topic]),
        chapter: chapter.to_vec(),
        topic: topic.to_vec(),
        date,
        number,
        id,
        closed,
        body,
        raw: raw.to_vec(),
        prefix,
        suffix,
    })
}

impl Brainstorm {
    fn number_value(&self) -> u64 {
        self.number.unwrap_or(1)
    }

    pub(super) fn bytes_with_chapter(&self, new_chapter: &[u8]) -> Vec<u8> {
        let mut lines = records(&self.raw)
            .into_iter()
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();
        if lines.len() > 3 && lines[3].starts_with(b"Chapter: ") {
            lines[3] = cat(&[b"Chapter: ", new_chapter]);
        }
        let mut out = lines.join(&b"\n"[..]);
        if self.raw.ends_with(b"\n") {
            out.push(b'\n');
        }
        out
    }

    pub(super) fn renamed_file(&self, new_chapter: &[u8]) -> Vec<u8> {
        let suffix = match self.number {
            Some(n) => cat(&[b"-", n.to_string().as_bytes(), b".md"]),
            None => b".md".to_vec(),
        };
        cat(&[&self.date, b"-", new_chapter, b".", &self.topic, &suffix])
    }

    fn bytes_with_state(&self, closed: Option<&Closed>) -> Vec<u8> {
        cat(&[&self.prefix, &state_line(closed), b"\n", &self.suffix])
    }

    pub(super) fn matches(&self, text: &[u8]) -> bool {
        let hit = |bytes: &[u8]| {
            !text.is_empty() && bytes.windows(text.len()).any(|window| window == text)
        };
        hit(&self.label)
            || self
                .closed
                .as_ref()
                .is_some_and(|closed| hit(&closed.summary))
            || hit(&self.body)
    }
}

pub(super) fn path_rel(entry: &Brainstorm) -> Vec<u8> {
    cat(&[b"brainstorm/", &entry.file])
}

pub(super) fn row_line(entry: &Brainstorm, with_summary: bool, shared: bool) -> Vec<u8> {
    let label = if shared {
        super::shared_address(&entry.label)
    } else {
        entry.label.clone()
    };
    let mut out = cat(&[b"- brainstorm ", &label, b" (", &entry.id, b"; "]);
    match &entry.closed {
        Some(closed) => {
            out.extend_from_slice(&cat(&[b"closed ", &closed.date, b"): ", &path_rel(entry)]));
            if with_summary {
                out.extend_from_slice(&cat(&[b": ", &closed.summary]));
            }
        }
        None => out.extend_from_slice(&cat(&[b"open): ", &path_rel(entry)])),
    }
    out
}

pub(super) fn sort_entries(entries: &mut [Brainstorm]) {
    entries.sort_by(|a, b| {
        b.date
            .cmp(&a.date)
            .then_with(|| b.number_value().cmp(&a.number_value()))
            .then_with(|| a.label.cmp(&b.label))
    });
}

fn parse_date_id(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() < 10 {
        return None;
    }
    let day = std::str::from_utf8(&raw[..10]).ok()?;
    if !billet::clock::valid_date(day) {
        return None;
    }
    if raw.len() == 10 {
        return Some(raw.to_vec());
    }
    if raw[10] != b'-' {
        return None;
    }
    let digits = &raw[11..];
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let text = std::str::from_utf8(digits).ok()?;
    let n: u64 = text.parse().ok()?;
    if n < 2 || n.to_string() != text {
        return None;
    }
    Some(raw.to_vec())
}

fn build_file(
    chapter: &[u8],
    topic: &[u8],
    date: &[u8],
    closed: Option<&Closed>,
    text: &[u8],
) -> Vec<u8> {
    cat(&[
        model::MARK2,
        b"\n# Brainstorm ",
        topic,
        b"\n\nChapter: ",
        chapter,
        b"\nDate: ",
        date,
        b"\n",
        &state_line(closed),
        b"\n\n",
        text,
    ])
}

fn text_refusal(first: &[u8], label: &[u8], loop_name: &[u8]) -> u8 {
    let line2 =
        b"It needs these headings in this order: ## Question, ## Options, ## Choice, ## Open points, ## Next.";
    let line3 = cat(&[
        b"Next: correct the text, then run ",
        loop_name,
        b" navigate brainstorm ",
        label,
        b" --save again",
    ]);
    deny(&[first, line2, &line3])
}

fn save_text(input: &[u8], label: &[u8], loop_name: &[u8]) -> Result<Vec<u8>, u8> {
    if std::str::from_utf8(input).is_err() {
        return Err(text_refusal(
            b"the text on standard input is not UTF-8.",
            label,
            loop_name,
        ));
    }
    if input.iter().all(u8::is_ascii_whitespace) {
        return Err(text_refusal(
            b"the text on standard input is empty.",
            label,
            loop_name,
        ));
    }
    let mut lines: Vec<&[u8]> = input.split(|b| *b == b'\n').collect();
    let start = lines.iter().position(|line| !line.is_empty());
    let end = lines.iter().rposition(|line| !line.is_empty());
    lines = match (start, end) {
        (Some(start), Some(end)) => lines[start..=end].to_vec(),
        _ => {
            return Err(text_refusal(
                b"the text on standard input is empty.",
                label,
                loop_name,
            ));
        }
    };
    let mut at = 0usize;
    for (i, heading) in HEADINGS.iter().enumerate() {
        let Some(offset) = lines[at..]
            .iter()
            .position(|line| line.strip_suffix(b"\r").unwrap_or(line) == *heading)
        else {
            let first = if i == 0 {
                cat(&[b"the text has no line \"", *heading, b"\"."])
            } else {
                cat(&[
                    b"the text has no line \"",
                    *heading,
                    b"\" after \"",
                    HEADINGS[i - 1],
                    b"\".",
                ])
            };
            return Err(text_refusal(&first, label, loop_name));
        };
        at += offset + 1;
    }
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(line);
    }
    out.push(b'\n');
    Ok(out)
}

impl Nav {
    fn brainstorm_dir(&self) -> Vec<u8> {
        join(&self.dir, b"brainstorm")
    }

    fn bad_brainstorm(&self, path: &[u8]) -> u8 {
        deny(&[
            &cat(&[
                b"the file ",
                &self.show(path),
                b" was not made by blt-loop.",
            ]),
            b"Next: correct its head or move it out of brainstorm/, then run the command again",
        ])
    }

    pub(super) fn brainstorm_files_at(&self, notes_dir: &[u8]) -> R<Vec<Brainstorm>> {
        let dir = join(notes_dir, b"brainstorm");
        let mut out = Vec::new();
        match fs::symlink_metadata(fsp(&dir)) {
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(_) => return Err(self.bad_brainstorm(&dir)),
            Ok(meta) => {
                if !meta.file_type().is_dir() || meta.file_type().is_symlink() {
                    return Err(self.bad_brainstorm(&dir));
                }
                let list = fs::read_dir(fsp(&dir)).map_err(|_| self.notes_read_failed(&dir))?;
                let mut names = Vec::new();
                for item in list {
                    let item = item.map_err(|_| self.notes_read_failed(&dir))?;
                    let name = item.file_name().as_encoded_bytes().to_vec();
                    if !name.starts_with(b".") && name.ends_with(b".md") {
                        names.push(name);
                    }
                }
                names.sort();
                for name in names {
                    let path = join(&dir, &name);
                    if !plain_file(&path) {
                        return Err(self.bad_brainstorm(&path));
                    }
                    let Some(raw) = read(&path) else {
                        return Err(self.bad_brainstorm(&path));
                    };
                    let Some(entry) = parse(&name, &raw) else {
                        return Err(self.bad_brainstorm(&path));
                    };
                    out.push(entry);
                }
            }
        }
        sort_entries(&mut out);
        Ok(out)
    }

    pub(super) fn brainstorm_files(&self) -> R<Vec<Brainstorm>> {
        self.brainstorm_files_at(&self.dir)
    }

    pub(super) fn brainstorm_open_count(&self) -> usize {
        let dir = self.brainstorm_dir();
        if !plain_dir(&dir) {
            return 0;
        }
        let Ok(list) = fs::read_dir(fsp(&dir)) else {
            return 0;
        };
        let mut names = Vec::new();
        for item in list.flatten() {
            let name = item.file_name().as_encoded_bytes().to_vec();
            if !name.starts_with(b".") && name.ends_with(b".md") {
                names.push(name);
            }
        }
        names.sort();
        let mut count = 0usize;
        for name in names {
            let path = join(&dir, &name);
            if !plain_file(&path) {
                continue;
            }
            let Some(raw) = read(&path) else {
                continue;
            };
            if let Some(entry) = parse(&name, &raw)
                && entry.closed.is_none()
            {
                count += 1;
            }
        }
        count
    }

    fn brainstorm_display(&self, label: &[u8]) -> Vec<u8> {
        if self.shared {
            super::shared_address(label)
        } else {
            label.to_vec()
        }
    }

    fn brainstorm_label(&self, raw: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
        self.text(raw, b"NAME")?;
        if let Some((chapter, topic)) = split_dot(raw) {
            if !name_ok(chapter) {
                return Err(self.bad_name(b"chapter", chapter));
            }
            if !name_ok(topic) {
                return Err(self.bad_name(b"topic", topic));
            }
            return Ok((chapter.to_vec(), topic.to_vec()));
        }
        if !name_ok(raw) {
            return Err(self.bad_name(b"topic", raw));
        }
        let chapter = if self.shared {
            self.shared_current()
        } else {
            let current = join(&self.dir, b"current.md");
            self.read_current(&current)?
        };
        Ok((chapter, raw.to_vec()))
    }

    fn require_open_chapter(&self, chapter: &[u8]) -> R<()> {
        self.need_chapter(chapter)?;
        let meta = self.meta.clone().unwrap_or_default();
        let chap = self.load_chapter(chapter, &meta)?;
        if chap.closed.is_some() {
            return Err(deny(&[
                &cat(&[b"chapter ", &self.chapter_label(chapter), b" is closed."]),
                &self.next(&cat(&[b"reopen chapter ", chapter])),
            ]));
        }
        Ok(())
    }

    fn no_brainstorm(&self, label: &[u8]) -> u8 {
        deny(&[
            &cat(&[
                b"there is no brainstorm ",
                &self.brainstorm_display(label),
                b" in ",
                &self.shown,
                b".",
            ]),
            &self.next(b"brainstorm --history"),
        ])
    }

    fn bad_date(&self, raw: &[u8]) -> u8 {
        deny(&[&cat(&[
            b"\"",
            raw,
            b"\" is not a DATE: give YYYY-MM-DD or YYYY-MM-DD-N, for example 2026-12-20-2.",
        ])])
    }

    fn two_open(&self, label: &[u8], open: &[Brainstorm]) -> u8 {
        let mut lines = vec![cat(&[
            b"more than one brainstorm ",
            &self.brainstorm_display(label),
            b" is open:",
        ])];
        for entry in open {
            lines.push(row_line(entry, false, self.shared));
        }
        lines.push(
            b"Next: ask the person which one stays open; in the others, change the State line to \"State: closed DATE: SUMMARY\""
                .to_vec(),
        );
        deny_lines(&lines)
    }

    fn no_file_with_date(&self, label: &[u8], date: &[u8], rows: &[Brainstorm]) -> u8 {
        let shown = self.brainstorm_display(label);
        let mut lines = vec![cat(&[
            b"there is no brainstorm ",
            &shown,
            b" with DATE ",
            date,
            b".",
        ])];
        for entry in rows {
            lines.push(row_line(entry, true, self.shared));
        }
        lines.push(self.next(&cat(&[b"show brainstorm ", &shown, b" DATE"])));
        deny_lines(&lines)
    }

    fn more_than_one(&self, label: &[u8], cmd: &[u8], rows: &[Brainstorm]) -> u8 {
        let shown = self.brainstorm_display(label);
        let mut lines = vec![cat(&[
            b"more than one brainstorm ",
            &shown,
            b" fits; give DATE.",
        ])];
        for entry in rows {
            lines.push(row_line(entry, true, self.shared));
        }
        lines.push(self.next(&cat(&[cmd, b" brainstorm ", &shown, b" DATE"])));
        deny_lines(&lines)
    }

    pub(super) fn brainstorm_start(&mut self, raw: &[u8]) -> R<()> {
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let shown = self.brainstorm_display(&label);
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        let open: Vec<Brainstorm> = labeled
            .iter()
            .filter(|entry| entry.closed.is_none())
            .cloned()
            .collect();
        if open.len() > 1 {
            return Err(self.two_open(&label, &open));
        }
        if open.is_empty() {
            self.require_open_chapter(&chapter)?;
        }
        let closed: Vec<Brainstorm> = labeled
            .into_iter()
            .filter(|entry| entry.closed.is_some())
            .collect();
        let meta = self.numbering()?;
        let chaps = self.load_all(&meta)?;
        let name_rows = self.named_notes(&chaps, &topic);
        let mut out = cat(&[
            b"Role:  brainstorm\nRoot:  ",
            &self.root,
            b"\nTopic: ",
            &shown,
            b"\nNotes: ",
            &self.shown,
            b" (",
            &self.from,
            b")\n",
        ]);
        if !self.shared
            && let Some(since) = self.meta.as_ref().and_then(|meta| meta.pause.as_ref())
        {
            out.extend_from_slice(&cat(&[
                b"Paused: since ",
                since.as_bytes(),
                b" (end with ",
                &self.loop_name,
                b" navigate resume)\n",
            ]));
        }
        out.extend_from_slice(b"\n--- open brainstorm ---\n\n");
        if let Some(entry) = open.first() {
            out.extend_from_slice(&entry.raw);
            if !entry.raw.ends_with(b"\n") {
                out.push(b'\n');
            }
        } else {
            out.extend_from_slice(b"- none\n");
        }
        out.extend_from_slice(b"\n--- closed brainstorms ---\n\n");
        if closed.is_empty() {
            out.extend_from_slice(b"- none\n");
        } else {
            for entry in &closed {
                out.extend_from_slice(&row_line(entry, true, self.shared));
                out.push(b'\n');
            }
        }
        out.extend_from_slice(b"\n--- notes with this name ---\n\n");
        if name_rows.is_empty() {
            out.extend_from_slice(b"- none\n");
        } else {
            for row in &name_rows {
                out.extend_from_slice(row);
                out.push(b'\n');
            }
        }
        out.extend_from_slice(b"\n--- instructions ---\n\n");
        out.extend_from_slice(&self.render(ROLE.as_bytes()));
        out.push(b'\n');
        self.emit(&out);
        Ok(())
    }

    pub(super) fn brainstorm_list(&mut self, history: bool) -> R<()> {
        self.need_dir()?;
        let entries = self.brainstorm_files()?;
        let open: Vec<Brainstorm> = entries
            .iter()
            .filter(|entry| entry.closed.is_none())
            .cloned()
            .collect();
        let closed: Vec<Brainstorm> = entries
            .iter()
            .filter(|entry| entry.closed.is_some())
            .cloned()
            .collect();
        let mut out = b"Open brainstorms:\n".to_vec();
        if open.is_empty() {
            out.extend_from_slice(b"- none\n");
        } else {
            for entry in &open {
                out.extend_from_slice(&row_line(entry, false, self.shared));
                out.push(b'\n');
            }
        }
        if history {
            out.extend_from_slice(b"Closed brainstorms:\n");
            if closed.is_empty() {
                out.extend_from_slice(b"- none\n");
            } else {
                for entry in &closed {
                    out.extend_from_slice(&row_line(entry, true, self.shared));
                    out.push(b'\n');
                }
            }
        } else if closed.is_empty() {
            out.extend_from_slice(b"Closed: 0\n");
        } else {
            out.extend_from_slice(&cat(&[
                b"Closed: ",
                closed.len().to_string().as_bytes(),
                b" (list: ",
                &self.loop_name,
                b" navigate brainstorm --history)\n",
            ]));
        }
        self.emit(&out);
        Ok(())
    }

    pub(super) fn brainstorm_save(&mut self, raw: &[u8]) -> R<()> {
        if !self.shared {
            self.check_pause(&self.dir)?;
        }
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let shown = self.brainstorm_display(&label);
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        let open: Vec<Brainstorm> = labeled
            .iter()
            .filter(|entry| entry.closed.is_none())
            .cloned()
            .collect();
        if open.len() > 1 {
            return Err(self.two_open(&label, &open));
        }
        let replaced = open.first().cloned();
        if replaced.is_none() {
            self.require_open_chapter(&chapter)?;
        }
        let mut input = Vec::new();
        if std::io::stdin().read_to_end(&mut input).is_err() {
            return Err(deny(&[b"cannot read the text on standard input."]));
        }
        let text = save_text(&input, &shown, &self.loop_name)?;
        let bdir = self.brainstorm_dir();
        let (chapter, topic, date, file, is_new) = match &replaced {
            Some(entry) => (
                entry.chapter.clone(),
                entry.topic.clone(),
                entry.date.clone(),
                entry.file.clone(),
                false,
            ),
            None => {
                let date = today();
                let base = cat(&[&date, b"-", &chapter, b".", &topic]);
                let mut file = cat(&[&base, b".md"]);
                if exists(&join(&bdir, &file)) {
                    let mut n = 2u64;
                    loop {
                        file = cat(&[&base, b"-", n.to_string().as_bytes(), b".md"]);
                        if !exists(&join(&bdir, &file)) {
                            break;
                        }
                        n += 1;
                    }
                }
                (chapter, topic, date, file, true)
            }
        };
        let bytes = build_file(&chapter, &topic, &date, None, &text);
        let path = join(&bdir, &file);
        let mut batch = Batch::new();
        if is_new {
            batch.mkdir_p(
                &bdir,
                vec![cat(&[b"cannot make ", &self.show(&bdir), b"."])],
            )?;
            batch.write_new(path, bytes);
        } else {
            batch.write(path, bytes);
        }
        self.commit(&batch)?;
        let rel = cat(&[b"brainstorm/", &file]);
        if is_new {
            self.emit(&cat(&[b"Brainstorm ", &shown, b" added: ", &rel, b"\n"]));
        } else {
            self.emit(&cat(&[b"Brainstorm ", &shown, b" updated: ", &rel, b"\n"]));
        }
        self.git();
        Ok(())
    }

    pub(super) fn brainstorm_show(&mut self, raw: &[u8], date: Option<&[u8]>) -> R<()> {
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let date = match date {
            Some(raw_date) => Some(parse_date_id(raw_date).ok_or_else(|| self.bad_date(raw_date))?),
            None => None,
        };
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        if labeled.is_empty() {
            return Err(self.no_brainstorm(&label));
        }
        let chosen = if let Some(date) = &date {
            match labeled.iter().find(|entry| &entry.id == date) {
                Some(entry) => entry.clone(),
                None => return Err(self.no_file_with_date(&label, date, &labeled)),
            }
        } else if labeled.len() > 1 {
            return Err(self.more_than_one(&label, b"show", &labeled));
        } else {
            labeled[0].clone()
        };
        self.emit(&chosen.raw);
        Ok(())
    }

    pub(super) fn brainstorm_close(&mut self, raw: &[u8], summary: &[u8]) -> R<()> {
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        if labeled.is_empty() {
            return Err(self.no_brainstorm(&label));
        }
        let open: Vec<Brainstorm> = labeled
            .iter()
            .filter(|entry| entry.closed.is_none())
            .cloned()
            .collect();
        if open.len() > 1 {
            return Err(self.two_open(&label, &open));
        }
        let Some(entry) = open.first() else {
            return Err(deny(&[&cat(&[
                b"brainstorm ",
                &self.brainstorm_display(&label),
                b" is already closed.",
            ])]));
        };
        let shown = self.brainstorm_display(&label);
        let summary = self.close_summary(&cat(&[b"brainstorm ", &shown]), summary)?;
        let closed = Closed {
            date: today(),
            summary,
        };
        let path = join(&self.brainstorm_dir(), &entry.file);
        let bytes = entry.bytes_with_state(Some(&closed));
        let mut batch = Batch::new();
        batch.write(path, bytes);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Closed brainstorm ",
            &shown,
            b" ",
            &entry.id,
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn brainstorm_reopen(&mut self, raw: &[u8], date: Option<&[u8]>) -> R<()> {
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let date = match date {
            Some(raw_date) => Some(parse_date_id(raw_date).ok_or_else(|| self.bad_date(raw_date))?),
            None => None,
        };
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        if labeled.is_empty() {
            return Err(self.no_brainstorm(&label));
        }
        let open: Vec<Brainstorm> = labeled
            .iter()
            .filter(|entry| entry.closed.is_none())
            .cloned()
            .collect();
        if open.len() > 1 {
            return Err(self.two_open(&label, &open));
        }
        let shown = self.brainstorm_display(&label);
        if let Some(entry) = open.first() {
            return Err(deny(&[
                &cat(&[
                    b"brainstorm ",
                    &shown,
                    b" is already open: ",
                    &path_rel(entry),
                    b".",
                ]),
                &self.next(&cat(&[b"close brainstorm ", &shown, b" SUMMARY"])),
            ]));
        }
        let chosen = if let Some(date) = &date {
            match labeled.iter().find(|entry| &entry.id == date) {
                Some(entry) => entry.clone(),
                None => return Err(self.no_file_with_date(&label, date, &labeled)),
            }
        } else if labeled.len() > 1 {
            return Err(self.more_than_one(&label, b"reopen", &labeled));
        } else {
            labeled[0].clone()
        };
        let path = join(&self.brainstorm_dir(), &chosen.file);
        let bytes = chosen.bytes_with_state(None);
        let mut batch = Batch::new();
        batch.write(path, bytes);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Reopened brainstorm ",
            &shown,
            b" ",
            &chosen.id,
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn brainstorm_remove(&mut self, raw: &[u8], date: Option<&[u8]>) -> R<()> {
        self.need_dir()?;
        let (chapter, topic) = self.brainstorm_label(raw)?;
        let label = cat(&[&chapter, b".", &topic]);
        let date = match date {
            Some(raw_date) => Some(parse_date_id(raw_date).ok_or_else(|| self.bad_date(raw_date))?),
            None => None,
        };
        let entries = self.brainstorm_files()?;
        let labeled: Vec<Brainstorm> = entries
            .into_iter()
            .filter(|entry| entry.label == label)
            .collect();
        if labeled.is_empty() {
            return Err(self.no_brainstorm(&label));
        }
        let chosen = if let Some(date) = &date {
            match labeled.iter().find(|entry| &entry.id == date) {
                Some(entry) => entry.clone(),
                None => return Err(self.no_file_with_date(&label, date, &labeled)),
            }
        } else if labeled.len() > 1 {
            return Err(self.more_than_one(&label, b"remove", &labeled));
        } else {
            labeled[0].clone()
        };
        let path = join(&self.brainstorm_dir(), &chosen.file);
        let mut batch = Batch::new();
        batch.remove(path);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Removed brainstorm ",
            &self.brainstorm_display(&label),
            b" ",
            &chosen.id,
            b".\n",
        ]));
        self.emit(b"If these notes are kept in Git or another tool, older copies may still have this text.\n");
        if self.commits_on() {
            self.git();
        }
        Ok(())
    }
}

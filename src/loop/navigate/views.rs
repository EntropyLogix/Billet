use super::model::{self, Chapter, Row};
use super::{Nav, R, cat, deny};
use crate::quote;
use std::collections::BTreeSet;

const FIND_CHARS: usize = 160;

fn find_at(text: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > text.len() {
        return None;
    }
    text.windows(needle.len())
        .position(|window| window == needle)
}

fn find_snippet(text: &[u8], needle: &[u8]) -> Vec<u8> {
    let lossy;
    let text = match std::str::from_utf8(text) {
        Ok(value) => value,
        Err(_) => {
            lossy = String::from_utf8_lossy(text);
            &lossy
        }
    };
    let bytes = text.as_bytes();
    let found = find_at(bytes, needle);
    let at = found.unwrap_or(0);
    let mut bounds: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    bounds.push(text.len());
    let chars = bounds.len() - 1;
    if chars <= FIND_CHARS {
        return bytes.to_vec();
    }
    let char_of = |byte: usize| {
        bounds
            .iter()
            .position(|&bound| bound >= byte)
            .map(|index| index.min(chars))
            .unwrap_or(chars)
    };
    let start_match = char_of(at);
    let end_match = if found.is_some() {
        char_of(at.saturating_add(needle.len()).min(bytes.len()))
    } else {
        start_match
    };
    let match_len = end_match.saturating_sub(start_match);
    let (start, end) = if match_len >= FIND_CHARS {
        (start_match, end_match)
    } else {
        let width = FIND_CHARS - 6;
        let before = width.saturating_sub(match_len) / 2;
        let mut start = start_match.saturating_sub(before);
        let mut end = start + width;
        if end > chars {
            end = chars;
            start = end - width;
        }
        if end < end_match {
            end = end_match;
            start = end.saturating_sub(width);
        }
        if start > start_match {
            start = start_match;
        }
        (start, end)
    };
    let mut out = Vec::new();
    if start > 0 {
        out.extend_from_slice(b"...");
    }
    out.extend_from_slice(&bytes[bounds[start]..bounds[end]]);
    if end < chars {
        out.extend_from_slice(b"...");
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hidden {
    None,
    Chapter,
    Topic,
}

enum Kind {
    Chapter,
    Topic,
    Decision,
    Thread,
}

struct Entry {
    ch: Vec<u8>,
    topic: Vec<u8>,
    kind: Kind,
    number: u64,
    date: Vec<u8>,
    text: Vec<u8>,
    open_summary: Option<Vec<u8>>,
    closed: Option<model::Closed>,
    hidden: Hidden,
    replaced_by: Option<u64>,
    result: Option<Vec<u8>>,
    moved_to: Option<(Vec<u8>, u64)>,
    orphan: bool,
}

impl Entry {
    fn rank(&self) -> u8 {
        match self.kind {
            Kind::Chapter | Kind::Topic => 0,
            Kind::Decision => 1,
            Kind::Thread => 2,
        }
    }
}

impl Nav {
    fn hidden_of(chap: &Chapter, topic: Option<&[u8]>, own_closed: bool) -> Hidden {
        if own_closed {
            Hidden::None
        } else if chap.closed.is_some() {
            Hidden::Chapter
        } else if let Some(name) = topic
            && let Some(t) = chap.topics.get(name)
            && t.closed.is_some()
        {
            Hidden::Topic
        } else {
            Hidden::None
        }
    }

    fn entries(chap: &Chapter) -> Vec<Entry> {
        let mut out = Vec::new();
        out.push(Entry {
            ch: chap.name.clone(),
            topic: Vec::new(),
            kind: Kind::Chapter,
            number: 0,
            date: Vec::new(),
            text: Vec::new(),
            open_summary: Some(chap.about.clone()),
            closed: chap.closed.as_ref().map(|c| model::Closed {
                date: c.date.clone(),
                summary: c.summary.clone(),
            }),
            hidden: Hidden::None,
            replaced_by: None,
            result: None,
            moved_to: None,
            orphan: false,
        });
        let mut labels: BTreeSet<Vec<u8>> = chap.topics.keys().cloned().collect();
        for t in chap.threads.values() {
            labels.insert(t.topic.clone());
        }
        for label in labels {
            if let Some(topic) = chap.topics.get(&label) {
                out.push(Entry {
                    ch: chap.name.clone(),
                    topic: label.clone(),
                    kind: Kind::Topic,
                    number: 0,
                    date: Vec::new(),
                    text: Vec::new(),
                    open_summary: topic.summary.clone(),
                    closed: topic.closed.as_ref().map(|c| model::Closed {
                        date: c.date.clone(),
                        summary: c.summary.clone(),
                    }),
                    hidden: if topic.closed.is_none() && chap.closed.is_some() {
                        Hidden::Chapter
                    } else {
                        Hidden::None
                    },
                    replaced_by: None,
                    result: None,
                    moved_to: None,
                    orphan: false,
                });
                for row in &topic.rows {
                    let Row::Decision(d) = row else {
                        continue;
                    };
                    out.push(Entry {
                        ch: chap.name.clone(),
                        topic: label.clone(),
                        kind: Kind::Decision,
                        number: d.number,
                        date: d.date.clone(),
                        text: d.text.clone(),
                        open_summary: None,
                        closed: d.closed.as_ref().map(|date| model::Closed {
                            date: date.clone(),
                            summary: Vec::new(),
                        }),
                        hidden: Self::hidden_of(chap, Some(&label), d.closed.is_some()),
                        replaced_by: d.replaced_by,
                        result: None,
                        moved_to: None,
                        orphan: false,
                    });
                }
            }
            for t in chap.threads.values().filter(|t| t.topic == label) {
                out.push(Entry {
                    ch: chap.name.clone(),
                    topic: t.topic.clone(),
                    kind: Kind::Thread,
                    number: t.number,
                    date: t.date.clone(),
                    text: t.text.clone(),
                    open_summary: None,
                    closed: t.closed.as_ref().map(|date| model::Closed {
                        date: date.clone(),
                        summary: Vec::new(),
                    }),
                    hidden: Self::hidden_of(
                        chap,
                        (!t.orphan).then_some(t.topic.as_slice()),
                        t.closed.is_some(),
                    ),
                    replaced_by: None,
                    result: t.result.clone(),
                    moved_to: t.moved_to.clone(),
                    orphan: t.orphan,
                });
            }
        }
        out.sort_by(|a, b| (&a.topic, a.rank(), a.number).cmp(&(&b.topic, b.rank(), b.number)));
        out
    }

    fn full_topic_label(&self, ch: &[u8], topic: &[u8]) -> Vec<u8> {
        let label = cat(&[ch, b".", topic]);
        if self.shared {
            super::shared_address(&label)
        } else {
            label
        }
    }

    fn full_thread_label(&self, ch: &[u8], n: u64) -> Vec<u8> {
        let label = cat(&[ch, b".T", n.to_string().as_bytes()]);
        if self.shared {
            super::shared_address(&label)
        } else {
            label
        }
    }

    pub(super) fn index_view(&self, ch: &[u8], chap: &Chapter) -> Vec<u8> {
        if !self.shared {
            return model::index_bytes(chap);
        }
        let mut out = cat(&[
            model::MARK2,
            b"\n# Notes index\n\nMade by blt-loop navigator. Do not edit.\n\nTopics:\n",
        ]);
        if chap.topics.is_empty() {
            out.extend_from_slice(b"- none\n");
        }
        for (name, topic) in &chap.topics {
            let label = self.label(ch, name);
            if let Some(c) = &topic.closed {
                out.extend_from_slice(&cat(&[
                    b"- ",
                    &label,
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
            out.extend_from_slice(&cat(&[
                b"- ",
                &label,
                format!(
                    ": decisions {}, open threads {threads}",
                    topic.open_decisions()
                )
                .as_bytes(),
            ]));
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

    fn state_words(&self, e: &Entry) -> Vec<u8> {
        if e.closed.is_some() {
            return b"closed".to_vec();
        }
        match e.hidden {
            Hidden::Chapter => cat(&[b"closed by chapter ", &self.chapter_label(&e.ch)]),
            Hidden::Topic => cat(&[b"closed by topic ", &self.full_topic_label(&e.ch, &e.topic)]),
            Hidden::None => b"open".to_vec(),
        }
    }

    fn close_words(&self, e: &Entry) -> Vec<u8> {
        if let Some(c) = &e.closed {
            return if c.date.is_empty() {
                b"closed".to_vec()
            } else {
                cat(&[b"closed ", &c.date])
            };
        }
        match e.hidden {
            Hidden::Chapter => cat(&[b"closed by chapter ", &self.chapter_label(&e.ch)]),
            Hidden::Topic => cat(&[b"closed by topic ", &self.full_topic_label(&e.ch, &e.topic)]),
            Hidden::None => b"open".to_vec(),
        }
    }

    fn find_row(&self, e: &Entry, needle: &[u8]) -> Vec<u8> {
        let state = self.state_words(e);
        let hit =
            |bytes: &[u8]| !needle.is_empty() && bytes.windows(needle.len()).any(|w| w == needle);
        match e.kind {
            Kind::Chapter => {
                let summary = match &e.closed {
                    Some(c) if hit(&c.summary) => c.summary.clone(),
                    _ => e.open_summary.clone().unwrap_or_default(),
                };
                cat(&[
                    b"- chapter ",
                    &self.chapter_label(&e.ch),
                    b" (",
                    &state,
                    b")",
                    &if summary.is_empty() {
                        Vec::new()
                    } else {
                        cat(&[b": ", &summary])
                    },
                    b"\n",
                ])
            }
            Kind::Topic => {
                let summary = match &e.closed {
                    Some(c) if hit(&c.summary) => c.summary.clone(),
                    _ => e.open_summary.clone().unwrap_or_default(),
                };
                cat(&[
                    b"- topic ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" (",
                    &state,
                    b")",
                    &if summary.is_empty() {
                        Vec::new()
                    } else {
                        cat(&[b": ", &summary])
                    },
                    b"\n",
                ])
            }
            Kind::Decision => cat(&[
                b"- decision ",
                &self.full_topic_label(&e.ch, &e.topic),
                b" ",
                e.number.to_string().as_bytes(),
                b" (",
                &state,
                b"): ",
                &e.text,
                b"\n",
            ]),
            Kind::Thread => {
                let mut out = cat(&[
                    b"- thread ",
                    &self.full_thread_label(&e.ch, e.number),
                    b" in ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" (",
                    &state,
                    b"): ",
                    &e.text,
                ]);
                if let Some(result) = &e.result {
                    out.extend_from_slice(&cat(&[b"; result: ", result]));
                }
                out.extend_from_slice(b"\n");
                out
            }
        }
    }

    fn closed_row(&self, e: &Entry, needle: &[u8]) -> Vec<u8> {
        let state = self.state_words(e);
        let hit =
            |bytes: &[u8]| !needle.is_empty() && bytes.windows(needle.len()).any(|w| w == needle);
        match e.kind {
            Kind::Chapter => {
                let summary = match &e.closed {
                    Some(c) if hit(&c.summary) => c.summary.clone(),
                    _ => e.open_summary.clone().unwrap_or_default(),
                };
                let snippet = find_snippet(&summary, needle);
                cat(&[
                    b"- chapter ",
                    &self.chapter_label(&e.ch),
                    b" (",
                    &state,
                    b")",
                    &if snippet.is_empty() {
                        Vec::new()
                    } else {
                        cat(&[b": ", &snippet])
                    },
                    b"\n",
                ])
            }
            Kind::Topic => {
                let summary = match &e.closed {
                    Some(c) if hit(&c.summary) => c.summary.clone(),
                    _ => e.open_summary.clone().unwrap_or_default(),
                };
                let snippet = find_snippet(&summary, needle);
                cat(&[
                    b"- topic ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" (",
                    &state,
                    b")",
                    &if snippet.is_empty() {
                        Vec::new()
                    } else {
                        cat(&[b": ", &snippet])
                    },
                    b"\n",
                ])
            }
            Kind::Decision => cat(&[
                b"- decision ",
                &self.full_topic_label(&e.ch, &e.topic),
                b" ",
                e.number.to_string().as_bytes(),
                b" (",
                &state,
                b"): ",
                &find_snippet(&e.text, needle),
                b"\n",
            ]),
            Kind::Thread => {
                let mut text = e.text.clone();
                if let Some(result) = &e.result {
                    text.extend_from_slice(&cat(&[b"; result: ", result]));
                }
                cat(&[
                    b"- thread ",
                    &self.full_thread_label(&e.ch, e.number),
                    b" in ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" (",
                    &state,
                    b"): ",
                    &find_snippet(&text, needle),
                    b"\n",
                ])
            }
        }
    }

    fn find_haystacks(&self, e: &Entry) -> Vec<Vec<u8>> {
        match e.kind {
            Kind::Chapter => {
                let mut hay = vec![e.ch.clone(), e.open_summary.clone().unwrap_or_default()];
                if let Some(c) = &e.closed {
                    hay.push(c.summary.clone());
                }
                hay
            }
            Kind::Topic => {
                let mut hay = vec![e.topic.clone(), e.open_summary.clone().unwrap_or_default()];
                if let Some(c) = &e.closed {
                    hay.push(c.summary.clone());
                }
                hay
            }
            Kind::Decision => vec![e.number.to_string().into_bytes(), e.text.clone()],
            Kind::Thread => {
                let mut hay = vec![
                    cat(&[e.ch.as_slice(), b".T", e.number.to_string().as_bytes()]),
                    cat(&[b"T", e.number.to_string().as_bytes()]),
                    e.text.clone(),
                ];
                if let Some(result) = &e.result {
                    hay.push(result.clone());
                }
                hay
            }
        }
    }

    fn history_row(&self, e: &Entry) -> Vec<u8> {
        let close = self.close_words(e);
        match e.kind {
            Kind::Chapter => match &e.closed {
                Some(c) => cat(&[
                    b"- chapter ",
                    &self.chapter_label(&e.ch),
                    b" (closed ",
                    &c.date,
                    b"): ",
                    &c.summary,
                    b"\n",
                ]),
                None => Vec::new(),
            },
            Kind::Topic => {
                let topic_name = if self.shared {
                    super::shared_address(&e.topic)
                } else {
                    e.topic.clone()
                };
                let mut out = cat(&[b"- topic ", &topic_name, b" (", &close, b")"]);
                match &e.closed {
                    Some(c) => out.extend_from_slice(&cat(&[b": ", &c.summary])),
                    None => {
                        if let Some(s) = &e.open_summary {
                            out.extend_from_slice(&cat(&[b": ", s]));
                        }
                    }
                }
                out.extend_from_slice(b"\n");
                out
            }
            Kind::Decision => {
                let mut out = cat(&[
                    b"- decision ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" ",
                    e.number.to_string().as_bytes(),
                    b" (",
                    &e.date,
                    b"; ",
                    &close,
                ]);
                if let Some(n) = e.replaced_by {
                    out.extend_from_slice(&cat(&[
                        b"; replaced by decision ",
                        n.to_string().as_bytes(),
                    ]));
                }
                out.extend_from_slice(&cat(&[b"): ", &e.text, b"\n"]));
                out
            }
            Kind::Thread => {
                let mut out = cat(&[
                    b"- thread ",
                    &self.full_thread_label(&e.ch, e.number),
                    b" in ",
                    &self.full_topic_label(&e.ch, &e.topic),
                    b" (",
                    &e.date,
                    b"; ",
                    &close,
                ]);
                if let Some(result) = &e.result {
                    out.extend_from_slice(&cat(&[b"; result: ", result]));
                }
                if let Some((ch, n)) = &e.moved_to {
                    out.extend_from_slice(&cat(&[b"; moved to ", &self.full_thread_label(ch, *n)]));
                }
                out.extend_from_slice(&cat(&[b"): ", &e.text, b"\n"]));
                out
            }
        }
    }

    fn history(&self, chap: &Chapter, topic: Option<&[u8]>) -> Vec<u8> {
        let mut out = Vec::new();
        for e in Self::entries(chap) {
            if e.closed.is_none() && e.hidden == Hidden::None {
                continue;
            }
            match e.kind {
                Kind::Chapter if topic.is_some() => continue,
                Kind::Chapter => {}
                _ => {
                    if let Some(want) = topic
                        && (e.topic != want || e.orphan)
                    {
                        continue;
                    }
                }
            }
            out.extend_from_slice(&self.history_row(&e));
        }
        if out.is_empty() {
            out.extend_from_slice(b"- none\n");
        }
        out
    }

    pub(super) fn threads_view(&self, ch: &[u8], chap: &Chapter, topic: Option<&[u8]>) -> Vec<u8> {
        let mut out = Vec::new();
        for t in chap.threads.values() {
            if !chap.thread_in_force(t) {
                continue;
            }
            if let Some(want) = topic
                && (t.orphan || t.topic != want)
            {
                continue;
            }
            let topic_shown = if self.shared {
                super::shared_address(&t.topic)
            } else {
                t.topic.clone()
            };
            out.extend_from_slice(&cat(&[
                b"- [ ] ",
                &self.thread_label(ch, t.number),
                b" ",
                &t.date,
                b" ",
                &topic_shown,
                b": ",
                &t.text,
                b"\n",
            ]));
        }
        if out.is_empty() {
            out.extend_from_slice(b"- none\n");
        }
        out
    }

    pub(super) fn chapter_view(&self, name: &[u8], chap: &Chapter) -> Vec<u8> {
        let display = if self.shared {
            super::shared_address(name)
        } else {
            name.to_vec()
        };
        let mut out;
        if self.has_chapters {
            out = cat(&[
                b"Chapter: ",
                &display,
                b" (",
                &chap.about,
                b")\n\n--- index (",
                &display,
                b") ---\n\n",
                &self.index_view(name, chap),
                b"\n--- open threads (",
                &display,
                b") ---\n\n",
            ]);
        } else {
            out = cat(&[
                b"Chapter: ",
                &display,
                b"\n\n--- index ---\n\n",
                &self.index_view(name, chap),
                b"\n--- open threads ---\n\n",
            ]);
        }
        out.extend_from_slice(&self.threads_view(name, chap, None));
        out
    }

    fn topic_view(&self, ch: &[u8], name: &[u8], chap: &Chapter) -> Vec<u8> {
        let topic = &chap.topics[name];
        let mut out = Vec::new();
        if self.has_chapters {
            let display = if self.shared {
                super::shared_address(ch)
            } else {
                ch.to_vec()
            };
            out.extend_from_slice(&cat(&[b"Chapter: ", &display, b"\n\n"]));
        }
        out.extend_from_slice(&cat(&[model::MARK2, b"\n# ", name, b"\n\n"]));
        if let Some(summary) = &topic.summary {
            out.extend_from_slice(&cat(&[b"Summary: ", summary, b"\n\n"]));
        }
        for line in &topic.head {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        out.extend_from_slice(b"## Decisions\n\n");
        let mut any = false;
        for row in &topic.rows {
            match row {
                Row::Decision(d) if d.closed.is_none() => {
                    any = true;
                    out.extend_from_slice(&cat(&[
                        b"- ",
                        d.number.to_string().as_bytes(),
                        b" (",
                        &d.date,
                        b"): ",
                        &d.text,
                        b"\n",
                    ]));
                }
                Row::Line(line) => {
                    out.extend_from_slice(line);
                    out.push(b'\n');
                }
                _ => {}
            }
        }
        if !any {
            out.extend_from_slice(b"- none\n");
        }
        for line in &topic.tail {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        let label = self.label(ch, name);
        out.extend_from_slice(&cat(&[b"\nOpen threads of ", &label, b":\n"]));
        out.extend_from_slice(&self.threads_view(ch, chap, Some(name)));
        out
    }

    pub(super) fn show_topic(&mut self, raw: &[u8], history: bool) -> R<()> {
        self.need_dir()?;
        let tail: &[u8] = if history { b" --history" } else { b"" };
        let (ch, topic) = self.parse_topic(b"show", raw, tail)?;
        let meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        let label = self.label(&ch, &topic);
        if history {
            self.emit(&cat(&[
                b"History of ",
                &label,
                b":\n",
                &self.history(&chap, Some(&topic)),
            ]));
            return Ok(());
        }
        if let Some(c) = &chap.closed {
            let display = if self.shared {
                super::shared_address(&ch)
            } else {
                ch.clone()
            };
            self.emit(&cat(&[
                b"- ",
                &display,
                b": closed ",
                &c.date,
                b": ",
                &c.summary,
                b"\n",
            ]));
            self.emit(&self.next(&cat(&[b"show ", &label, b" --history\n"])));
            return Ok(());
        }
        let t = &chap.topics[&topic];
        if let Some(c) = &t.closed {
            let display = if self.shared {
                super::shared_address(&topic)
            } else {
                topic.clone()
            };
            self.emit(&cat(&[
                b"- ",
                &display,
                b": closed ",
                &c.date,
                b": ",
                &c.summary,
                b"\n",
            ]));
            self.emit(&self.next(&cat(&[b"show ", &label, b" --history\n"])));
            return Ok(());
        }
        self.emit(&self.topic_view(&ch, &topic, &chap));
        Ok(())
    }

    pub(super) fn show_chapter(&mut self, name: &[u8], history: bool) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        self.need_chapter(name)?;
        let cdir = self.chapter_dir(name);
        let meta = if history {
            self.numbering()?
        } else {
            self.meta.clone().unwrap_or_default()
        };
        let chap = self.load_chapter_at(&cdir, name, &meta)?;
        if history {
            let display = if self.shared {
                super::shared_address(name)
            } else {
                name.to_vec()
            };
            self.emit(&cat(&[
                b"History of ",
                &display,
                b":\n",
                &self.history(&chap, None),
            ]));
            return Ok(());
        }
        if let Some(c) = &chap.closed {
            let display = if self.shared {
                super::shared_address(name)
            } else {
                name.to_vec()
            };
            self.emit(&cat(&[
                b"- ",
                &display,
                b": closed ",
                &c.date,
                b": ",
                &c.summary,
                b"\n",
            ]));
            self.emit(&self.next(&cat(&[b"show chapter ", name, b" --history\n"])));
            return Ok(());
        }
        self.emit(&self.chapter_view(name, &chap));
        Ok(())
    }

    pub(super) fn named_notes(&self, chaps: &[Chapter], name: &[u8]) -> Vec<Vec<u8>> {
        let mut chapters = Vec::new();
        let mut topics = Vec::new();
        for chap in chaps {
            for e in Self::entries(chap) {
                let state = self.state_words(&e);
                match &e.kind {
                    Kind::Chapter if e.ch == name => {
                        chapters.push(cat(&[
                            b"- chapter ",
                            &self.chapter_label(&e.ch),
                            b" (",
                            &state,
                            b")",
                        ]));
                    }
                    Kind::Topic if e.topic == name => {
                        topics.push(cat(&[
                            b"- topic ",
                            &self.full_topic_label(&e.ch, &e.topic),
                            b" (",
                            &state,
                            b")",
                        ]));
                    }
                    _ => {}
                }
            }
        }
        chapters.extend(topics);
        chapters
    }

    pub(super) fn find(&mut self, text: &[u8], full: bool) -> R<()> {
        self.need_dir()?;
        if text.is_empty() {
            return Err(deny(&[b"give text to find.", &self.next(b"find TEXT")]));
        }
        let meta = self.numbering()?;
        let chaps = self.load_all(&meta)?;
        let mut out = Vec::new();
        let mut shortened = false;
        for chap in &chaps {
            for e in Self::entries(chap) {
                let hay = self.find_haystacks(&e);
                if hay
                    .iter()
                    .any(|bytes| bytes.windows(text.len()).any(|w| w == text))
                {
                    if full || (e.closed.is_none() && e.hidden == Hidden::None) {
                        out.extend_from_slice(&self.find_row(&e, text));
                    } else {
                        shortened = true;
                        out.extend_from_slice(&self.closed_row(&e, text));
                    }
                }
            }
        }
        for entry in self.brainstorm_files()? {
            if entry.matches(text) {
                out.extend_from_slice(&super::brainstorm::row_line(&entry, false, self.shared));
                out.push(b'\n');
            }
        }
        if out.is_empty() {
            self.emit(b"No notes match.\n");
        } else {
            if shortened {
                let mut cmd = b"find ".to_vec();
                if !self.shared && text.starts_with(b"shared:") {
                    cmd.extend_from_slice(b"-- ");
                }
                cmd.extend_from_slice(&quote(text, true));
                cmd.extend_from_slice(b" --full\n");
                out.extend_from_slice(&self.next(&cmd));
            }
            self.emit(&out);
        }
        Ok(())
    }
}

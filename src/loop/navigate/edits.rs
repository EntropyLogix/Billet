use super::batch::{Batch, Failed, Scope};
use super::channel;
use super::model::{self, Chapter, Decision, Meta, Row, Thread, Topic};
use super::{
    GENERAL, Nav, R, Target, USAGE, cat, deny, exists, has_cntrl, has_unicode_line_break, hint_arg,
    join, name_ok, plain_dir, shared_address, split_dot, today,
};
use std::collections::{BTreeMap, BTreeSet};

fn notebook_label(shared: bool, value: &[u8]) -> Vec<u8> {
    if shared {
        shared_address(value)
    } else {
        value.to_vec()
    }
}

fn notebook_chapter_dir(root: &[u8], chapter: &[u8]) -> Vec<u8> {
    if chapter == GENERAL {
        root.to_vec()
    } else {
        cat(&[root, b"/chapters/", chapter])
    }
}

fn list_chapters_at(dir: &[u8], meta: &Meta) -> R<Vec<Vec<u8>>> {
    let ch = join(dir, b"chapters");
    if !exists(&ch) {
        return Ok(vec![GENERAL.to_vec()]);
    }
    if !plain_dir(&ch) {
        return Err(deny(&[b"cannot read the notes chapters."]));
    }
    let retired: BTreeSet<Vec<u8>> = meta.retired.iter().map(|n| n.as_bytes().to_vec()).collect();
    let mut names = vec![GENERAL.to_vec()];
    for name in super::glob_all(&ch) {
        let item = join(&ch, &name);
        if retired.contains(&name) && plain_dir(&item) {
            continue;
        }
        if plain_dir(&item) && name != GENERAL && !has_cntrl(&name) && name_ok(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

fn read_notebook_meta(dir: &[u8], chapters: &[Vec<u8>]) -> R<Meta> {
    match model::read_meta(dir).map_err(|_| deny(&[b"cannot read the notes metadata."]))? {
        Some(meta) => Ok(meta),
        None => model::scan(dir, chapters).map_err(|_| deny(&[b"cannot read the notes metadata."])),
    }
}

fn load_notebook_all(dir: &[u8]) -> R<(Meta, Vec<Chapter>)> {
    let initial = model::read_meta(dir)
        .map_err(|_| deny(&[b"cannot read the notes metadata."]))?
        .unwrap_or_default();
    let names = list_chapters_at(dir, &initial)?;
    let extra = names
        .iter()
        .filter(|name| name.as_slice() != GENERAL)
        .cloned()
        .collect::<Vec<_>>();
    let meta = if initial.saved {
        initial
    } else {
        read_notebook_meta(dir, &extra)?
    };
    let mut chapters = Vec::with_capacity(names.len());
    for name in names {
        let cdir = notebook_chapter_dir(dir, &name);
        chapters.push(model::load(
            &cdir,
            &name,
            &meta,
            &|_| deny(&[b"cannot read the notes."]),
            &|_| deny(&[b"cannot read the notes."]),
            None,
        )?);
    }
    Ok((meta, chapters))
}

fn stage_threads_at(batch: &mut Batch, chap: &Chapter) {
    let history = join(&chap.dir, b"history.md");
    if chap.has_history {
        batch.write(history, model::history_bytes(chap));
    } else if !chap.closed_threads().is_empty() {
        batch.write_new(history, model::history_bytes(chap));
    }
    batch.write(join(&chap.dir, b"open.md"), model::open_bytes(chap));
    batch.write(join(&chap.dir, b"index.md"), model::index_bytes(chap));
}

fn stage_meta_at(batch: &mut Batch, dir: &[u8], old: &Meta, new_meta: &Meta) {
    let same = if old.saved {
        old.same(new_meta)
    } else {
        new_meta.same(&Meta::default())
    };
    if !same {
        let path = join(dir, model::STATE);
        let bytes = model::meta_bytes(new_meta);
        if old.saved {
            batch.write(path, bytes);
        } else {
            batch.write_new(path, bytes);
        }
    }
}

fn existing_decisions(chaps: &[Chapter]) -> BTreeSet<u64> {
    chaps
        .iter()
        .flat_map(|chap| chap.topics.values())
        .flat_map(|topic| topic.rows.iter())
        .filter_map(|row| match row {
            Row::Decision(decision) => Some(decision.number),
            Row::Line(_) => None,
        })
        .collect()
}

fn check_decision_chains(
    source_meta: &Meta,
    source_chaps: &[Chapter],
    existing: &BTreeSet<u64>,
    moved_chapter: &[u8],
    moved_topic: Option<&[u8]>,
    moved_numbers: &BTreeSet<u64>,
) -> R<()> {
    let mut root_state: BTreeMap<u64, (bool, bool)> = BTreeMap::new();
    for &id in existing {
        let root = source_meta.chain_root(id);
        let entry = root_state.entry(root).or_insert((false, false));
        if moved_numbers.contains(&id) {
            entry.0 = true;
        } else {
            entry.1 = true;
        }
    }
    if root_state
        .values()
        .any(|&(has_moved, has_unmoved)| has_moved && has_unmoved)
    {
        return Err(deny(&[
            b"cannot move: a decision chain would link project notes and shared notes.",
        ]));
    }
    for (from, to) in &source_meta.chain {
        if existing.contains(from)
            && existing.contains(to)
            && moved_numbers.contains(from) != moved_numbers.contains(to)
        {
            return Err(deny(&[
                b"cannot move: a decision chain would link project notes and shared notes.",
            ]));
        }
    }
    for chap in source_chaps {
        for (tname, topic) in &chap.topics {
            let is_moved = chap.name == moved_chapter
                && moved_topic.is_none_or(|want| tname.as_slice() == want);
            for row in &topic.rows {
                let Row::Decision(decision) = row else {
                    continue;
                };
                let Some(replaced_by) = decision.replaced_by else {
                    continue;
                };
                if !existing.contains(&replaced_by) {
                    continue;
                }
                if is_moved != moved_numbers.contains(&replaced_by) {
                    return Err(deny(&[
                        b"cannot move: a decision chain would link project notes and shared notes.",
                    ]));
                }
            }
        }
    }
    Ok(())
}

fn move_decision_chains(
    source_meta: &mut Meta,
    destination_meta: &mut Meta,
    existing: &BTreeSet<u64>,
    decision_map: &BTreeMap<u64, u64>,
) {
    let mut moved_by_root: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (&old_num, &new_num) in decision_map {
        let root = source_meta.chain_root(old_num);
        moved_by_root.entry(root).or_default().push(new_num);
    }
    let drop_keys = source_meta
        .chain
        .iter()
        .filter_map(|(&from, &to)| {
            (decision_map.contains_key(&from)
                || decision_map.contains_key(&to)
                || !existing.contains(&from))
            .then_some(from)
        })
        .collect::<Vec<_>>();
    for from in drop_keys {
        source_meta.chain.remove(&from);
    }
    for (old_root, mut new_members) in moved_by_root {
        new_members.sort_unstable();
        let new_root = decision_map
            .get(&old_root)
            .copied()
            .unwrap_or(new_members[0]);
        for member in new_members {
            if member != new_root {
                destination_meta.chain.insert(member, new_root);
            }
        }
    }
}

fn reserve_moved_links_in(chaps: &[Chapter], target: &[u8], meta: &mut Meta) {
    for chap in chaps {
        for t in chap.threads.values() {
            if let Some((mch, n)) = &t.moved_to
                && *mch == target
            {
                meta.reserve_moved_target(&chap.name, t.number, target, *n);
            }
        }
    }
}

fn read_current_at(dir: &[u8]) -> Option<Vec<u8>> {
    let path = join(dir, b"current.md");
    std::fs::read(super::fsp(&path))
        .ok()
        .and_then(|bytes| super::about_line(&bytes))
}

fn key(ch: &[u8], name: &[u8]) -> String {
    format!(
        "{}.{}",
        String::from_utf8_lossy(ch),
        String::from_utf8_lossy(name)
    )
}

impl Nav {
    pub(super) fn not_thread(&self, raw: &[u8]) -> u8 {
        if self.has_chapters {
            deny(&[
                &cat(&[b"\"", raw, b"\" is not a thread: give CHAPTER.T3."]),
                USAGE,
            ])
        } else {
            deny(&[
                &cat(&[
                    b"\"",
                    raw,
                    b"\" is not a thread: give T and its number, for example T3.",
                ]),
                USAGE,
            ])
        }
    }

    fn already_closed(&self, what: &[u8]) -> u8 {
        deny(&[&cat(&[what, b" is already closed."])])
    }

    fn already_open(&self, what: &[u8]) -> u8 {
        deny(&[&cat(&[what, b" is already open."])])
    }

    fn no_thread(&self, ch: &[u8], n: u64) -> u8 {
        let tid = self.thread_label(ch, n);
        if self.has_chapters {
            deny(&[&cat(&[
                b"there is no thread ",
                &tid,
                b" in chapter ",
                &self.chapter_label(ch),
                b".",
            ])])
        } else {
            deny(&[&cat(&[b"there is no thread ", &tid, b" in open.md."])])
        }
    }

    fn no_decision(&self, label: &[u8], n: u64, history: u8) -> u8 {
        let n = n.to_string();
        let next = match history {
            1 => self.next(&cat(&[b"show ", label, b" --history"])),
            _ => self.next(&cat(&[b"show ", label])),
        };
        let next = if history == 2 {
            cat(&[
                b"Next: ",
                &self.loop_name,
                b" navigate show ",
                label,
                b", or ",
                &self.loop_name,
                b" navigate show ",
                label,
                b" --history",
            ])
        } else {
            next
        };
        deny(&[
            &cat(&[b"there is no decision ", n.as_bytes(), b" in ", label, b"."]),
            &next,
        ])
    }

    pub(super) fn close_summary(&self, what: &[u8], summary: &[u8]) -> R<Vec<u8>> {
        let text = String::from_utf8_lossy(summary);
        let ok = !text.trim().is_empty()
            && !has_cntrl(summary)
            && !has_unicode_line_break(summary)
            && text.chars().count() <= 150;
        if !ok {
            return Err(deny(&[
                &cat(&[
                    b"give a one-line summary of 1 to 150 characters for ",
                    what,
                    b".",
                ]),
                &self.next(&cat(&[b"close ", what, b" SUMMARY"])),
            ]));
        }
        Ok(summary.to_vec())
    }

    fn thread_close(&mut self, ch: &[u8], n: u64, result: Option<Vec<u8>>, alias: bool) -> R<()> {
        let meta = self.numbering()?;
        let cdir = self.chapter_dir(ch);
        let mut chap = self.load_chapter_at(&cdir, ch, &meta)?;
        self.open_scope(&chap, ch, None)?;
        let tid = self.thread_label(ch, n);
        let Some(t) = chap.threads.get(&n) else {
            return Err(self.no_thread(ch, n));
        };
        self.open_scope(&chap, ch, (!t.orphan).then_some(t.topic.as_slice()))?;
        if let Some(result) = &result {
            self.text(result, b"RESULT")?;
            let text = String::from_utf8_lossy(result);
            if text.trim().is_empty() {
                return Err(deny(&[b"RESULT is empty.", USAGE]));
            }
            if has_unicode_line_break(result) {
                return Err(deny(&[
                    b"RESULT has a line break or another control character; give one line.",
                ]));
            }
        }
        if let Some((dch, dn)) = t.moved_to.clone() {
            let raw_dest = cat(&[&dch, b".T", dn.to_string().as_bytes()]);
            let dest = if self.shared {
                shared_address(&raw_dest)
            } else {
                raw_dest
            };
            let cmd: &[u8] = if alias { b"done" } else { b"close thread" };
            let tail = result
                .as_ref()
                .map_or_else(Vec::new, |r| cat(&[b" ", &crate::quote(r, false)]));
            return Err(deny(&[
                &cat(&[&tid, b" was moved to ", &dest, b"."]),
                &self.next(&cat(&[cmd, b" ", &dest, &tail])),
            ]));
        }
        if t.closed.is_some() {
            return Err(if alias {
                deny(&[&cat(&[&tid, b" is already done."])])
            } else {
                self.already_closed(&cat(&[b"thread ", &tid]))
            });
        }
        let t = chap.threads.get_mut(&n).expect("thread exists");
        t.closed = Some(today());
        t.result = result;
        let mut batch = Batch::new();
        self.stage_threads(&mut batch, &chap);
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        if alias {
            self.emit(&cat(&[&tid, b" is done\n"]));
        } else {
            self.emit(&cat(&[b"Closed thread ", &tid, b"\n"]));
        }
        self.git();
        Ok(())
    }

    fn topic_file(&self, chap: &Chapter, name: &[u8]) -> Vec<u8> {
        cat(&[&chap.dir, b"/topics/", name, b".md"])
    }

    fn need_topics_dir(&self, batch: &mut Batch, dir: &[u8]) -> R<()> {
        let tdir = join(dir, b"topics");
        batch.mkdir_p(
            &tdir,
            vec![cat(&[b"cannot make ", &self.show(&tdir), b"."])],
        )
    }

    fn write_topic(&self, batch: &mut Batch, chap: &Chapter, name: &[u8]) -> R<()> {
        self.need_topics_dir(batch, &chap.dir)?;
        batch.write(
            self.topic_file(chap, name),
            model::topic_bytes(name, &chap.topics[name]),
        );
        batch.write(join(&chap.dir, b"index.md"), model::index_bytes(chap));
        Ok(())
    }

    pub(super) fn topic(&mut self, raw: &[u8], text: Option<Vec<u8>>) -> R<()> {
        self.text(raw, b"NAME")?;
        match split_dot(raw) {
            Some((ch, topic)) => {
                if !name_ok(ch) {
                    return Err(self.bad_name(b"chapter", ch));
                }
                self.topic_name(topic)?;
            }
            None => self.topic_name(raw)?,
        }
        self.need_dir()?;
        let (ch, name) = self.parse_topic(
            b"topic",
            raw,
            &text
                .as_deref()
                .map_or_else(Vec::new, |t| hint_arg(t, b"TEXT")),
        )?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        let label = self.label(&ch, &name);
        let mut batch = Batch::new();
        if chap.topics.contains_key(&name) {
            match text {
                None => {
                    batch.write(join(&cdir, b"index.md"), model::index_bytes(&chap));
                    self.commit(&batch)?;
                    self.emit(&cat(&[b"Topic ", &label, b" exists\n"]));
                }
                Some(text) => {
                    self.topic_summary(&text)?;
                    self.open_scope(&chap, &ch, Some(&name))?;
                    chap.topics.get_mut(&name).expect("topic exists").summary = Some(text.clone());
                    meta.legacy.remove(&key(&ch, &name));
                    self.write_topic(&mut batch, &chap, &name)?;
                    self.stage_meta(&mut batch, &meta);
                    self.commit(&batch)?;
                    self.emit(&cat(&[b"Topic ", &label, b" updated: ", &text, b"\n"]));
                }
            }
        } else {
            self.open_scope(&chap, &ch, None)?;
            let summary = match &text {
                Some(text) => {
                    self.topic_summary(text)?;
                    Some(text.clone())
                }
                None => None,
            };
            chap.topics.insert(
                name.clone(),
                Topic {
                    summary,
                    closed: None,
                    head: Vec::new(),
                    rows: Vec::new(),
                    tail: Vec::new(),
                    legacy: false,
                },
            );
            self.write_topic(&mut batch, &chap, &name)?;
            if chap.threads.values().any(|t| t.orphan && t.topic == name) {
                self.stage_thread_files(&mut batch, &chap);
            }
            self.stage_meta(&mut batch, &meta);
            self.commit(&batch)?;
            match text {
                Some(text) => self.emit(&cat(&[b"Topic ", &label, b" added: ", &text, b"\n"])),
                None => self.emit(&cat(&[b"Topic ", &label, b" added\n"])),
            }
        }
        self.git();
        Ok(())
    }

    pub(super) fn decide(&mut self, raw: &[u8], text: &[u8], replaces: Option<u64>) -> R<()> {
        self.need_dir()?;
        let mut tail = hint_arg(text, b"TEXT");
        if let Some(n) = replaces {
            tail.extend_from_slice(b" --replaces ");
            tail.extend_from_slice(n.to_string().as_bytes());
        } else if matches!(text, b"--" | b"--replaces") {
            tail = cat(&[b" --", &tail]);
        }
        let (ch, topic) = self.parse_topic(b"decide", raw, &tail)?;
        self.text(text, b"TEXT")?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        self.open_scope(&chap, &ch, Some(&topic))?;
        let label = self.label(&ch, &topic);
        let n = meta
            .decision_high
            .checked_add(1)
            .ok_or_else(|| self.notes_read_failed(&cdir))?;
        let mut replaced = None;
        let t = chap.topics.get_mut(&topic).expect("topic exists");
        if let Some(old) = replaces {
            let Some(d) = t.rows.iter_mut().find_map(|row| match row {
                Row::Decision(d) if d.number == old => Some(d),
                _ => None,
            }) else {
                return Err(self.no_decision(&label, old, 0));
            };
            if d.closed.is_some() {
                let what = cat(&[b"decision ", &label, b" ", old.to_string().as_bytes()]);
                return Err(deny(&[
                    &cat(&[&what, b" is closed."]),
                    &self.next(&cat(&[b"show ", &label])),
                ]));
            }
            d.closed = Some(today());
            d.replaced_by = Some(n);
            meta.chain.insert(n, meta.chain_root(old));
            replaced = Some(old);
        }
        meta.decision_high = n;
        meta.legacy.remove(&key(&ch, &topic));
        t.rows.push(Row::Decision(Decision {
            number: n,
            date: today(),
            text: text.to_vec(),
            closed: None,
            replaced_by: None,
        }));
        let mut batch = Batch::new();
        self.write_topic(&mut batch, &chap, &topic)?;
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        let n = n.to_string();
        match replaced {
            Some(old) => self.emit(&cat(&[
                b"Noted in ",
                &label,
                b" (decision ",
                n.as_bytes(),
                b", replaces ",
                old.to_string().as_bytes(),
                b"): ",
                text,
                b"\n",
            ])),
            None => self.emit(&cat(&[
                b"Noted in ",
                &label,
                b" (decision ",
                n.as_bytes(),
                b"): ",
                text,
                b"\n",
            ])),
        }
        self.git();
        Ok(())
    }

    fn reserve_moved_links(&self, target: &[u8], meta: &mut Meta) -> R<()> {
        let mut order = vec![GENERAL.to_vec()];
        order.extend(self.chapters.iter().cloned());
        for ch in order {
            let cdir = self.chapter_dir(&ch);
            let (threads, _) = model::load_threads(&cdir, &|path| self.foreign(path), None)?;
            for t in threads.values() {
                if let Some((mch, n)) = &t.moved_to
                    && *mch == target
                {
                    meta.reserve_moved_target(&ch, t.number, target, *n);
                }
            }
        }
        Ok(())
    }

    pub(super) fn open_thread(&mut self, raw: &[u8], text: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(b"open", raw, &hint_arg(text, b"TEXT"))?;
        self.text(text, b"TEXT")?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        self.open_scope(&chap, &ch, Some(&topic))?;
        let label = self.label(&ch, &topic);
        meta.keep_thread_high(&chap);
        self.reserve_moved_links(&ch, &mut meta)?;
        let ckey = String::from_utf8_lossy(&ch).into_owned();
        let high = meta.thread_high.entry(ckey).or_insert(0);
        let n = high
            .checked_add(1)
            .ok_or_else(|| self.notes_read_failed(&cdir))?;
        *high = n;
        let new_id = model::thread_id(&ch, n);
        meta.thread_ids.entry(new_id.clone()).or_insert(new_id);
        let tid = self.thread_label(&ch, n);
        chap.threads.insert(
            n,
            Thread {
                number: n,
                date: today(),
                topic: topic.clone(),
                text: text.to_vec(),
                closed: None,
                result: None,
                moved_to: None,
                orphan: false,
            },
        );
        let mut batch = Batch::new();
        self.stage_threads(&mut batch, &chap);
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Opened ", &tid, b" in ", &label, b": ", text, b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn done(&mut self, raw: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, n) = self.parse_thread(b"done", raw, b"")?;
        self.thread_close(&ch, n, None, true)
    }

    fn close_chapter(&mut self, name: &[u8], summary: &[u8]) -> R<()> {
        self.need_dir()?;
        self.chapter_name(name)?;
        let shown = self.chapter_label(name);
        if name == GENERAL {
            return Err(deny(&[&cat(&[b"chapter ", &shown, b" cannot be closed."])]));
        }
        self.need_chapter(name)?;
        let meta = self.numbering()?;
        let cdir = self.chapter_dir(name);
        let mut chap = self.load_chapter_at(&cdir, name, &meta)?;
        if chap.closed.is_some() {
            return Err(self.already_closed(&cat(&[b"chapter ", &shown])));
        }
        let summary = self.close_summary(&cat(&[b"chapter ", &shown]), summary)?;
        if !chap.open_threads().is_empty() {
            return Err(deny(&[
                &cat(&[b"chapter ", &shown, b" has open threads."]),
                &self.next(&cat(&[b"show chapter ", name])),
            ]));
        }
        chap.closed = Some(model::Closed {
            date: today(),
            summary,
        });
        let mut batch = Batch::new();
        batch.write(
            join(&cdir, b"about.md"),
            model::about_bytes(&chap.about, chap.closed.as_ref()),
        );
        let fell = if self.shared {
            channel::read_current(&self.root_path, &self.dir).as_deref() == Some(name)
        } else {
            let current = join(&self.dir, b"current.md");
            let is_cur = self.read_current(&current)? == name;
            if is_cur {
                batch.write(current, model::current_bytes(GENERAL));
            }
            is_cur
        };
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        if self.shared && fell {
            channel::write_current(&self.root_path, &self.dir, GENERAL)
                .map_err(|error| deny(&[error.to_string().as_bytes()]))?;
        }
        self.emit(&cat(&[b"Closed chapter ", &shown, b"\n"]));
        if fell {
            self.emit(&cat(&[
                b"Current chapter is now ",
                &self.chapter_label(GENERAL),
                b"\n",
            ]));
        }
        self.git();
        Ok(())
    }

    fn close_topic(&mut self, raw: &[u8], summary: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, name) = self.parse_topic(b"close topic", raw, &hint_arg(summary, b"SUMMARY"))?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &name, false)?;
        self.open_scope(&chap, &ch, None)?;
        let label = self.label(&ch, &name);
        let t = chap.topics.get_mut(&name).expect("topic exists");
        if t.closed.is_some() {
            return Err(self.already_closed(&cat(&[b"topic ", &label])));
        }
        let summary = self.close_summary(&cat(&[b"topic ", &label]), summary)?;
        if chap
            .threads
            .values()
            .any(|t| !t.orphan && t.topic == name && t.closed.is_none())
        {
            return Err(deny(&[
                &cat(&[b"topic ", &label, b" has open threads."]),
                &self.next(&cat(&[b"show ", &label])),
            ]));
        }
        t.closed = Some(model::Closed {
            date: today(),
            summary,
        });
        meta.legacy.remove(&key(&ch, &name));
        let mut batch = Batch::new();
        self.write_topic(&mut batch, &chap, &name)?;
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[b"Closed topic ", &label, b"\n"]));
        self.git();
        Ok(())
    }

    fn close_decision(&mut self, raw: &[u8], n: u64) -> R<()> {
        self.need_dir()?;
        let (ch, topic) = self.parse_topic(
            b"close decision",
            raw,
            &cat(&[b" ", n.to_string().as_bytes()]),
        )?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &topic, false)?;
        self.open_scope(&chap, &ch, Some(&topic))?;
        let label = self.label(&ch, &topic);
        let t = chap.topics.get_mut(&topic).expect("topic exists");
        let Some(d) = t.rows.iter_mut().find_map(|row| match row {
            Row::Decision(d) if d.number == n => Some(d),
            _ => None,
        }) else {
            return Err(self.no_decision(&label, n, 2));
        };
        if d.closed.is_some() {
            let what = cat(&[b"decision ", &label, b" ", n.to_string().as_bytes()]);
            return Err(self.already_closed(&what));
        }
        d.closed = Some(today());
        meta.legacy.remove(&key(&ch, &topic));
        let mut batch = Batch::new();
        self.write_topic(&mut batch, &chap, &topic)?;
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Closed decision ",
            &label,
            b" ",
            n.to_string().as_bytes(),
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    fn close_thread(&mut self, raw: &[u8], result: Option<Vec<u8>>) -> R<()> {
        self.need_dir()?;
        let (ch, n) = self.parse_thread(
            b"close thread",
            raw,
            &result
                .as_deref()
                .map_or_else(Vec::new, |r| hint_arg(r, b"RESULT")),
        )?;
        self.thread_close(&ch, n, result, false)
    }

    pub(super) fn close(&mut self, target: Target<'_>, arg: Option<Vec<u8>>) -> R<()> {
        match target {
            Target::Chapter(name) => self.close_chapter(name, &arg.unwrap_or_default()),
            Target::Topic(raw) => self.close_topic(raw, &arg.unwrap_or_default()),
            Target::Decision(raw, n) => self.close_decision(raw, n),
            Target::Thread(raw) => self.close_thread(raw, arg),
        }
    }

    pub(super) fn reopen(&mut self, target: Target<'_>) -> R<()> {
        match target {
            Target::Chapter(name) => {
                self.need_dir()?;
                self.chapter_name(name)?;
                self.need_chapter(name)?;
                let meta = self.numbering()?;
                let cdir = self.chapter_dir(name);
                let mut chap = self.load_chapter_at(&cdir, name, &meta)?;
                if chap.closed.is_none() {
                    return Err(self.already_open(&cat(&[b"chapter ", &self.chapter_label(name)])));
                }
                chap.closed = None;
                let mut batch = Batch::new();
                batch.write(
                    join(&cdir, b"about.md"),
                    model::about_bytes(&chap.about, None),
                );
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
                self.emit(&cat(&[
                    b"Reopened chapter ",
                    &self.chapter_label(name),
                    b"\n",
                ]));
                self.git();
            }
            Target::Topic(raw) => {
                self.need_dir()?;
                let (ch, name) = self.parse_topic(b"reopen topic", raw, b"")?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
                self.need_topic(&chap, &ch, &name, false)?;
                self.open_scope(&chap, &ch, None)?;
                let label = self.label(&ch, &name);
                let t = chap.topics.get_mut(&name).expect("topic exists");
                if t.closed.is_none() {
                    return Err(self.already_open(&cat(&[b"topic ", &label])));
                }
                t.closed = None;
                meta.legacy.remove(&key(&ch, &name));
                let mut batch = Batch::new();
                self.write_topic(&mut batch, &chap, &name)?;
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
                self.emit(&cat(&[b"Reopened topic ", &label, b"\n"]));
                self.git();
            }
            Target::Decision(raw, n) => {
                self.need_dir()?;
                let (ch, topic) = self.parse_topic(
                    b"reopen decision",
                    raw,
                    &cat(&[b" ", n.to_string().as_bytes()]),
                )?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
                self.need_topic(&chap, &ch, &topic, false)?;
                self.open_scope(&chap, &ch, Some(&topic))?;
                let label = self.label(&ch, &topic);
                {
                    let t = &chap.topics[&topic];
                    match t.decision(n) {
                        None => return Err(self.no_decision(&label, n, 1)),
                        Some(d) if d.closed.is_none() => {
                            let what = cat(&[b"decision ", &label, b" ", n.to_string().as_bytes()]);
                            return Err(self.already_open(&what));
                        }
                        Some(_) => {}
                    }
                }
                let root = meta.chain_root(n);
                for other in self.load_all(&meta)? {
                    for (tname, t) in &other.topics {
                        for row in &t.rows {
                            let Row::Decision(d) = row else {
                                continue;
                            };
                            if d.number != n
                                && d.closed.is_none()
                                && meta.chain_root(d.number) == root
                            {
                                let ol = self.label(&other.name, tname);
                                let what = cat(&[
                                    b"decision ",
                                    &ol,
                                    b" ",
                                    d.number.to_string().as_bytes(),
                                ]);
                                return Err(deny(&[
                                    &cat(&[&what, b" is open in the same chain."]),
                                    &self.next(&cat(&[b"close ", &what])),
                                ]));
                            }
                        }
                    }
                }
                let t = chap.topics.get_mut(&topic).expect("topic exists");
                for row in &mut t.rows {
                    if let Row::Decision(d) = row
                        && d.number == n
                    {
                        d.closed = None;
                    }
                }
                meta.legacy.remove(&key(&ch, &topic));
                let mut batch = Batch::new();
                self.write_topic(&mut batch, &chap, &topic)?;
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
                self.emit(&cat(&[
                    b"Reopened decision ",
                    &label,
                    b" ",
                    n.to_string().as_bytes(),
                    b"\n",
                ]));
                self.git();
            }
            Target::Thread(raw) => {
                self.need_dir()?;
                let (ch, n) = self.parse_thread(b"reopen thread", raw, b"")?;
                let meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
                self.open_scope(&chap, &ch, None)?;
                let tid = self.thread_label(&ch, n);
                let Some(t) = chap.threads.get(&n) else {
                    return Err(self.no_thread(&ch, n));
                };
                self.open_scope(&chap, &ch, (!t.orphan).then_some(t.topic.as_slice()))?;
                if let Some((dch, dn)) = t.moved_to.clone() {
                    let raw_dest = cat(&[&dch, b".T", dn.to_string().as_bytes()]);
                    let dest = notebook_label(self.shared, &raw_dest);
                    return Err(deny(&[
                        &cat(&[&tid, b" was moved to ", &dest, b"."]),
                        &self.next(&cat(&[b"reopen thread ", &dest])),
                    ]));
                }
                if t.closed.is_none() {
                    return Err(self.already_open(&cat(&[b"thread ", &tid])));
                }
                if t.orphan {
                    let dest = self.label(&ch, b"TOPIC");
                    let topic_shown = notebook_label(self.shared, &t.topic);
                    return Err(deny(&[
                        &cat(&[
                            b"there is no topic ",
                            &topic_shown,
                            b" for thread ",
                            &tid,
                            b".",
                        ]),
                        &self.next(&cat(&[b"move thread ", &tid, b" ", &dest])),
                    ]));
                }
                let t = chap.threads.get_mut(&n).expect("thread exists");
                t.closed = None;
                let mut batch = Batch::new();
                self.stage_threads(&mut batch, &chap);
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
                self.emit(&cat(&[b"Reopened thread ", &tid, b"\n"]));
                self.git();
            }
        }
        Ok(())
    }

    pub(super) fn remove(&mut self, target: Target<'_>) -> R<()> {
        self.need_dir()?;
        let mut lines: Vec<Vec<u8>> = Vec::new();
        let mut fell = false;
        match target {
            Target::Chapter(name) => {
                self.chapter_name(name)?;
                if name == GENERAL {
                    return Err(deny(&[&cat(&[
                        b"chapter ",
                        &self.chapter_label(name),
                        b" cannot be removed.",
                    ])]));
                }
                self.need_chapter(name)?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(name);
                let (chap, mut checked) = self.load_chapter_for_remove(&cdir, name, &meta)?;
                meta.keep_thread_high(&chap);
                lines.push(cat(&[
                    b"Removed chapter ",
                    &self.chapter_label(name),
                    b".\n",
                ]));
                let mut labels: BTreeSet<Vec<u8>> = chap.topics.keys().cloned().collect();
                for t in chap.threads.values() {
                    labels.insert(t.topic.clone());
                }
                for label in labels {
                    if let Some(topic) = chap.topics.get(&label) {
                        lines.push(cat(&[b"Removed topic ", &self.label(name, &label), b".\n"]));
                        for row in &topic.rows {
                            if let Row::Decision(d) = row {
                                lines.push(cat(&[
                                    b"Removed decision ",
                                    &self.label(name, &label),
                                    b" ",
                                    d.number.to_string().as_bytes(),
                                    b".\n",
                                ]));
                                meta.chain.remove(&d.number);
                            }
                        }
                    }
                    for t in chap.threads.values().filter(|t| t.topic == label) {
                        lines.push(cat(&[
                            b"Removed thread ",
                            &self.thread_label(name, t.number),
                            b".\n",
                        ]));
                    }
                }
                let mut batch = Batch::new();
                for topic in chap.topics.keys() {
                    let path = self.topic_file(&chap, topic);
                    let file = checked.remove(&path).expect("note was read");
                    batch.remove_checked(path, file);
                }
                for slot in [b"about.md".as_slice(), b"index.md", b"open.md"] {
                    let path = join(&cdir, slot);
                    let file = checked.remove(&path).expect("note was read");
                    batch.remove_checked(path, file);
                }
                if chap.has_history {
                    let path = join(&cdir, b"history.md");
                    let file = checked.remove(&path).expect("note was read");
                    batch.remove_checked(path, file);
                }
                batch.prune(join(&cdir, b"topics"));
                batch.prune(cdir.clone());
                let prefix = format!("{}.", String::from_utf8_lossy(name));
                meta.legacy.retain(|k, _| !k.starts_with(prefix.as_str()));
                meta.retired
                    .insert(String::from_utf8_lossy(name).into_owned());
                if self.shared {
                    if channel::read_current(&self.root_path, &self.dir).as_deref() == Some(name) {
                        fell = true;
                    }
                } else {
                    let current = join(&self.dir, b"current.md");
                    if self.read_current(&current)? == name {
                        batch.write(current, model::current_bytes(GENERAL));
                        fell = true;
                    }
                }
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
                if self.shared && fell {
                    channel::write_current(&self.root_path, &self.dir, GENERAL)
                        .map_err(|error| deny(&[error.to_string().as_bytes()]))?;
                }
            }
            Target::Topic(raw) => {
                let (ch, name) = self.parse_topic(b"remove topic", raw, b"")?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let (mut chap, mut checked) = self.load_chapter_for_remove(&cdir, &ch, &meta)?;
                self.need_topic(&chap, &ch, &name, true)?;
                meta.keep_thread_high(&chap);
                let label = self.label(&ch, &name);
                lines.push(cat(&[b"Removed topic ", &label, b".\n"]));
                for row in &chap.topics[&name].rows {
                    if let Row::Decision(d) = row {
                        lines.push(cat(&[
                            b"Removed decision ",
                            &label,
                            b" ",
                            d.number.to_string().as_bytes(),
                            b".\n",
                        ]));
                        meta.chain.remove(&d.number);
                    }
                }
                let mut batch = Batch::new();
                let attached: Vec<u64> = chap.topic_threads(&name);
                for n in &attached {
                    lines.push(cat(&[
                        b"Removed thread ",
                        &self.thread_label(&ch, *n),
                        b".\n",
                    ]));
                    chap.threads.remove(n);
                }
                let path = self.topic_file(&chap, &name);
                let file = checked.remove(&path).expect("note was read");
                batch.remove_checked(path, file);
                chap.topics.remove(&name);
                meta.legacy.remove(&key(&ch, &name));
                self.stage_threads(&mut batch, &chap);
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
            }
            Target::Decision(raw, n) => {
                let (ch, topic) = self.parse_topic(
                    b"remove decision",
                    raw,
                    &cat(&[b" ", n.to_string().as_bytes()]),
                )?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
                self.need_topic(&chap, &ch, &topic, false)?;
                let label = self.label(&ch, &topic);
                let t = chap.topics.get_mut(&topic).expect("topic exists");
                let Some(pos) = t
                    .rows
                    .iter()
                    .position(|row| matches!(row, Row::Decision(d) if d.number == n))
                else {
                    return Err(self.no_decision(&label, n, 2));
                };
                t.rows.remove(pos);
                meta.chain.remove(&n);
                meta.legacy.remove(&key(&ch, &topic));
                lines.push(cat(&[
                    b"Removed decision ",
                    &label,
                    b" ",
                    n.to_string().as_bytes(),
                    b".\n",
                ]));
                let mut batch = Batch::new();
                self.write_topic(&mut batch, &chap, &topic)?;
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
            }
            Target::Thread(raw) => {
                let (ch, n) = self.parse_thread(b"remove thread", raw, b"")?;
                let mut meta = self.numbering()?;
                let cdir = self.chapter_dir(&ch);
                let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
                let Some(_) = chap.threads.get(&n) else {
                    return Err(self.no_thread(&ch, n));
                };
                meta.keep_thread_high(&chap);
                let tid = self.thread_label(&ch, n);
                chap.threads.remove(&n);
                lines.push(cat(&[b"Removed thread ", &tid, b".\n"]));
                let mut batch = Batch::new();
                self.stage_threads(&mut batch, &chap);
                self.stage_meta(&mut batch, &meta);
                self.commit(&batch)?;
            }
        }
        for line in &lines {
            self.emit(line);
        }
        if fell {
            self.emit(&cat(&[
                b"Current chapter is now ",
                &self.chapter_label(GENERAL),
                b"\n",
            ]));
        }
        self.emit(b"If these notes are kept in Git or another tool, older copies may still have this text.\n");
        if self.commits_on() {
            self.git();
        }
        Ok(())
    }

    fn relocate_chapter(
        &mut self,
        old: &[u8],
        new: &[u8],
        verb: &[u8],
        move_brainstorms: bool,
    ) -> R<()> {
        self.need_dir()?;
        self.chapter_name(old)?;
        self.chapter_name(new)?;
        let old_shown = self.chapter_label(old);
        let new_shown = self.chapter_label(new);
        if old == GENERAL {
            let action = if move_brainstorms {
                b"moved".as_slice()
            } else {
                b"renamed".as_slice()
            };
            return Err(deny(&[&cat(&[
                b"chapter ",
                &old_shown,
                b" cannot be ",
                action,
                b".",
            ])]));
        }
        self.need_chapter(old)?;
        if self.chapter_exists(new) {
            return Err(deny(&[&cat(&[
                b"chapter ",
                &new_shown,
                b" already exists.",
            ])]));
        }
        let mut meta = self.numbering()?;
        let mut chaps = self.load_all(&meta)?;
        let source = chaps
            .iter()
            .find(|chap| chap.name == old)
            .expect("chapter exists");
        meta.keep_thread_high(source);
        let source_numbers: BTreeSet<u64> = source.threads.keys().copied().collect();
        let new_key = String::from_utf8_lossy(new).into_owned();
        for chap in &chaps {
            for t in chap.threads.values() {
                if let Some((mch, n)) = &t.moved_to
                    && *mch == new
                {
                    meta.reserve_moved_target(&chap.name, t.number, new, *n);
                }
            }
        }
        for n in &source_numbers {
            let old_id = model::thread_id(old, *n);
            let new_id = model::thread_id(new, *n);
            let owner = meta.thread_ids[&old_id].clone();
            if meta
                .thread_ids
                .get(&new_id)
                .is_some_and(|used| *used != owner)
            {
                return Err(deny(&[&cat(&[
                    b"thread ",
                    &notebook_label(self.shared, new_id.as_bytes()),
                    b" was already used.",
                ])]));
            }
            meta.thread_ids.insert(new_id, owner);
        }
        let mut batch = Batch::new();
        if move_brainstorms {
            let bdir = join(&self.dir, b"brainstorm");
            let entries = self.brainstorm_files_at(&self.dir)?;
            let mut targets = BTreeSet::new();
            for entry in entries.into_iter().filter(|entry| entry.chapter == old) {
                let new_file = entry.renamed_file(new);
                let new_path = join(&bdir, &new_file);
                if exists(&new_path) || !targets.insert(new_file.clone()) {
                    return Err(deny(&[&cat(&[
                        b"brainstorm ",
                        &new_shown,
                        b".",
                        &entry.topic,
                        b" already exists.",
                    ])]));
                }
                batch.remove(join(&bdir, &entry.file));
                batch.write_new(new_path, entry.bytes_with_chapter(new));
            }
        }
        batch
            .moves
            .push((self.chapter_dir(old), self.chapter_dir(new)));
        for chap in &mut chaps {
            let mut touched = false;
            for t in chap.threads.values_mut() {
                if let Some((mch, n)) = &mut t.moved_to
                    && *mch == old
                    && source_numbers.contains(n)
                {
                    *mch = new.to_vec();
                    touched = true;
                }
            }
            if touched {
                if chap.name == old {
                    chap.dir = self.chapter_dir(new);
                }
                self.stage_threads(&mut batch, chap);
            }
        }
        let old_key = String::from_utf8_lossy(old).into_owned();
        let high = meta
            .thread_high
            .get(&new_key)
            .copied()
            .unwrap_or(0)
            .max(meta.thread_high.get(&old_key).copied().unwrap_or(0));
        if high > 0 {
            meta.thread_high.insert(new_key.clone(), high);
        }
        meta.retired.remove(&new_key);
        let prefix = format!("{old_key}.");
        let keys: Vec<String> = meta
            .legacy
            .keys()
            .filter(|k| k.starts_with(&prefix))
            .cloned()
            .collect();
        for k in keys {
            if let Some(v) = meta.legacy.remove(&k) {
                meta.legacy
                    .insert(format!("{new_key}.{}", &k[prefix.len()..]), v);
            }
        }
        let shared_current_update = if self.shared {
            channel::read_current(&self.root_path, &self.dir).as_deref() == Some(old)
        } else {
            let current = join(&self.dir, b"current.md");
            if self.read_current(&current)? == old {
                batch.write(current, model::current_bytes(new));
            }
            false
        };
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        if self.shared && shared_current_update {
            channel::write_current(&self.root_path, &self.dir, new)
                .map_err(|error| deny(&[error.to_string().as_bytes()]))?;
        }
        self.emit(&cat(&[
            verb,
            b" chapter ",
            &old_shown,
            b" to ",
            &new_shown,
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn rename_chapter(&mut self, old: &[u8], new: &[u8]) -> R<()> {
        self.relocate_chapter(old, new, b"Renamed", false)
    }

    pub(super) fn move_chapter(&mut self, old: &[u8], new: &[u8]) -> R<()> {
        self.relocate_chapter(old, new, b"Moved", true)
    }

    pub(super) fn rename_topic(&mut self, raw: &[u8], new: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, old) = self.parse_topic(b"rename topic", raw, &hint_arg(new, b"NEW"))?;
        self.topic_name(new)?;
        let mut meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.need_topic(&chap, &ch, &old, false)?;
        let old_label = self.label(&ch, &old);
        let new_label = self.label(&ch, new);
        if chap.topics.contains_key(new) {
            return Err(deny(&[&cat(&[b"topic ", &new_label, b" already exists."])]));
        }
        let mut topic = chap.topics.remove(&old).expect("topic exists");
        for t in chap.threads.values_mut() {
            if !t.orphan && t.topic == old {
                t.topic = new.to_vec();
            }
        }
        let mut batch = Batch::new();
        batch.remove(self.topic_file(&chap, &old));
        batch.write(
            cat(&[&cdir, b"/topics/", new, b".md"]),
            model::topic_bytes(new, &topic),
        );
        topic.legacy = false;
        chap.topics.insert(new.to_vec(), topic);
        meta.legacy.remove(&key(&ch, &old));
        self.stage_threads(&mut batch, &chap);
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[
            b"Renamed topic ",
            &old_label,
            b" to ",
            &new_label,
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn move_decision(&mut self, from: &[u8], n: u64, to: &[u8]) -> R<()> {
        self.need_dir()?;
        let (fch, ft) = self.parse_topic(
            b"move decision",
            from,
            &cat(&[
                b" ",
                n.to_string().as_bytes(),
                &if name_ok(to) {
                    cat(&[b" CHAPTER.", to])
                } else {
                    hint_arg(to, b"CHAPTER.TOPIC")
                },
            ]),
        )?;
        let (tch, tt) = self.parse_topic(
            &cat(&[
                b"move decision",
                &hint_arg(from, b"CHAPTER.TOPIC"),
                b" ",
                n.to_string().as_bytes(),
            ]),
            to,
            b"",
        )?;
        let mut meta = self.numbering()?;
        let flabel = self.label(&fch, &ft);
        let tlabel = self.label(&tch, &tt);
        if fch == tch && ft == tt {
            return Err(deny(&[&cat(&[
                b"decision ",
                &tlabel,
                b" ",
                n.to_string().as_bytes(),
                b" is already in ",
                &tlabel,
                b".",
            ])]));
        }
        let fdir = self.chapter_dir(&fch);
        let mut from_chap = self.load_chapter_at(&fdir, &fch, &meta)?;
        self.need_topic(&from_chap, &fch, &ft, true)?;
        if fch == tch {
            self.need_topic(&from_chap, &tch, &tt, true)?;
            self.open_scope(&from_chap, &fch, Some(&ft))?;
            self.open_scope(&from_chap, &tch, Some(&tt))?;
            let Some(pos) = from_chap.topics[&ft]
                .rows
                .iter()
                .position(|row| matches!(row, Row::Decision(d) if d.number == n))
            else {
                return Err(self.no_decision(&flabel, n, 2));
            };
            let row = from_chap.topics.get_mut(&ft).unwrap().rows.remove(pos);
            from_chap.topics.get_mut(&tt).unwrap().rows.push(row);
            meta.legacy.remove(&key(&fch, &ft));
            meta.legacy.remove(&key(&tch, &tt));
            let mut batch = Batch::new();
            self.write_topic(&mut batch, &from_chap, &ft)?;
            batch.write(
                self.topic_file(&from_chap, &tt),
                model::topic_bytes(&tt, &from_chap.topics[&tt]),
            );
            self.stage_meta(&mut batch, &meta);
            self.commit(&batch)?;
        } else {
            let tdir = self.chapter_dir(&tch);
            let mut to_chap = self.load_chapter_at(&tdir, &tch, &meta)?;
            self.need_topic(&to_chap, &tch, &tt, true)?;
            self.open_scope(&from_chap, &fch, Some(&ft))?;
            self.open_scope(&to_chap, &tch, Some(&tt))?;
            let Some(pos) = from_chap.topics[&ft]
                .rows
                .iter()
                .position(|row| matches!(row, Row::Decision(d) if d.number == n))
            else {
                return Err(self.no_decision(&flabel, n, 2));
            };
            let row = from_chap.topics.get_mut(&ft).unwrap().rows.remove(pos);
            to_chap.topics.get_mut(&tt).unwrap().rows.push(row);
            meta.legacy.remove(&key(&fch, &ft));
            meta.legacy.remove(&key(&tch, &tt));
            let mut batch = Batch::new();
            self.write_topic(&mut batch, &from_chap, &ft)?;
            batch.write(
                self.topic_file(&to_chap, &tt),
                model::topic_bytes(&tt, &to_chap.topics[&tt]),
            );
            batch.write(
                join(&to_chap.dir, b"index.md"),
                model::index_bytes(&to_chap),
            );
            self.stage_meta(&mut batch, &meta);
            self.commit(&batch)?;
        }
        self.emit(&cat(&[
            b"Moved decision ",
            &flabel,
            b" ",
            n.to_string().as_bytes(),
            b" to ",
            &tlabel,
            b" ",
            n.to_string().as_bytes(),
            b"\n",
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn move_thread(&mut self, raw: &[u8], topic: &[u8]) -> R<()> {
        self.need_dir()?;
        let (ch, n) = self.parse_thread(
            b"move thread",
            raw,
            &if name_ok(topic) {
                cat(&[b" CHAPTER.", topic])
            } else {
                hint_arg(topic, b"CHAPTER.TOPIC")
            },
        )?;
        let meta = self.numbering()?;
        let cdir = self.chapter_dir(&ch);
        let mut chap = self.load_chapter_at(&cdir, &ch, &meta)?;
        self.open_scope(&chap, &ch, None)?;
        let tid = self.thread_label(&ch, n);
        let Some(t) = chap.threads.get(&n) else {
            return Err(self.no_thread(&ch, n));
        };
        self.open_scope(&chap, &ch, (!t.orphan).then_some(t.topic.as_slice()))?;
        if let Some((dch, dn)) = t.moved_to.clone() {
            let raw_dest = cat(&[&dch, b".T", dn.to_string().as_bytes()]);
            let dest = notebook_label(self.shared, &raw_dest);
            let next_topic = if split_dot(topic)
                .is_some_and(|(chapter, name)| chapter == dch && name_ok(name))
            {
                notebook_label(self.shared, topic)
            } else {
                notebook_label(self.shared, &cat(&[&dch, b".TOPIC"]))
            };
            return Err(deny(&[
                &cat(&[&tid, b" was moved to ", &dest, b"."]),
                &self.next(&cat(&[b"move thread ", &dest, b" ", &next_topic])),
            ]));
        }
        let tname = match split_dot(topic) {
            Some((tch, name)) => {
                if !name_ok(tch) {
                    return Err(self.bad_name(b"chapter", tch));
                }
                if !name_ok(name) {
                    return Err(self.bad_name(b"topic", name));
                }
                if tch != ch {
                    return Err(deny(&[&cat(&[
                        b"the new topic for ",
                        &tid,
                        b" must be in chapter ",
                        &self.chapter_label(&ch),
                        b".",
                    ])]));
                }
                name.to_vec()
            }
            None => {
                if !name_ok(topic) {
                    return Err(self.bad_name(b"topic", topic));
                }
                if self.shared {
                    let cur = self.shared_current();
                    if cur != ch {
                        return Err(deny(&[&cat(&[
                            b"the new topic for ",
                            &tid,
                            b" must be in chapter ",
                            &self.chapter_label(&ch),
                            b".",
                        ])]));
                    }
                    topic.to_vec()
                } else if self.has_chapters {
                    return Err(deny(&[
                        &cat(&[
                            b"these notes have chapters; name the chapter for topic ",
                            topic,
                            b".",
                        ]),
                        &self.next(&cat(&[b"move thread ", &tid, b" ", &ch, b".", topic])),
                    ]));
                } else {
                    topic.to_vec()
                }
            }
        };
        let label = self.label(&ch, &tname);
        if !t.orphan && t.topic == tname {
            return Err(deny(&[&cat(&[
                b"thread ",
                &tid,
                b" is already in ",
                &label,
                b".",
            ])]));
        }
        self.need_topic(&chap, &ch, &tname, true)?;
        self.open_scope(&chap, &ch, Some(&tname))?;
        let t = chap.threads.get_mut(&n).expect("thread exists");
        t.topic = tname.clone();
        t.orphan = false;
        let mut batch = Batch::new();
        self.stage_threads(&mut batch, &chap);
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[b"Moved thread ", &tid, b" to ", &label, b"\n"]));
        self.git();
        Ok(())
    }

    pub(super) fn move_topic(&mut self, raw: &[u8], to: &[u8]) -> R<()> {
        self.need_dir()?;
        self.text(raw, b"NAME")?;
        let Some((from, topic)) = split_dot(raw) else {
            return Err(deny(&[
                b"name the source chapter and topic as FROM.TOPIC.",
                &self.next(&if name_ok(raw) {
                    cat(&[b"move CHAPTER.", raw, &hint_arg(to, b"TO")])
                } else {
                    b"move FROM.TOPIC TO".to_vec()
                }),
            ]));
        };
        let (from, topic) = (from.to_vec(), topic.to_vec());
        if !name_ok(&from) {
            return Err(self.bad_name(b"chapter", &from));
        }
        if !name_ok(&topic) {
            return Err(self.bad_name(b"topic", &topic));
        }
        self.chapter_name(to)?;
        self.need_chapter(&from)?;
        self.need_chapter(to)?;
        if from == to {
            return Err(deny(&[&cat(&[
                b"topic ",
                &notebook_label(self.shared, &topic),
                b" is already in chapter ",
                &self.chapter_label(&from),
                b".",
            ])]));
        }
        let mut meta = self.numbering()?;
        let (from_dir, to_dir) = (self.chapter_dir(&from), self.chapter_dir(to));
        let mut source = self.load_chapter_at(&from_dir, &from, &meta)?;
        let mut dest = self.load_chapter_at(&to_dir, to, &meta)?;
        self.need_topic(&source, &from, &topic, true)?;
        self.open_scope(&source, &from, None)?;
        self.open_scope(&dest, to, None)?;
        let dest_file = cat(&[&to_dir, b"/topics/", &topic, b".md"]);
        if exists(&dest_file) {
            return Err(deny(&[&cat(&[
                b"topic ",
                &notebook_label(self.shared, &topic),
                b" already exists in chapter ",
                &self.chapter_label(to),
                b".",
            ])]));
        }
        let key_old = key(&from, &topic);
        let key_new = key(to, &topic);
        if let Some(ids) = meta.legacy.remove(&key_old) {
            meta.legacy.insert(key_new, ids);
        }
        let day = today();
        let mut log = Vec::new();
        let to_key = String::from_utf8_lossy(to).into_owned();
        meta.keep_thread_high(&source);
        meta.keep_thread_high(&dest);
        self.reserve_moved_links(to, &mut meta)?;
        for t in source.threads.values_mut() {
            if t.orphan || t.topic != topic {
                continue;
            }
            t.orphan = true;
            if t.closed.is_some() {
                continue;
            }
            let high = meta.thread_high.entry(to_key.clone()).or_insert(0);
            let n = high
                .checked_add(1)
                .ok_or_else(|| self.notes_read_failed(&to_dir))?;
            *high = n;
            dest.threads.insert(
                n,
                Thread {
                    number: n,
                    date: t.date.clone(),
                    topic: topic.clone(),
                    text: t.text.clone(),
                    closed: None,
                    result: None,
                    moved_to: None,
                    orphan: false,
                },
            );
            let src_id = model::thread_id(&from, t.number);
            let owner = meta.thread_ids.get(&src_id).cloned().unwrap_or(src_id);
            meta.thread_ids.insert(model::thread_id(to, n), owner);
            t.closed = Some(day.clone());
            t.moved_to = Some((to.to_vec(), n));
            log.extend_from_slice(&cat(&[
                b"Moved thread ",
                &self.thread_label(&from, t.number),
                b" to ",
                &self.thread_label(to, n),
                b"\n",
            ]));
        }
        let mut batch = Batch::new();
        self.need_topics_dir(&mut batch, &to_dir)?;
        let moved = source.topics.remove(&topic).expect("topic exists");
        dest.topics.insert(topic.clone(), moved);
        batch
            .moves
            .push((cat(&[&from_dir, b"/topics/", &topic, b".md"]), dest_file));
        self.stage_threads(&mut batch, &source);
        self.stage_threads(&mut batch, &dest);
        self.stage_meta(&mut batch, &meta);
        if let Err(failed) = batch.commit(self.scope.as_ref().expect("notes scope"), None) {
            return Err(match failed {
                Failed::At(_) => deny(&[&cat(&[
                    b"cannot move topic ",
                    &from,
                    b".",
                    &topic,
                    b"; the notes did not change.",
                ])]),
                failed => self.write_failed(failed),
            });
        }
        let from_full = notebook_label(self.shared, &cat(&[&from, b".", &topic]));
        let to_full = notebook_label(self.shared, &cat(&[to, b".", &topic]));
        self.emit(&cat(&[
            b"Moved topic ",
            &from_full,
            b" to ",
            &to_full,
            b"\n",
            &log,
        ]));
        self.git();
        Ok(())
    }

    pub(super) fn move_cross_topic(
        &mut self,
        source_raw: &[u8],
        destination: &[u8],
        source_shared: bool,
        destination_shared: bool,
    ) -> R<()> {
        let Some((source_chapter, topic)) = split_dot(source_raw) else {
            return Err(deny(&[
                b"name the source chapter and topic as FROM.TOPIC.",
                USAGE,
            ]));
        };
        self.chapter_name(source_chapter)?;
        self.topic_name(topic)?;
        self.chapter_name(destination)?;
        let project_dir = self.dir.clone();
        let shared_dir = self.shared_setting()?;
        let (source_dir, destination_dir) = if source_shared {
            (shared_dir.clone(), project_dir.clone())
        } else {
            (project_dir.clone(), shared_dir.clone())
        };
        let (first_dir, second_dir, source_first) = if source_dir <= destination_dir {
            (&source_dir, &destination_dir, true)
        } else {
            (&destination_dir, &source_dir, false)
        };
        let first_scope = Scope::notes(first_dir, None).map_err(super::lock_failed)?;
        first_scope
            .recover_notes(None)
            .map_err(super::recovery_failed)?;
        let second_scope = Scope::notes(second_dir, None).map_err(super::lock_failed)?;
        second_scope
            .recover_notes(None)
            .map_err(super::recovery_failed)?;
        let _ = destination_shared;
        self.check_pause(&project_dir)?;
        let (source_meta_old, mut source_chaps) = load_notebook_all(&source_dir)?;
        let (destination_meta_old, mut destination_chaps) = load_notebook_all(&destination_dir)?;
        let mut source_meta = source_meta_old.clone();
        let mut destination_meta = destination_meta_old.clone();
        let source_label_ch = notebook_label(source_shared, source_chapter);
        let dest_label_ch = notebook_label(destination_shared, destination);
        let source_full = notebook_label(source_shared, &cat(&[source_chapter, b".", topic]));
        let dest_full = notebook_label(destination_shared, &cat(&[destination, b".", topic]));
        let Some(src_idx) = source_chaps
            .iter()
            .position(|chap| chap.name == source_chapter)
        else {
            return Err(deny(&[&cat(&[
                b"there is no chapter ",
                &source_label_ch,
                b".",
            ])]));
        };
        let Some(dst_idx) = destination_chaps
            .iter()
            .position(|chap| chap.name == destination)
        else {
            return Err(deny(&[&cat(&[
                b"there is no chapter ",
                &dest_label_ch,
                b".",
            ])]));
        };
        if source_chaps[src_idx].closed.is_some() {
            return Err(deny(&[&cat(&[
                b"chapter ",
                &source_label_ch,
                b" is closed.",
            ])]));
        }
        if destination_chaps[dst_idx].closed.is_some() {
            return Err(deny(&[&cat(&[
                b"chapter ",
                &dest_label_ch,
                b" is closed.",
            ])]));
        }
        if destination_chaps[dst_idx].topics.contains_key(topic) {
            return Err(deny(&[&cat(&[b"topic ", &dest_full, b" already exists."])]));
        }
        if !source_chaps[src_idx].topics.contains_key(topic) {
            return Err(deny(&[&cat(&[b"there is no topic ", &source_full, b"."])]));
        }
        let moved_numbers = source_chaps[src_idx].topics[topic]
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Decision(decision) => Some(decision.number),
                Row::Line(_) => None,
            })
            .collect::<BTreeSet<_>>();
        let existing_numbers = existing_decisions(&source_chaps);
        check_decision_chains(
            &source_meta,
            &source_chaps,
            &existing_numbers,
            source_chapter,
            Some(topic),
            &moved_numbers,
        )?;
        let moved_thread_numbers = source_chaps[src_idx]
            .threads
            .values()
            .filter(|thread| !thread.orphan && thread.topic == topic)
            .map(|thread| thread.number)
            .collect::<BTreeSet<_>>();
        for thread in source_chaps[src_idx].threads.values() {
            if !thread.orphan
                && thread.topic == topic
                && (thread.closed.is_none() || thread.moved_to.is_some())
            {
                return Err(deny(&[
                    b"cannot move: a thread would link project notes and shared notes.",
                ]));
            }
        }
        for chap in &source_chaps {
            for thread in chap.threads.values() {
                if let Some((dch, dn)) = &thread.moved_to
                    && dch == source_chapter
                    && moved_thread_numbers.contains(dn)
                {
                    return Err(deny(&[
                        b"cannot move: a thread would link project notes and shared notes.",
                    ]));
                }
            }
        }
        let mut decision_map = BTreeMap::new();
        for number in &moved_numbers {
            destination_meta.decision_high = destination_meta
                .decision_high
                .checked_add(1)
                .ok_or_else(|| self.notes_read_failed(&destination_dir))?;
            decision_map.insert(*number, destination_meta.decision_high);
        }
        let mut moved = source_chaps[src_idx]
            .topics
            .remove(topic)
            .expect("topic exists");
        moved.legacy = false;
        for row in &mut moved.rows {
            if let Row::Decision(decision) = row {
                decision.number = decision_map[&decision.number];
                decision.replaced_by = decision
                    .replaced_by
                    .and_then(|number| decision_map.get(&number).copied());
            }
        }
        move_decision_chains(
            &mut source_meta,
            &mut destination_meta,
            &existing_numbers,
            &decision_map,
        );
        source_meta.legacy.remove(&key(source_chapter, topic));
        source_meta.keep_thread_high(&source_chaps[src_idx]);
        destination_meta.keep_thread_high(&destination_chaps[dst_idx]);
        reserve_moved_links_in(&destination_chaps, destination, &mut destination_meta);
        let dest_key = String::from_utf8_lossy(destination).into_owned();
        let mut thread_id_map = BTreeMap::new();
        let mut moved_threads = Vec::new();
        for number in &moved_thread_numbers {
            let thread = source_chaps[src_idx]
                .threads
                .remove(number)
                .expect("thread exists");
            let high = destination_meta
                .thread_high
                .entry(dest_key.clone())
                .or_insert(0);
            let new_number = high
                .checked_add(1)
                .ok_or_else(|| self.notes_read_failed(&destination_dir))?;
            *high = new_number;
            let old_id = model::thread_id(source_chapter, *number);
            let new_id = model::thread_id(destination, new_number);
            thread_id_map.insert(old_id.clone(), new_id.clone());
            moved_threads.push((old_id, new_id, new_number, thread));
        }
        let mut thread_log = Vec::new();
        for (old_id, new_id, new_number, mut thread) in moved_threads {
            let old_owner = source_meta
                .thread_ids
                .remove(&old_id)
                .unwrap_or_else(|| old_id.clone());
            let new_owner = thread_id_map.get(&old_owner).cloned().unwrap_or(new_id);
            destination_meta
                .thread_ids
                .insert(model::thread_id(destination, new_number), new_owner);
            let old_n = thread.number;
            thread.number = new_number;
            destination_chaps[dst_idx]
                .threads
                .insert(new_number, thread);
            let old_label = notebook_label(
                source_shared,
                &cat(&[source_chapter, b".T", old_n.to_string().as_bytes()]),
            );
            let new_label = notebook_label(
                destination_shared,
                &cat(&[destination, b".T", new_number.to_string().as_bytes()]),
            );
            thread_log.extend_from_slice(&cat(&[
                b"Moved thread ",
                &old_label,
                b" to ",
                &new_label,
                b"\n",
            ]));
        }
        let source_cdir = source_chaps[src_idx].dir.clone();
        let dest_cdir = destination_chaps[dst_idx].dir.clone();
        let source_topic = cat(&[&source_cdir, b"/topics/", topic, b".md"]);
        let dest_topic = cat(&[&dest_cdir, b"/topics/", topic, b".md"]);
        let mut source_batch = Batch::new();
        source_batch.remove(source_topic);
        stage_threads_at(&mut source_batch, &source_chaps[src_idx]);
        stage_meta_at(
            &mut source_batch,
            &source_dir,
            &source_meta_old,
            &source_meta,
        );
        let mut destination_batch = Batch::new();
        let dest_topics = cat(&[&dest_cdir, b"/topics"]);
        destination_batch.mkdir_p(
            &dest_topics,
            vec![cat(&[b"cannot make ", &self.show(&dest_topics), b"."])],
        )?;
        destination_batch.write_new(dest_topic, model::topic_bytes(topic, &moved));
        destination_chaps[dst_idx]
            .topics
            .insert(topic.to_vec(), moved);
        stage_threads_at(&mut destination_batch, &destination_chaps[dst_idx]);
        stage_meta_at(
            &mut destination_batch,
            &destination_dir,
            &destination_meta_old,
            &destination_meta,
        );
        let commit_result = if source_first {
            Batch::commit_pair(
                &source_batch,
                &first_scope,
                &destination_batch,
                &second_scope,
            )
        } else {
            Batch::commit_pair(
                &destination_batch,
                &first_scope,
                &source_batch,
                &second_scope,
            )
        };
        commit_result.map_err(|failed| self.write_failed(failed))?;
        drop(second_scope);
        drop(first_scope);
        self.emit(&cat(&[
            b"Moved topic ",
            &source_full,
            b" to ",
            &dest_full,
            b"\n",
            &thread_log,
        ]));
        self.dir = project_dir;
        self.shared = false;
        self.git();
        Ok(())
    }

    pub(super) fn move_cross_chapter(
        &mut self,
        source_chapter: &[u8],
        destination: &[u8],
        source_shared: bool,
        destination_shared: bool,
    ) -> R<()> {
        self.chapter_name(source_chapter)?;
        self.chapter_name(destination)?;
        let source_label = notebook_label(source_shared, source_chapter);
        let dest_label = notebook_label(destination_shared, destination);
        if source_chapter == GENERAL {
            return Err(deny(&[&cat(&[
                b"chapter ",
                &source_label,
                b" cannot be moved.",
            ])]));
        }
        let project_dir = self.dir.clone();
        let shared_dir = self.shared_setting()?;
        let (source_dir, destination_dir) = if source_shared {
            (shared_dir.clone(), project_dir.clone())
        } else {
            (project_dir.clone(), shared_dir.clone())
        };
        let (first_dir, second_dir, source_first) = if source_dir <= destination_dir {
            (&source_dir, &destination_dir, true)
        } else {
            (&destination_dir, &source_dir, false)
        };
        let first_scope = Scope::notes(first_dir, None).map_err(super::lock_failed)?;
        first_scope
            .recover_notes(None)
            .map_err(super::recovery_failed)?;
        let second_scope = Scope::notes(second_dir, None).map_err(super::lock_failed)?;
        second_scope
            .recover_notes(None)
            .map_err(super::recovery_failed)?;
        let _ = destination_shared;
        self.check_pause(&project_dir)?;
        let (source_meta_old, mut source_chaps) = load_notebook_all(&source_dir)?;
        let (destination_meta_old, destination_chaps) = load_notebook_all(&destination_dir)?;
        let mut source_meta = source_meta_old.clone();
        let mut destination_meta = destination_meta_old.clone();
        let Some(src_idx) = source_chaps
            .iter()
            .position(|chap| chap.name == source_chapter)
        else {
            return Err(deny(&[&cat(&[
                b"there is no chapter ",
                &source_label,
                b".",
            ])]));
        };
        let dest_cdir = notebook_chapter_dir(&destination_dir, destination);
        if destination == GENERAL
            || destination_chaps
                .iter()
                .any(|chap| chap.name == destination)
            || exists(&dest_cdir)
        {
            return Err(deny(&[&cat(&[
                b"chapter ",
                &dest_label,
                b" already exists.",
            ])]));
        }
        let moved_numbers = source_chaps[src_idx]
            .topics
            .values()
            .flat_map(|topic| topic.rows.iter())
            .filter_map(|row| match row {
                Row::Decision(decision) => Some(decision.number),
                Row::Line(_) => None,
            })
            .collect::<BTreeSet<_>>();
        let existing_numbers = existing_decisions(&source_chaps);
        check_decision_chains(
            &source_meta,
            &source_chaps,
            &existing_numbers,
            source_chapter,
            None,
            &moved_numbers,
        )?;
        let moved_thread_numbers = source_chaps[src_idx]
            .threads
            .keys()
            .copied()
            .collect::<BTreeSet<_>>();
        for thread in source_chaps[src_idx].threads.values() {
            if let Some((dch, dn)) = &thread.moved_to
                && !(dch == source_chapter && moved_thread_numbers.contains(dn))
            {
                return Err(deny(&[
                    b"cannot move: a thread would link project notes and shared notes.",
                ]));
            }
        }
        for (idx, chap) in source_chaps.iter().enumerate() {
            if idx == src_idx {
                continue;
            }
            for thread in chap.threads.values() {
                if let Some((dch, dn)) = &thread.moved_to
                    && dch == source_chapter
                    && moved_thread_numbers.contains(dn)
                {
                    return Err(deny(&[
                        b"cannot move: a thread would link project notes and shared notes.",
                    ]));
                }
            }
        }
        let source_brainstorms = self
            .brainstorm_files_at(&source_dir)?
            .into_iter()
            .filter(|entry| entry.chapter == source_chapter)
            .collect::<Vec<_>>();
        let dest_bdir = join(&destination_dir, b"brainstorm");
        let mut brainstorm_targets = BTreeSet::new();
        for entry in &source_brainstorms {
            let new_file = entry.renamed_file(destination);
            let new_path = join(&dest_bdir, &new_file);
            if exists(&new_path) || !brainstorm_targets.insert(new_file) {
                return Err(deny(&[&cat(&[
                    b"brainstorm ",
                    &dest_label,
                    b".",
                    &entry.topic,
                    b" already exists.",
                ])]));
            }
        }
        let mut decision_map = BTreeMap::new();
        for number in &moved_numbers {
            destination_meta.decision_high = destination_meta
                .decision_high
                .checked_add(1)
                .ok_or_else(|| self.notes_read_failed(&destination_dir))?;
            decision_map.insert(*number, destination_meta.decision_high);
        }
        let mut source_chap = source_chaps.remove(src_idx);
        source_meta.keep_thread_high(&source_chap);
        for topic in source_chap.topics.values_mut() {
            topic.legacy = false;
            for row in &mut topic.rows {
                if let Row::Decision(decision) = row {
                    decision.number = decision_map[&decision.number];
                    decision.replaced_by = decision
                        .replaced_by
                        .and_then(|number| decision_map.get(&number).copied());
                }
            }
        }
        move_decision_chains(
            &mut source_meta,
            &mut destination_meta,
            &existing_numbers,
            &decision_map,
        );
        let src_prefix = format!("{}.", String::from_utf8_lossy(source_chapter));
        source_meta
            .legacy
            .retain(|k, _| !k.starts_with(src_prefix.as_str()));
        source_meta
            .retired
            .insert(String::from_utf8_lossy(source_chapter).into_owned());
        reserve_moved_links_in(&destination_chaps, destination, &mut destination_meta);
        let dest_key = String::from_utf8_lossy(destination).into_owned();
        destination_meta.retired.remove(&dest_key);
        let mut thread_map = BTreeMap::new();
        let mut thread_id_map = BTreeMap::new();
        for old_n in &moved_thread_numbers {
            let high = destination_meta
                .thread_high
                .entry(dest_key.clone())
                .or_insert(0);
            let new_n = high
                .checked_add(1)
                .ok_or_else(|| self.notes_read_failed(&destination_dir))?;
            *high = new_n;
            thread_map.insert(*old_n, new_n);
            thread_id_map.insert(
                model::thread_id(source_chapter, *old_n),
                model::thread_id(destination, new_n),
            );
        }
        let mut dest_threads = BTreeMap::new();
        for (old_n, mut thread) in source_chap.threads.clone() {
            let new_n = thread_map[&old_n];
            let old_id = model::thread_id(source_chapter, old_n);
            let new_id = model::thread_id(destination, new_n);
            let old_owner = source_meta
                .thread_ids
                .remove(&old_id)
                .unwrap_or_else(|| old_id.clone());
            let new_owner = thread_id_map
                .get(&old_owner)
                .cloned()
                .unwrap_or_else(|| new_id.clone());
            destination_meta.thread_ids.insert(new_id, new_owner);
            thread.number = new_n;
            if let Some((dch, dn)) = &mut thread.moved_to {
                *dch = destination.to_vec();
                *dn = thread_map[dn];
            }
            dest_threads.insert(new_n, thread);
        }
        let dest_chap = Chapter {
            dir: dest_cdir.clone(),
            name: destination.to_vec(),
            about: source_chap.about.clone(),
            closed: source_chap.closed.clone(),
            topics: source_chap.topics.clone(),
            threads: dest_threads,
            has_history: source_chap.has_history,
        };
        let mut source_batch = Batch::new();
        for topic in source_chap.topics.keys() {
            source_batch.remove(cat(&[&source_chap.dir, b"/topics/", topic, b".md"]));
        }
        for slot in [b"about.md".as_slice(), b"index.md", b"open.md"] {
            source_batch.remove(join(&source_chap.dir, slot));
        }
        if source_chap.has_history {
            source_batch.remove(join(&source_chap.dir, b"history.md"));
        }
        let source_bdir = join(&source_dir, b"brainstorm");
        for entry in &source_brainstorms {
            source_batch.remove(join(&source_bdir, &entry.file));
        }
        source_batch.prune(join(&source_chap.dir, b"topics"));
        source_batch.prune(source_chap.dir.clone());
        let mut fell = false;
        if source_shared {
            if channel::read_current(&self.root_path, &source_dir).as_deref()
                == Some(source_chapter)
            {
                fell = true;
            }
        } else if read_current_at(&source_dir).as_deref() == Some(source_chapter) {
            source_batch.write(
                join(&source_dir, b"current.md"),
                model::current_bytes(GENERAL),
            );
            fell = true;
        }
        stage_meta_at(
            &mut source_batch,
            &source_dir,
            &source_meta_old,
            &source_meta,
        );
        let mut destination_batch = Batch::new();
        let dest_topics = join(&dest_cdir, b"topics");
        destination_batch.mkdir_p(
            &dest_topics,
            vec![cat(&[b"cannot make ", &self.show(&dest_topics), b"."])],
        )?;
        destination_batch.write_new(
            join(&dest_cdir, b"about.md"),
            model::about_bytes(&dest_chap.about, dest_chap.closed.as_ref()),
        );
        destination_batch.write_new(join(&dest_cdir, b"open.md"), model::open_bytes(&dest_chap));
        if !dest_chap.closed_threads().is_empty() {
            destination_batch.write_new(
                join(&dest_cdir, b"history.md"),
                model::history_bytes(&dest_chap),
            );
        }
        for (name, topic) in &dest_chap.topics {
            destination_batch.write_new(
                cat(&[&dest_cdir, b"/topics/", name, b".md"]),
                model::topic_bytes(name, topic),
            );
        }
        destination_batch.write_new(
            join(&dest_cdir, b"index.md"),
            model::index_bytes(&dest_chap),
        );
        if !source_brainstorms.is_empty() {
            destination_batch.mkdir_p(
                &dest_bdir,
                vec![cat(&[b"cannot make ", &self.show(&dest_bdir), b"."])],
            )?;
            for entry in &source_brainstorms {
                let new_file = entry.renamed_file(destination);
                destination_batch.write_new(
                    join(&dest_bdir, &new_file),
                    entry.bytes_with_chapter(destination),
                );
            }
        }
        stage_meta_at(
            &mut destination_batch,
            &destination_dir,
            &destination_meta_old,
            &destination_meta,
        );
        let commit_result = if source_first {
            Batch::commit_pair(
                &source_batch,
                &first_scope,
                &destination_batch,
                &second_scope,
            )
        } else {
            Batch::commit_pair(
                &destination_batch,
                &first_scope,
                &source_batch,
                &second_scope,
            )
        };
        commit_result.map_err(|failed| self.write_failed(failed))?;
        drop(second_scope);
        drop(first_scope);
        if source_shared && fell {
            channel::write_current(&self.root_path, &source_dir, GENERAL)
                .map_err(|error| deny(&[error.to_string().as_bytes()]))?;
        }
        self.emit(&cat(&[
            b"Moved chapter ",
            &source_label,
            b" to ",
            &dest_label,
            b"\n",
        ]));
        if fell {
            self.emit(&cat(&[
                b"Current chapter is now ",
                &notebook_label(source_shared, GENERAL),
                b"\n",
            ]));
        }
        self.dir = project_dir;
        self.shared = false;
        self.git();
        Ok(())
    }

    pub(super) fn pause(&mut self) -> R<()> {
        self.need_dir()?;
        let mut meta = self.numbering()?;
        if let Some(since) = &meta.pause {
            self.emit(&cat(&[
                b"Notes are already paused since ",
                since.as_bytes(),
                b"\n",
            ]));
            return Ok(());
        }
        meta.pause = Some(billet::clock::now_iso());
        let since = meta.pause.clone().unwrap();
        let mut batch = Batch::new();
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(&cat(&[b"Notes paused since ", since.as_bytes(), b"\n"]));
        self.git();
        Ok(())
    }

    pub(super) fn resume(&mut self) -> R<()> {
        self.need_dir()?;
        let mut meta = self.numbering()?;
        if meta.pause.is_none() {
            self.emit(b"Notes are not paused\n");
            return Ok(());
        }
        meta.pause = None;
        let mut batch = Batch::new();
        self.stage_meta(&mut batch, &meta);
        self.commit(&batch)?;
        self.emit(b"Notes resumed\n");
        self.git();
        Ok(())
    }
}

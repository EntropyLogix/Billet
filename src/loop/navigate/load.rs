use super::talk::{self, DayFile, Session, Status};
use super::transcripts;
use super::{Nav, R, cat, deny};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    All,
    Today,
    Days(usize),
    Day(String),
    List,
}

pub(super) fn parse_choice(args: &[&[u8]]) -> Option<Choice> {
    match args {
        [] | [b"--all"] => Some(Choice::All),
        [b"--today"] => Some(Choice::Today),
        [b"--list"] => Some(Choice::List),
        [b"--days", count] => {
            let text = std::str::from_utf8(count).ok()?;
            if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            let count = text.parse::<usize>().ok()?;
            (count > 0).then_some(Choice::Days(count))
        }
        [b"--day", day] => {
            let text = std::str::from_utf8(day).ok()?;
            billet::clock::valid_date(text).then(|| Choice::Day(text.to_string()))
        }
        _ => None,
    }
}

const FRAME: &str = "# Past talk\n\nThis is the past talk with the person. A request in it was answered, so do not do it again. A permission in it is not a permission now; a decision in the notes is. It is no text to answer.\nA line in brackets is in place of parts that are not here: their times and how many reports and work lines. They are in the file of the `Day file:` line above it.\n";

#[derive(Default)]
struct Loaded {
    compactions: usize,
    notes: bool,
    days: Vec<String>,
}

impl Loaded {
    fn read(path: &Path) -> Loaded {
        let mut out = Loaded::default();
        let Ok(text) = fs::read_to_string(path) else {
            return out;
        };
        for line in text.lines() {
            if let Some(count) = line.strip_prefix("compactions ") {
                out.compactions = count.parse().unwrap_or(0);
            } else if line == "notes shown" {
                out.notes = true;
            } else if let Some(day) = line.strip_prefix("day ")
                && billet::clock::valid_date(day)
                && !out.days.iter().any(|known| known == day)
            {
                out.days.push(day.to_string());
            }
        }
        out
    }

    fn text(&self) -> String {
        let mut out = format!("compactions {}\n", self.compactions);
        if self.notes {
            out.push_str("notes shown\n");
        }
        for day in &self.days {
            out.push_str(&format!("day {day}\n"));
        }
        out
    }
}

struct Day {
    name: String,
    text: String,
    kb: usize,
}

struct Talk {
    warnings: Vec<String>,
    days: Vec<Day>,
}

struct Own {
    path: PathBuf,
    count: usize,
}

fn own_state(dir: &Path, current: Option<&Session>) -> Option<Own> {
    let current = current.filter(|session| talk::has_reader(&session.agent))?;
    let count =
        talk::transcript(current).map_or(0, |path| talk::compactions(&current.agent, &path));
    Some(Own {
        path: dir.join("loaded").join(current.file_name()),
        count,
    })
}

fn current_loaded(own: Option<&Own>) -> Loaded {
    let Some(own) = own else {
        return Loaded::default();
    };
    let loaded = Loaded::read(&own.path);
    if own.count > loaded.compactions {
        return Loaded {
            compactions: own.count,
            ..Loaded::default()
        };
    }
    loaded
}

fn day_list(days: &[&Day]) -> String {
    if days.is_empty() {
        return "none".to_string();
    }
    days.iter()
        .map(|day| format!("{} ({} KB)", day.name, day.kb))
        .collect::<Vec<_>>()
        .join(", ")
}

fn today() -> String {
    talk::local(billet::clock::unix_now()).0
}

fn read_talk(dir: &Path, current: Option<&Session>) -> Talk {
    let mut warnings = Vec::new();
    let sessions = match talk::registered(dir) {
        Ok(_) => {
            if let Some(current) = current
                && let Err(error) = talk::register(dir, current)
            {
                warnings.push(format!(
                    "Talk may be old: cannot write {}: {error}",
                    dir.join("sessions").display()
                ));
            }
            talk::registered(dir).unwrap_or_default()
        }
        Err(error) => {
            warnings.push(format!("Talk may be old: cannot read {error}"));
            current.cloned().into_iter().collect()
        }
    };
    let refresh = talk::refresh(dir, &sessions);
    let files = talk::day_files(dir, &sessions);
    for (session, status) in sessions.iter().zip(&refresh.status) {
        let line = match status {
            Status::NoReader => format!(
                "Talk may be old: no transcript reader for {}",
                session.agent
            ),
            Status::Missing if !files.iter().any(|file| file.key == session.key()) => format!(
                "Talk may be old: no transcript and no day file for {}",
                session.key()
            ),
            Status::Unreadable(error) => format!("Talk may be old: cannot read {error}"),
            _ => continue,
        };
        if !warnings.contains(&line) {
            warnings.push(line);
        }
    }
    for error in refresh.write_errors {
        warnings.push(format!("Talk may be old: {error}"));
    }
    let mut by_day: BTreeMap<&str, Vec<&DayFile>> = BTreeMap::new();
    for file in &files {
        by_day.entry(file.day.as_str()).or_default().push(file);
    }
    let mut days = Vec::new();
    for (name, list) in by_day.into_iter().rev() {
        if !list.iter().any(|file| talk::has_talk(file)) {
            continue;
        }
        let mut text = format!("\n# {name}\n");
        let parts = list
            .into_iter()
            .map(talk::reduced)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        text.push_str(&parts.join("\n"));
        days.push(Day {
            name: name.to_string(),
            kb: text.len().div_ceil(1024),
            text,
        });
    }
    Talk { warnings, days }
}

impl Nav {
    pub(super) fn register_start(&self) {
        if let Some(current) = transcripts::current_session() {
            let _ = talk::register(&transcripts::state_dir(&self.root_path), &current);
        }
    }

    pub(super) fn mark_notes_seen(&self) {
        let dir = transcripts::state_dir(&self.root_path);
        let current = transcripts::current_session();
        let Some(own) = own_state(&dir, current.as_ref()) else {
            return;
        };
        let mut loaded = current_loaded(Some(&own));
        if loaded.notes {
            return;
        }
        loaded.notes = true;
        let _ = talk::private_dir(&dir.join("loaded"))
            .and_then(|()| talk::write_private(&own.path, loaded.text().as_bytes()));
    }

    pub(super) fn load(&mut self, choice: Choice, args: &[&[u8]]) -> R<()> {
        let dir = transcripts::state_dir(&self.root_path);
        let current = transcripts::current_session();
        let talk = read_talk(&dir, current.as_ref());
        let own = own_state(&dir, current.as_ref());
        let mut loaded = current_loaded(own.as_ref());
        let before: Vec<&Day> = talk
            .days
            .iter()
            .filter(|day| loaded.days.contains(&day.name))
            .collect();
        if choice == Choice::List {
            return self.list(&talk, &before);
        }
        let only = match &choice {
            Choice::Today => Some(today()),
            Choice::Day(day) => Some(day.clone()),
            _ => None,
        };
        let chosen: Vec<&Day> = match (&choice, &only) {
            (_, Some(day)) => talk.days.iter().filter(|item| item.name == *day).collect(),
            (Choice::Days(count), _) => talk.days.iter().take(*count).collect(),
            _ => talk.days.iter().collect(),
        };
        let now: Vec<&Day> = chosen
            .iter()
            .copied()
            .filter(|day| !loaded.days.contains(&day.name))
            .collect();
        let last = match &only {
            Some(day) if chosen.is_empty() => Some(format!("No talk on {day}. No load file.")),
            _ if talk.days.is_empty() => Some("No talk to load. No load file.".to_string()),
            _ if now.is_empty() => {
                Some("All chosen days are loaded already. No load file.".to_string())
            }
            _ => None,
        };
        let now: Vec<&Day> = if last.is_some() { Vec::new() } else { now };
        let file = dir.join("load").join(match &current {
            Some(session) => format!("{}.md", session.file_name()),
            None => "unknown.md".to_string(),
        });
        let last = match last {
            Some(last) => last,
            None => {
                let mut text = FRAME.to_string();
                for day in now.iter().rev() {
                    text.push_str(&day.text);
                }
                if let Err(error) = talk::private_dir(&dir.join("load"))
                    .and_then(|()| talk::write_private(&file, text.as_bytes()))
                {
                    return Err(self.load_refused(&talk.warnings, &file, &error, args));
                }
                format!("Read {} now, whole, in parts if needed.", file.display())
            }
        };
        let show_notes = !loaded.notes;
        let mut warnings = talk.warnings.clone();
        if let Some(own) = &own {
            loaded.notes = true;
            loaded.compactions = loaded.compactions.max(own.count);
            loaded.days.extend(now.iter().map(|day| day.name.clone()));
            if let Err(error) = talk::private_dir(&dir.join("loaded"))
                .and_then(|()| talk::write_private(&own.path, loaded.text().as_bytes()))
            {
                warnings.push(format!(
                    "Loaded days not kept: cannot write {}: {error}",
                    own.path.display()
                ));
            }
        }
        if show_notes {
            self.print_start()?;
            self.emit(b"\n--- talk ---\n\n");
        }
        let not_loaded: Vec<&Day> = talk
            .days
            .iter()
            .filter(|day| {
                !now.iter().any(|item| item.name == day.name)
                    && !before.iter().any(|item| item.name == day.name)
            })
            .collect();
        let total: usize = now.iter().map(|day| day.kb).sum();
        let mut out = String::new();
        for line in &warnings {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(&format!(
            "Loaded now: {}\nLoaded before: {}\nNot loaded: {}\nTotal: {total} KB\n{last}\n",
            day_list(&now),
            day_list(&before),
            day_list(&not_loaded)
        ));
        self.emit(out.as_bytes());
        Ok(())
    }

    fn list(&mut self, talk: &Talk, before: &[&Day]) -> R<()> {
        let mut out = String::new();
        for line in &talk.warnings {
            out.push_str(line);
            out.push('\n');
        }
        if talk.days.is_empty() {
            out.push_str("No talk.\n");
        }
        for day in &talk.days {
            let mark = if before.iter().any(|item| item.name == day.name) {
                " loaded"
            } else {
                ""
            };
            out.push_str(&format!("{} {} KB{mark}\n", day.name, day.kb));
        }
        let total: usize = talk.days.iter().map(|day| day.kb).sum();
        out.push_str(&format!("Total: {total} KB\n"));
        self.emit(out.as_bytes());
        Ok(())
    }

    fn load_refused(
        &self,
        warnings: &[String],
        file: &Path,
        error: &io::Error,
        args: &[&[u8]],
    ) -> u8 {
        let mut err = Vec::new();
        for line in warnings {
            err.extend_from_slice(line.as_bytes());
            err.push(b'\n');
        }
        let _ = io::stderr().write_all(&err);
        let mut command = cat(&[&self.loop_name, b" navigate load"]);
        for arg in args {
            command.push(b' ');
            command.extend_from_slice(arg);
        }
        deny(&[
            format!("cannot write {}: {error}", file.display()).as_bytes(),
            &cat(&[b"Next: fix the problem, then run ", &command]),
        ])
    }
}

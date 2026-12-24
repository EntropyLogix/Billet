use super::compact::{self, DayView};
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

pub(super) fn parse_load(args: &[&[u8]]) -> Option<(Choice, bool)> {
    let (full, rest) = match args {
        [b"--full", rest @ ..] => (true, rest),
        [rest @ .., b"--full"] => (true, rest),
        _ => (false, args),
    };
    if rest.iter().any(|arg| *arg == b"--full") {
        return None;
    }
    let choice = parse_choice(rest)?;
    if full && choice == Choice::List {
        return None;
    }
    Some((choice, full))
}

fn parse_choice(args: &[&[u8]]) -> Option<Choice> {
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
    days: Vec<(String, bool)>,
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
            } else if let Some(rest) = line.strip_prefix("day ") {
                let (day, compact) = match rest.strip_suffix(" compact") {
                    Some(day) => (day, true),
                    None => (rest, false),
                };
                if billet::clock::valid_date(day) && out.form(day).is_none() {
                    out.days.push((day.to_string(), compact));
                }
            }
        }
        out
    }

    fn text(&self) -> String {
        let mut out = format!("compactions {}\n", self.compactions);
        if self.notes {
            out.push_str("notes shown\n");
        }
        for (day, compact) in &self.days {
            let mark = if *compact { " compact" } else { "" };
            out.push_str(&format!("day {day}{mark}\n"));
        }
        out
    }

    fn form(&self, day: &str) -> Option<bool> {
        self.days
            .iter()
            .find(|(known, _)| known == day)
            .map(|(_, compact)| *compact)
    }

    fn set(&mut self, day: &str, compact: bool) {
        match self.days.iter_mut().find(|(known, _)| known == day) {
            Some(entry) => entry.1 = compact,
            None => self.days.push((day.to_string(), compact)),
        }
    }
}

struct Day {
    name: String,
    normal: String,
    compact: Option<String>,
    compact_file: bool,
    compact_read: bool,
}

fn kb_of(text: &str) -> usize {
    text.len().div_ceil(1024)
}

impl Day {
    fn text(&self, compact: bool) -> &str {
        match (&self.compact, compact) {
            (Some(text), true) => text,
            _ => &self.normal,
        }
    }

    fn uses_compact(&self, compact: bool) -> bool {
        compact && self.compact.is_some()
    }
}

struct Shown<'a> {
    day: &'a Day,
    compact: bool,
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

fn day_list(days: &[Shown]) -> String {
    if days.is_empty() {
        return "none".to_string();
    }
    days.iter()
        .map(|shown| {
            let kb = kb_of(shown.day.text(shown.compact));
            if shown.compact && !shown.day.compact_read {
                format!("{} (compact)", shown.day.name)
            } else if shown.compact {
                format!("{} ({kb} KB, compact)", shown.day.name)
            } else {
                format!("{} ({kb} KB)", shown.day.name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn today() -> String {
    talk::local(billet::clock::unix_now()).0
}

pub(super) enum Owner {
    Here,
    Free,
    Other(PathBuf),
    Unknown(PathBuf),
}

fn has_session(dir: &Path, key: &str) -> bool {
    talk::registered(dir).is_ok_and(|sessions| sessions.iter().any(|item| item.key() == key))
}

fn project_by_transcript(other: &Path, current: &Session) -> Option<PathBuf> {
    let mut places = Vec::new();
    for session in talk::registered(other)
        .unwrap_or_default()
        .iter()
        .filter(|item| item.key() == current.key())
        .chain([current])
    {
        if let Some(path) = talk::transcript(session) {
            places.extend(transcripts::transcript_dirs(&path));
        }
    }
    places.iter().find_map(|place| {
        let place = crate::paths::canonical(place).ok()?;
        place
            .ancestors()
            .find(|dir| dir.join(".blt").is_dir() && transcripts::state_dir(dir) == other)
            .map(Path::to_path_buf)
    })
}

pub(super) fn owner(dir: &Path, current: &Session) -> Owner {
    let key = current.key();
    if has_session(dir, &key) {
        return Owner::Here;
    }
    let Some(base) = dir.parent().and_then(Path::parent) else {
        return Owner::Free;
    };
    let mut found = Vec::new();
    let mut unknown = Vec::new();
    for entry in fs::read_dir(base).into_iter().flatten().flatten() {
        let other = entry.path().join("navigator");
        if other == dir || !has_session(&other, &key) {
            continue;
        }
        let Ok(raw) = fs::read(other.join("root")) else {
            match project_by_transcript(&other, current) {
                Some(path) => found.push(path),
                None => unknown.push(other),
            }
            continue;
        };
        let path = talk::path_of(&raw);
        if path.is_dir() && transcripts::state_dir(&path) == other {
            found.push(path);
        }
    }
    found.sort();
    unknown.sort();
    if let Some(path) = found.into_iter().next() {
        return Owner::Other(path);
    }
    unknown
        .into_iter()
        .next()
        .map_or(Owner::Free, Owner::Unknown)
}

impl Owner {
    pub(super) fn line(&self) -> Option<String> {
        match self {
            Owner::Here | Owner::Free => None,
            Owner::Other(path) => {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                );
                Some(format!(
                    "This session is the navigator of {name} ({}) and is not added here.\n",
                    path.display()
                ))
            }
            Owner::Unknown(dir) => Some(format!(
                "This session is the navigator of another project (its files are in {}) and is not added here.\n",
                dir.display()
            )),
        }
    }
}

fn register_failed(owner: &Owner, error: &io::Error) -> String {
    match owner {
        Owner::Here => format!("Talk may be old: {error}\n"),
        _ => format!("This session is not added here: {error}\n"),
    }
}

fn with_path(path: &Path, error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!("cannot write {}: {error}", path.display()),
    )
}

fn register(root: &Path, dir: &Path, current: &Session) -> io::Result<()> {
    let file = dir.join("root");
    let root = crate::paths::canonical(root).unwrap_or_else(|_| root.to_path_buf());
    let new = crate::path_bytes(&root);
    let old = match fs::read(&file) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(with_path(&file, error)),
    };
    let changed = old.as_deref() != Some(&new[..]);
    if changed {
        fs::create_dir_all(dir)
            .and_then(|()| talk::write_private(&file, &new))
            .map_err(|error| with_path(&file, error))?;
    }
    let Err(error) = talk::register(dir, current) else {
        return Ok(());
    };
    if changed {
        let _ = match &old {
            Some(bytes) => talk::write_private(&file, bytes),
            None => fs::remove_file(&file),
        };
    }
    Err(with_path(&dir.join("sessions"), error))
}

pub(super) fn refreshed(
    root: &Path,
    dir: &Path,
    joining: Option<(&Session, &Owner)>,
) -> (Vec<String>, Vec<DayFile>) {
    let mut warnings = Vec::new();
    let current = joining.map(|(session, _)| session);
    let sessions = match talk::registered(dir) {
        Ok(_) => {
            if let Some((session, owner)) = joining
                && let Err(error) = register(root, dir, session)
            {
                warnings.push(register_failed(owner, &error).trim_end().to_string());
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
    (warnings, files)
}

fn read_talk(
    root: &Path,
    dir: &Path,
    joining: Option<(&Session, &Owner)>,
    use_compact: bool,
) -> Talk {
    let (mut warnings, files) = refreshed(root, dir, joining);
    let days = days_of(dir, &files, use_compact, &mut warnings);
    Talk { warnings, days }
}

pub(super) fn newest_kb(dir: &Path) -> Option<usize> {
    let sessions = talk::registered(dir).ok()?;
    let fresh = talk::fresh_texts(dir, &sessions);
    let files = talk::day_files_with(dir, &sessions, &fresh);
    days_of(dir, &files, true, &mut Vec::new())
        .first()
        .map(|day| kb_of(day.text(true)))
}

fn days_of(
    dir: &Path,
    files: &[DayFile],
    use_compact: bool,
    warnings: &mut Vec<String>,
) -> Vec<Day> {
    let mut by_day: BTreeMap<&str, Vec<&DayFile>> = BTreeMap::new();
    for file in files {
        by_day.entry(file.day.as_str()).or_default().push(file);
    }
    let mut days = Vec::new();
    for (name, list) in by_day.into_iter().rev() {
        if !list.iter().any(|file| talk::has_talk(file)) {
            continue;
        }
        let view = DayView::new(name, &list);
        let compact = if use_compact {
            compact::compact_day(dir, &view)
        } else {
            compact::CompactDay::default()
        };
        warnings.extend(compact.warnings);
        days.push(Day {
            name: name.to_string(),
            normal: view.normal_text(),
            compact: compact.text,
            compact_file: compact.file,
            compact_read: use_compact,
        });
    }
    days
}

impl Nav {
    pub(super) fn register_start(&self) -> Option<String> {
        let current = transcripts::current_session()?;
        let dir = transcripts::state_dir(&self.root_path);
        let owner = owner(&dir, &current);
        if let Some(line) = owner.line() {
            return Some(line);
        }
        match register(&self.root_path, &dir, &current) {
            Err(error) if !matches!(owner, Owner::Here) => Some(register_failed(&owner, &error)),
            _ => None,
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

    pub(super) fn load(&mut self, choice: Choice, full: bool, args: &[&[u8]]) -> R<()> {
        let dir = transcripts::state_dir(&self.root_path);
        let current = transcripts::current_session();
        let owner = current.as_ref().map(|session| owner(&dir, session));
        let other = owner.as_ref().and_then(Owner::line);
        let joining = current
            .as_ref()
            .zip(owner.as_ref())
            .filter(|_| other.is_none() && choice != Choice::List);
        let talk = read_talk(&self.root_path, &dir, joining, !full);
        let own = own_state(&dir, current.as_ref());
        let mut loaded = current_loaded(own.as_ref());
        let notices = self.draft_notices(&dir);
        let head = other.unwrap_or_default();
        if choice == Choice::List {
            return self.long_first(b"", |nav| nav.list(&head, &talk, &loaded, &notices));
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
            .filter(|day| match loaded.form(&day.name) {
                None => true,
                Some(compact) => full && compact,
            })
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
                    text.push_str(day.text(!full));
                }
                if let Err(error) = talk::private_dir(&dir.join("load"))
                    .and_then(|()| talk::write_private(&file, text.as_bytes()))
                {
                    return Err(self.load_refused(&talk.warnings, &notices, &file, &error, args));
                }
                format!("Read {} now, whole, in parts if needed.", file.display())
            }
        };
        let before: Vec<Shown> = talk
            .days
            .iter()
            .filter(|day| !now.iter().any(|item| item.name == day.name))
            .filter_map(|day| loaded.form(&day.name).map(|compact| Shown { day, compact }))
            .collect();
        let not_loaded: Vec<Shown> = talk
            .days
            .iter()
            .filter(|day| {
                !now.iter().any(|item| item.name == day.name) && loaded.form(&day.name).is_none()
            })
            .map(|day| Shown {
                day,
                compact: day.uses_compact(!full),
            })
            .collect();
        let now: Vec<Shown> = now
            .into_iter()
            .map(|day| Shown {
                day,
                compact: day.uses_compact(!full),
            })
            .collect();
        let show_notes = !loaded.notes;
        let mut warnings = talk.warnings.clone();
        if let Some(own) = &own {
            loaded.notes = true;
            loaded.compactions = loaded.compactions.max(own.count);
            for shown in &now {
                loaded.set(&shown.day.name, shown.compact);
            }
            if let Err(error) = talk::private_dir(&dir.join("loaded"))
                .and_then(|()| talk::write_private(&own.path, loaded.text().as_bytes()))
            {
                warnings.push(format!(
                    "Loaded days not kept: cannot write {}: {error}",
                    own.path.display()
                ));
            }
        }
        let total: usize = now
            .iter()
            .map(|shown| kb_of(shown.day.text(shown.compact)))
            .sum();
        let mut out = head;
        for line in warnings.iter().chain(&notices) {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(&format!(
            "Loaded now: {}\nLoaded before: {}\nNot loaded: {}\nTotal: {total} KB\n{last}\n",
            day_list(&now),
            day_list(&before),
            day_list(&not_loaded)
        ));
        let tail = format!("\n{last}\n");
        self.long_first(tail.as_bytes(), |nav| {
            nav.emit(out.as_bytes());
            if show_notes {
                nav.emit(b"\n--- notes ---\n\n");
                nav.print_start()?;
                nav.emit(tail.as_bytes());
            }
            Ok(())
        })
    }

    fn draft_notices(&self, dir: &Path) -> Vec<String> {
        let name = String::from_utf8_lossy(&self.loop_name);
        compact::drafts(dir)
            .into_iter()
            .map(|day| {
                format!("Draft of a compact: {day} ({name} navigate compact {day} to go on)")
            })
            .collect()
    }

    fn list(&mut self, head: &str, talk: &Talk, loaded: &Loaded, notices: &[String]) -> R<()> {
        let mut out = head.to_string();
        for line in talk.warnings.iter().chain(notices) {
            out.push_str(line);
            out.push('\n');
        }
        if talk.days.is_empty() {
            out.push_str("No talk.\n");
        }
        let mut total = 0;
        for day in &talk.days {
            let mark = if loaded.form(&day.name).is_some() {
                " loaded"
            } else {
                ""
            };
            let normal = kb_of(&day.normal);
            match day.compact_file {
                true => {
                    let size = kb_of(day.text(true));
                    total += size;
                    out.push_str(&format!(
                        "{} {normal} KB, compact {size} KB{mark}\n",
                        day.name
                    ));
                }
                false => {
                    total += normal;
                    out.push_str(&format!("{} {normal} KB{mark}\n", day.name));
                }
            }
        }
        out.push_str(&format!("Total: {total} KB\n"));
        self.emit(out.as_bytes());
        Ok(())
    }

    fn load_refused(
        &self,
        warnings: &[String],
        notices: &[String],
        file: &Path,
        error: &io::Error,
        args: &[&[u8]],
    ) -> u8 {
        let mut err = Vec::new();
        for line in warnings.iter().chain(notices) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session {
            agent: "claude".to_string(),
            sid: "s1".to_string(),
            path: PathBuf::new(),
        }
    }

    fn blocked_sessions(name: &str) -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "blt-load-{name}-{}-{}",
            std::process::id(),
            billet::clock::unix_now()
        ));
        let dir = base.join("navigator");
        let root = base.join("project");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(
            dir.join(format!(".sessions.tmp.{}", std::process::id()))
                .join("full"),
        )
        .unwrap();
        (dir, root)
    }

    #[test]
    fn register_removes_a_new_root_when_sessions_cannot_be_written() {
        let (dir, root) = blocked_sessions("new");
        let error = register(&root, &dir, &session()).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with(&format!("cannot write {}", dir.join("sessions").display())),
            "{error}"
        );
        assert!(!dir.join("root").exists());
        assert!(!dir.join("sessions").exists());
        fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn register_puts_back_the_old_root_when_sessions_cannot_be_written() {
        let (dir, root) = blocked_sessions("old");
        fs::write(dir.join("root"), b"/old/place").unwrap();
        register(&root, &dir, &session()).unwrap_err();
        assert_eq!(fs::read(dir.join("root")).unwrap(), b"/old/place");
        assert!(!dir.join("sessions").exists());
        fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }
}

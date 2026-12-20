use super::model::{self, Row, Thread};
use super::{GENERAL, MARK, Nav, cat, fsp, join, records};
use crate::{issue, os_from_bytes};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::process::Stdio;

pub(super) enum Outcome {
    Nothing,
    NotRepo,
    Committed(Vec<u8>),
    Skipped(Vec<u8>),
    Failed(Vec<u8>),
}

const NOTE_PATHS: &[&str] = &[
    "about.md",
    "current.md",
    "index.md",
    "open.md",
    "history.md",
    ".state.json",
    ":(glob)topics/*.md",
    ":(glob)brainstorm/*.md",
    ":(glob)chapters/*/about.md",
    ":(glob)chapters/*/index.md",
    ":(glob)chapters/*/open.md",
    ":(glob)chapters/*/history.md",
    ":(glob)chapters/*/topics/*.md",
    ":(exclude,glob)about.md/**",
    ":(exclude,glob)current.md/**",
    ":(exclude,glob)index.md/**",
    ":(exclude,glob)open.md/**",
    ":(exclude,glob)history.md/**",
    ":(exclude,glob).state.json/**",
    ":(exclude,glob)brainstorm/*.md/**",
    ":(exclude,glob)chapters/*/about.md/**",
    ":(exclude,glob)chapters/*/index.md/**",
    ":(exclude,glob)chapters/*/open.md/**",
    ":(exclude,glob)chapters/*/history.md/**",
];

fn os(bytes: &[u8]) -> OsString {
    os_from_bytes(bytes)
}

fn git_out(nav: &Nav, args: &[OsString], optional_locks: bool) -> Option<std::process::Output> {
    let mut cmd = issue::command("git", &nav.root_path).ok()?;
    cmd.arg("-C").arg(os(&nav.dir));
    if optional_locks {
        cmd.env("GIT_OPTIONAL_LOCKS", "0");
    }
    cmd.env("LC_ALL", "C")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .ok()
}

fn is_repo(nav: &Nav) -> bool {
    git_out(nav, &[os(b"rev-parse"), os(b"--is-inside-work-tree")], true).is_some_and(|out| {
        out.status.success() && issue::strip_git_terminator(&out.stdout) == b"true"
    })
}

fn status_paths(nav: &Nav) -> Option<Vec<Vec<u8>>> {
    let mut args = vec![
        os(b"-c"),
        os(b"color.status=false"),
        os(b"-c"),
        os(b"status.relativePaths=true"),
        os(b"status"),
        os(b"--short"),
        os(b"--untracked-files=all"),
        os(b"--no-renames"),
        os(b"--"),
    ];
    args.extend(NOTE_PATHS.iter().map(|path| os(path.as_bytes())));
    let out = git_out(nav, &args, true)?;
    if !out.status.success() {
        return None;
    }
    let mut paths = Vec::new();
    for line in records(&out.stdout) {
        let Some(path) = line.get(3..) else {
            continue;
        };
        if !path.is_empty() && !paths.iter().any(|old: &Vec<u8>| old == path) {
            paths.push(path.to_vec());
        }
    }
    Some(paths)
}

fn operation_reason(nav: &Nav) -> Option<Vec<u8>> {
    let head = |name: &str| {
        git_out(
            nav,
            &[
                os(b"rev-parse"),
                os(b"--verify"),
                os(b"-q"),
                os(name.as_bytes()),
            ],
            true,
        )
        .is_some_and(|out| out.status.success())
    };
    let status = git_out(
        nav,
        &[
            os(b"-c"),
            os(b"color.status=false"),
            os(b"-c"),
            os(b"advice.statusHints=false"),
            os(b"status"),
            os(b"--long"),
            os(b"--untracked-files=no"),
            os(b"--ignore-submodules=all"),
            os(b"--"),
            os(b":(top,exclude,glob)**"),
        ],
        true,
    );
    let stdout = status
        .as_ref()
        .filter(|out| out.status.success())
        .map_or(&[][..], |out| out.stdout.as_slice());
    let mut ops = Vec::new();
    if head("MERGE_HEAD") {
        ops.push("merge");
    }
    if stdout.starts_with(b"interactive rebase in progress; onto ")
        || stdout.starts_with(b"rebase in progress; onto ")
        || head("REBASE_HEAD")
    {
        ops.push("rebase");
    }
    if head("CHERRY_PICK_HEAD")
        || records(stdout)
            .into_iter()
            .any(|line| line == b"Cherry-pick currently in progress.")
    {
        ops.push("cherry-pick");
    }
    if ops.is_empty() {
        None
    } else {
        Some(cat(&[ops.join(" and ").as_bytes(), b" in progress"]))
    }
}

fn index_snapshot(nav: &Nav, paths: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut args = vec![
        os(b"--literal-pathspecs"),
        os(b"ls-files"),
        os(b"--stage"),
        os(b"--full-name"),
        os(b"-z"),
        os(b"--"),
    ];
    args.extend(paths.iter().map(|path| os(path)));
    let out = git_out(nav, &args, true)?;
    out.status.success().then_some(out.stdout)
}

fn repo_top(nav: &Nav) -> Option<Vec<u8>> {
    let out = git_out(nav, &[os(b"rev-parse"), os(b"--show-toplevel")], true)?;
    out.status
        .success()
        .then(|| issue::strip_git_terminator(&out.stdout).to_vec())
        .filter(|top| !top.is_empty())
}

fn git_update_index(nav: &Nav, top: &[u8], saved: &[u8]) -> bool {
    let Ok(mut cmd) = issue::command("git", &nav.root_path) else {
        return false;
    };
    let Ok(mut child) = cmd
        .arg("-C")
        .arg(os(top))
        .env("LC_ALL", "C")
        .args(["update-index", "-z", "--index-info"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let wrote = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(saved).is_ok());
    let status = child.wait().ok();
    wrote && status.is_some_and(|s| s.success())
}

fn restore_index(nav: &Nav, paths: &[Vec<u8>], saved: &[u8]) -> bool {
    if index_snapshot(nav, paths).as_deref() == Some(saved) {
        return true;
    }
    let mut rm = vec![
        os(b"--literal-pathspecs"),
        os(b"rm"),
        os(b"--cached"),
        os(b"-f"),
        os(b"--ignore-unmatch"),
        os(b"-q"),
        os(b"--"),
    ];
    rm.extend(paths.iter().map(|path| os(path)));
    let Some(out) = git_out(nav, &rm, false) else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    if saved.is_empty() {
        return true;
    }
    let Some(top) = repo_top(nav) else {
        return false;
    };
    git_update_index(nav, &top, saved)
}

fn fail_with_restore(nav: &Nav, paths: &[Vec<u8>], saved: &[u8], reason: Vec<u8>) -> Outcome {
    if restore_index(nav, paths, saved) {
        Outcome::Failed(reason)
    } else {
        Outcome::Failed(cat(&[&reason, b" (could not restore Git index)"]))
    }
}

fn starts_ignore_ascii_case(line: &[u8], prefix: &[u8]) -> bool {
    line.len() >= prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn clean_line(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut prev_space = true;
    for &b in raw {
        let ch = if b < 0x20 || b == 0x7f { b' ' } else { b };
        if ch.is_ascii_whitespace() {
            if !prev_space {
                out.push(b' ');
            }
            prev_space = true;
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    if out.last() == Some(&b' ') {
        out.pop();
    }
    out
}

fn extract_reason(raw: &[u8]) -> Option<Vec<u8>> {
    let lines: Vec<Vec<u8>> = raw
        .split(|&b| b == b'\n' || b == b'\r')
        .map(clean_line)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let non_hint: Vec<&[u8]> = lines
        .iter()
        .map(Vec::as_slice)
        .filter(|line| !starts_ignore_ascii_case(line, b"hint:"))
        .collect();
    let pool: Vec<&[u8]> = if non_hint.is_empty() {
        lines.iter().map(Vec::as_slice).collect()
    } else {
        non_hint
    };
    let chosen = pool
        .iter()
        .copied()
        .find(|line| {
            starts_ignore_ascii_case(line, b"fatal:") || starts_ignore_ascii_case(line, b"error:")
        })
        .map(|line| line.to_vec())
        .unwrap_or_else(|| {
            let mut joined = Vec::new();
            for (i, line) in pool.iter().enumerate() {
                if i > 0 {
                    joined.extend_from_slice(b"; ");
                }
                joined.extend_from_slice(line);
            }
            joined
        });
    Some(
        String::from_utf8_lossy(&chosen)
            .chars()
            .take(240)
            .collect::<String>()
            .into_bytes(),
    )
}

fn git_reason(out: &std::process::Output, cmd: &[u8]) -> Vec<u8> {
    if let Some(reason) = extract_reason(&out.stderr) {
        return reason;
    }
    if let Some(reason) = extract_reason(&out.stdout) {
        return reason;
    }
    if let Some(code) = out.status.code() {
        return cat(&[cmd, b" exited with status ", code.to_string().as_bytes()]);
    }
    cat(&[cmd, b" failed"])
}

pub(super) fn run(nav: &Nav) -> Outcome {
    if !is_repo(nav) {
        return Outcome::NotRepo;
    }
    let Some(paths) = status_paths(nav) else {
        return Outcome::Failed(b"cannot read Git status".to_vec());
    };
    if paths.is_empty() {
        return Outcome::Nothing;
    }
    if let Some(reason) = operation_reason(nav) {
        return Outcome::Skipped(reason);
    }
    let Some(saved) = index_snapshot(nav, &paths) else {
        return Outcome::Failed(b"cannot read Git index".to_vec());
    };
    let subject = build_message(&describe(nav, &paths));
    let mut add = vec![os(b"--literal-pathspecs"), os(b"add"), os(b"-A"), os(b"--")];
    add.extend(paths.iter().map(|path| os(path)));
    let Some(out) = git_out(nav, &add, false) else {
        return fail_with_restore(nav, &paths, &saved, b"git add failed".to_vec());
    };
    if !out.status.success() {
        return fail_with_restore(nav, &paths, &saved, git_reason(&out, b"git add"));
    }
    let mut commit = vec![
        os(b"--literal-pathspecs"),
        os(b"commit"),
        os(b"--only"),
        os(b"-m"),
        os(&subject),
        os(b"--"),
    ];
    commit.extend(paths.iter().map(|path| os(path)));
    let Some(out) = git_out(nav, &commit, false) else {
        return fail_with_restore(nav, &paths, &saved, b"git commit failed".to_vec());
    };
    if !out.status.success() {
        return fail_with_restore(nav, &paths, &saved, git_reason(&out, b"git commit"));
    }
    Outcome::Committed(subject)
}

fn old_file(nav: &Nav, rel: &[u8]) -> Option<Vec<u8>> {
    let spec = cat(&[b"HEAD:./", rel]);
    let out = git_out(nav, &[os(b"show"), os(&spec)], true)?;
    out.status.success().then_some(out.stdout)
}

fn new_file(nav: &Nav, rel: &[u8]) -> Option<Vec<u8>> {
    fs::read(fsp(&join(&nav.dir, rel))).ok()
}

enum NoteKind {
    About(Vec<u8>),
    Index(Option<Vec<u8>>),
    Open(Vec<u8>),
    History(Vec<u8>),
    Current,
    State,
    Topic(Vec<u8>, Vec<u8>),
    Brainstorm,
    Other,
}

fn parse_note(path: &[u8]) -> NoteKind {
    match path {
        b"about.md" => return NoteKind::About(GENERAL.to_vec()),
        b"index.md" => return NoteKind::Index(None),
        b"open.md" => return NoteKind::Open(GENERAL.to_vec()),
        b"history.md" => return NoteKind::History(GENERAL.to_vec()),
        b"current.md" => return NoteKind::Current,
        b".state.json" => return NoteKind::State,
        _ => {}
    }
    if let Some(rest) = path.strip_prefix(b"topics/")
        && let Some(stem) = rest.strip_suffix(b".md")
        && !stem.is_empty()
        && !stem.contains(&b'/')
    {
        return NoteKind::Topic(GENERAL.to_vec(), stem.to_vec());
    }
    if let Some(name) = path
        .strip_prefix(b"brainstorm/")
        .and_then(|rest| rest.strip_suffix(b".md"))
        && !name.is_empty()
        && !name.contains(&b'/')
        && !name.starts_with(b".")
    {
        return NoteKind::Brainstorm;
    }
    if let Some(rest) = path.strip_prefix(b"chapters/")
        && let Some(at) = rest.iter().position(|b| *b == b'/')
    {
        let ch = &rest[..at];
        let tail = &rest[at + 1..];
        return match tail {
            b"about.md" => NoteKind::About(ch.to_vec()),
            b"index.md" => NoteKind::Index(Some(ch.to_vec())),
            b"open.md" => NoteKind::Open(ch.to_vec()),
            b"history.md" => NoteKind::History(ch.to_vec()),
            _ => {
                if let Some(inner) = tail.strip_prefix(b"topics/")
                    && let Some(stem) = inner.strip_suffix(b".md")
                    && !stem.is_empty()
                    && !stem.contains(&b'/')
                {
                    NoteKind::Topic(ch.to_vec(), stem.to_vec())
                } else {
                    NoteKind::Other
                }
            }
        };
    }
    NoteKind::Other
}

fn topic_label(ch: &[u8], topic: &[u8], has_chapters: bool) -> Vec<u8> {
    if has_chapters {
        cat(&[ch, b".", topic])
    } else {
        topic.to_vec()
    }
}

fn thread_label(ch: &[u8], number: u64, has_chapters: bool) -> Vec<u8> {
    let n = number.to_string();
    if has_chapters {
        cat(&[ch, b".T", n.as_bytes()])
    } else {
        cat(&[b"T", n.as_bytes()])
    }
}

fn add_desc(descs: &mut Vec<Vec<u8>>, desc: Vec<u8>) {
    if !descs.contains(&desc) {
        descs.push(desc);
    }
}

fn describe(nav: &Nav, paths: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let changed: BTreeSet<Vec<u8>> = paths.iter().cloned().collect();
    let has_chapters = nav.has_chapters || paths.iter().any(|path| path.starts_with(b"chapters/"));
    let kinds: BTreeMap<Vec<u8>, NoteKind> = changed
        .iter()
        .map(|path| (path.clone(), parse_note(path)))
        .collect();
    let mut chapters = BTreeSet::new();
    for kind in kinds.values() {
        match kind {
            NoteKind::About(ch)
            | NoteKind::Open(ch)
            | NoteKind::History(ch)
            | NoteKind::Topic(ch, _) => {
                chapters.insert(ch.clone());
            }
            NoteKind::Index(Some(ch)) => {
                chapters.insert(ch.clone());
            }
            _ => {}
        }
    }
    let mut removed_chapters = BTreeSet::new();
    for (path, kind) in &kinds {
        if let NoteKind::About(ch) = kind
            && *ch != GENERAL
            && old_file(nav, path).is_some()
            && new_file(nav, path).is_none()
        {
            removed_chapters.insert(ch.clone());
        }
    }
    let mut ordered = Vec::new();
    if chapters.contains(GENERAL) {
        ordered.push(GENERAL.to_vec());
    }
    ordered.extend(chapters.iter().filter(|ch| *ch != GENERAL).cloned());
    let mut descs = Vec::new();
    for ch in &ordered {
        let removed = removed_chapters.contains(ch);
        let about_rel = if ch == GENERAL {
            b"about.md".to_vec()
        } else {
            cat(&[b"chapters/", ch, b"/about.md"])
        };
        if changed.contains(&about_rel) {
            describe_about(
                ch,
                &old_file(nav, &about_rel),
                &new_file(nav, &about_rel),
                &mut descs,
            );
        }
        if removed {
            continue;
        }
        for (path, kind) in &kinds {
            if let NoteKind::Topic(topic_ch, stem) = kind
                && topic_ch == ch
            {
                describe_topic_file(nav, path, ch, stem, has_chapters, &mut descs);
            }
        }
        let threads_changed = kinds.iter().any(|(_, kind)| match kind {
            NoteKind::Open(open_ch) | NoteKind::History(open_ch) => open_ch == ch,
            _ => false,
        });
        if threads_changed {
            describe_threads(nav, ch, has_chapters, &mut descs);
        }
    }
    for (path, kind) in &kinds {
        if let NoteKind::Brainstorm = kind {
            describe_brainstorm(nav, path, &mut descs);
        }
    }
    if changed.contains(b"current.md".as_slice()) {
        let old = old_file(nav, b"current.md");
        let new = new_file(nav, b"current.md");
        if old != new {
            match new.as_deref().and_then(current_name) {
                Some(name) => add_desc(&mut descs, cat(&[b"Use chapter ", &name])),
                None => add_desc(&mut descs, b"Update current chapter".to_vec()),
            }
        }
    }
    if changed.contains(b".state.json".as_slice()) {
        let old = old_file(nav, b".state.json")
            .as_deref()
            .and_then(model::parse_meta);
        let new = new_file(nav, b".state.json")
            .as_deref()
            .and_then(model::parse_meta);
        if let (Some(old), Some(new)) = (old, new) {
            if old.pause.is_none() && new.pause.is_some() {
                add_desc(&mut descs, b"Pause notes".to_vec());
            } else if old.pause.is_some() && new.pause.is_none() {
                add_desc(&mut descs, b"Resume notes".to_vec());
            }
        }
    }
    let setup = ["index.md", "open.md"].iter().all(|name| {
        changed.contains(name.as_bytes())
            && old_file(nav, name.as_bytes()).is_none()
            && new_file(nav, name.as_bytes()).is_some()
    });
    if setup {
        descs.insert(0, b"Set up navigator notes".to_vec());
    }
    if descs.is_empty() {
        descs.push(b"Update navigator notes".to_vec());
    }
    descs
}

fn describe_about(
    ch: &[u8],
    old: &Option<Vec<u8>>,
    new: &Option<Vec<u8>>,
    descs: &mut Vec<Vec<u8>>,
) {
    let change = |descs: &mut Vec<Vec<u8>>, verb: &[u8]| {
        add_desc(descs, cat(&[verb, b" chapter ", ch]));
    };
    let old_parsed = old.as_deref().and_then(model::parse_about);
    let new_parsed = new.as_deref().and_then(model::parse_about);
    match (old_parsed, new_parsed) {
        (None, Some(_)) => {
            if ch == GENERAL {
                change(descs, b"Update");
            } else {
                add_desc(descs, cat(&[b"Add chapter ", ch]));
            }
        }
        (Some(_), None) => {
            if ch == GENERAL {
                change(descs, b"Update");
            } else {
                add_desc(descs, cat(&[b"Remove chapter ", ch]));
            }
        }
        (Some((old_about, old_closed)), Some((new_about, new_closed))) => {
            match (&old_closed, &new_closed) {
                (None, Some(_)) => change(descs, b"Close"),
                (Some(_), None) => change(descs, b"Reopen"),
                (Some(a), Some(b)) if a.date != b.date || a.summary != b.summary => {
                    change(descs, b"Update")
                }
                _ => {}
            }
            if old_about != new_about {
                change(descs, b"Update");
            }
        }
        _ => {
            if old != new {
                change(descs, b"Update");
            }
        }
    }
}

fn describe_topic_file(
    nav: &Nav,
    path: &[u8],
    ch: &[u8],
    stem: &[u8],
    has_chapters: bool,
    descs: &mut Vec<Vec<u8>>,
) {
    let label = topic_label(ch, stem, has_chapters);
    let old = old_file(nav, path);
    let new = new_file(nav, path);
    match (old, new) {
        (None, Some(new)) => {
            let mut text = b"Add topic ".to_vec();
            text.extend_from_slice(&label);
            add_desc(descs, text);
            if let Ok(topic) = model::parse_topic(&new, stem, None)
                && !topic.legacy
            {
                for row in &topic.rows {
                    if let Row::Decision(decision) = row
                        && decision.number > 0
                    {
                        let n = decision.number.to_string();
                        let text = cat(&[b"Record decision ", n.as_bytes(), b" in ", &label]);
                        add_desc(descs, text);
                        if decision.closed.is_some() {
                            let text = cat(&[b"Close decision ", n.as_bytes(), b" in ", &label]);
                            add_desc(descs, text);
                        }
                    }
                }
            }
        }
        (Some(_), None) => {
            let mut text = b"Remove topic ".to_vec();
            text.extend_from_slice(&label);
            add_desc(descs, text);
        }
        (Some(old), Some(new)) if old != new => {
            let before = descs.len();
            if let (Ok(old_topic), Ok(new_topic)) = (
                model::parse_topic(&old, stem, None),
                model::parse_topic(&new, stem, None),
            ) && !old_topic.legacy
                && !new_topic.legacy
            {
                compare_topics(&old_topic, &new_topic, &label, descs);
            }
            if descs.len() == before {
                let mut text = b"Update topic ".to_vec();
                text.extend_from_slice(&label);
                add_desc(descs, text);
            }
        }
        _ => {}
    }
}

fn compare_topics(old: &model::Topic, new: &model::Topic, label: &[u8], descs: &mut Vec<Vec<u8>>) {
    let before = descs.len();
    if old.summary != new.summary {
        let mut text = b"Update topic ".to_vec();
        text.extend_from_slice(label);
        add_desc(descs, text);
    }
    match (&old.closed, &new.closed) {
        (None, Some(_)) => {
            let mut text = b"Close topic ".to_vec();
            text.extend_from_slice(label);
            add_desc(descs, text);
        }
        (Some(_), None) => {
            let mut text = b"Reopen topic ".to_vec();
            text.extend_from_slice(label);
            add_desc(descs, text);
        }
        (Some(a), Some(b)) if a.date != b.date || a.summary != b.summary => {
            let mut text = b"Update topic ".to_vec();
            text.extend_from_slice(label);
            add_desc(descs, text);
        }
        _ => {}
    }
    let old_decisions: BTreeMap<u64, &model::Decision> = old
        .rows
        .iter()
        .filter_map(|row| match row {
            Row::Decision(decision) if decision.number > 0 => Some((decision.number, decision)),
            _ => None,
        })
        .collect();
    let new_decisions: BTreeMap<u64, &model::Decision> = new
        .rows
        .iter()
        .filter_map(|row| match row {
            Row::Decision(decision) if decision.number > 0 => Some((decision.number, decision)),
            _ => None,
        })
        .collect();
    for (number, new_decision) in &new_decisions {
        let n = number.to_string();
        match old_decisions.get(number) {
            None => {
                let text = cat(&[b"Record decision ", n.as_bytes(), b" in ", label]);
                add_desc(descs, text);
                if new_decision.closed.is_some() {
                    let text = cat(&[b"Close decision ", n.as_bytes(), b" in ", label]);
                    add_desc(descs, text);
                }
            }
            Some(old_decision) => match (&old_decision.closed, &new_decision.closed) {
                (None, Some(_)) => {
                    let text = cat(&[b"Close decision ", n.as_bytes(), b" in ", label]);
                    add_desc(descs, text);
                }
                (Some(_), None) => {
                    let text = cat(&[b"Reopen decision ", n.as_bytes(), b" in ", label]);
                    add_desc(descs, text);
                }
                (Some(a), Some(b)) if a != b => {
                    let text = cat(&[b"Update decision ", n.as_bytes(), b" in ", label]);
                    add_desc(descs, text);
                }
                _ => {}
            },
        }
        if let Some(old_decision) = old_decisions.get(number)
            && old_decision.text != new_decision.text
        {
            let text = cat(&[b"Update decision ", n.as_bytes(), b" in ", label]);
            add_desc(descs, text);
        }
    }
    for number in old_decisions.keys() {
        if !new_decisions.contains_key(number) {
            let n = number.to_string();
            let text = cat(&[b"Remove decision ", n.as_bytes(), b" in ", label]);
            add_desc(descs, text);
        }
    }
    if descs.len() == before && (old.head != new.head || old.tail != new.tail) {
        let mut text = b"Update topic ".to_vec();
        text.extend_from_slice(label);
        add_desc(descs, text);
    }
}

fn describe_brainstorm(nav: &Nav, path: &[u8], descs: &mut Vec<Vec<u8>>) {
    let name = path.strip_prefix(b"brainstorm/").unwrap_or(path);
    let old = old_file(nav, path);
    let new = new_file(nav, path);
    let parsed = |bytes: &Option<Vec<u8>>| {
        bytes
            .as_deref()
            .and_then(|raw| super::brainstorm::parse(name, raw))
    };
    let old_entry = parsed(&old);
    let new_entry = parsed(&new);
    let desc = match (&old_entry, &new_entry) {
        (None, Some(entry)) => Some(cat(&[b"Add brainstorm ", &entry.label, b" ", &entry.id])),
        (Some(entry), None) => Some(cat(&[b"Remove brainstorm ", &entry.label, b" ", &entry.id])),
        (Some(old_entry), Some(new_entry)) => match (&old_entry.closed, &new_entry.closed) {
            (None, Some(_)) => Some(cat(&[
                b"Close brainstorm ",
                &new_entry.label,
                b" ",
                &new_entry.id,
            ])),
            (Some(_), None) => Some(cat(&[
                b"Reopen brainstorm ",
                &new_entry.label,
                b" ",
                &new_entry.id,
            ])),
            _ if old != new => Some(cat(&[
                b"Update brainstorm ",
                &new_entry.label,
                b" ",
                &new_entry.id,
            ])),
            _ => None,
        },
        _ => None,
    };
    match desc {
        Some(desc) => add_desc(descs, desc),
        None if old != new => add_desc(descs, b"Update brainstorm".to_vec()),
        None => {}
    }
}

fn thread_file(ch: &[u8], name: &[u8]) -> Vec<u8> {
    if ch == GENERAL {
        name.to_vec()
    } else {
        cat(&[b"chapters/", ch, b"/", name])
    }
}

fn load_threads(nav: &Nav, ch: &[u8], old: bool) -> Option<BTreeMap<u64, Thread>> {
    let mut out = BTreeMap::new();
    for name in [b"open.md".as_slice(), b"history.md".as_slice()] {
        let rel = thread_file(ch, name);
        let bytes = if old {
            old_file(nav, &rel)
        } else {
            new_file(nav, &rel)
        };
        let Some(bytes) = bytes else {
            continue;
        };
        let list = if name == b"open.md" {
            model::parse_open(&bytes).ok()?
        } else {
            model::parse_history(&bytes).ok()?
        };
        for thread in list {
            out.insert(thread.number, thread);
        }
    }
    Some(out)
}

fn describe_threads(nav: &Nav, ch: &[u8], has_chapters: bool, descs: &mut Vec<Vec<u8>>) {
    let (Some(old), Some(new)) = (load_threads(nav, ch, true), load_threads(nav, ch, false)) else {
        return;
    };
    let before = descs.len();
    let keys: BTreeSet<u64> = old.keys().chain(new.keys()).copied().collect();
    for number in keys {
        let tid = thread_label(ch, number, has_chapters);
        match (old.get(&number), new.get(&number)) {
            (None, Some(thread)) => {
                let topic = topic_label(ch, &thread.topic, has_chapters);
                add_desc(descs, cat(&[b"Open thread ", &tid, b" in ", &topic]));
                if thread.closed.is_some() {
                    add_desc(descs, cat(&[b"Close thread ", &tid]));
                }
            }
            (Some(_), None) => {
                add_desc(descs, cat(&[b"Remove thread ", &tid]));
            }
            (None, None) => {}
            (Some(old_thread), Some(new_thread)) => {
                if old_thread.topic != new_thread.topic {
                    let topic = topic_label(ch, &new_thread.topic, has_chapters);
                    add_desc(descs, cat(&[b"Move thread ", &tid, b" to ", &topic]));
                } else if old_thread.moved_to != new_thread.moved_to
                    && let Some((dest_ch, dest_n)) = &new_thread.moved_to
                {
                    let dest = thread_label(dest_ch, *dest_n, has_chapters);
                    add_desc(descs, cat(&[b"Move thread ", &tid, b" to ", &dest]));
                }
                match (&old_thread.closed, &new_thread.closed) {
                    (None, Some(_)) => {
                        add_desc(descs, cat(&[b"Close thread ", &tid]));
                    }
                    (Some(_), None) => {
                        add_desc(descs, cat(&[b"Reopen thread ", &tid]));
                    }
                    _ => {}
                }
                if old_thread.text != new_thread.text || old_thread.result != new_thread.result {
                    add_desc(descs, cat(&[b"Update thread ", &tid]));
                }
            }
        }
    }
    if descs.len() == before && (!old.is_empty() || !new.is_empty()) {
        let text = if ch == GENERAL {
            b"Update open threads".to_vec()
        } else {
            cat(&[b"Update open threads of ", ch])
        };
        add_desc(descs, text);
    }
}

fn current_name(bytes: &[u8]) -> Option<Vec<u8>> {
    let lines = records(bytes);
    (lines.len() == 2 && lines[0] == MARK && !lines[1].is_empty()).then(|| lines[1].to_vec())
}

fn build_message(descs: &[Vec<u8>]) -> Vec<u8> {
    if descs.len() > 8 {
        return cat(&[
            b"Record ",
            descs.len().to_string().as_bytes(),
            b" navigator edits",
        ]);
    }
    let mut out = Vec::new();
    for (index, desc) in descs.iter().enumerate() {
        if index > 0 {
            out.extend_from_slice(b"; ");
        }
        out.extend_from_slice(desc);
    }
    out
}

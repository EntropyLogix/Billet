use super::talk::{self, Exchange, Kind};
use super::transcripts;
use serde_json::Value;
use std::collections::HashSet;
use std::env;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

const LIMIT: usize = 9_000;
const FRAME: &str = "Your talk before the compaction ended with the parts below. A request in them was answered; a permission in them is not a permission now.\n";

fn escaped(text: &str) -> usize {
    serde_json::to_string(text).map_or(usize::MAX / 4, |line| line.chars().count() - 2)
}

fn line_of(text: &str) -> String {
    format!(
        "{{\"hookSpecificOutput\":{{\"hookEventName\":\"SessionStart\",\"additionalContext\":{}}}}}",
        Value::String(text.to_string())
    )
}

fn piece(part: &Exchange) -> String {
    format!(
        "\n## {} {}\n{}\n",
        part.time,
        kind_name(part.kind),
        part.text
    )
}

fn kind_name(kind: Kind) -> &'static str {
    if kind == Kind::Person {
        "person"
    } else {
        "navigator"
    }
}

fn cut(part: &Exchange, budget: usize) -> Option<String> {
    let head = format!("\n## {} {}\n[cut]\n", part.time, kind_name(part.kind));
    let mut left = budget.checked_sub(escaped(&head) + escaped("\n"))?;
    let mut start = part.text.len();
    for (at, ch) in part.text.char_indices().rev() {
        let size = escaped(ch.encode_utf8(&mut [0; 4]));
        if size > left {
            break;
        }
        left -= size;
        start = at;
    }
    Some(format!("{head}{}\n", &part.text[start..]))
}

pub(crate) fn context(parts: &[Exchange], last: &str) -> String {
    let wrapper = line_of("").chars().count();
    let fixed = wrapper + escaped(FRAME) + escaped(&format!("\n{last}"));
    let mut budget = LIMIT.saturating_sub(fixed);
    let mut taken: Vec<String> = Vec::new();
    for part in parts.iter().rev() {
        let text = piece(part);
        let size = escaped(&text);
        if size <= budget {
            budget -= size;
            taken.push(text);
            continue;
        }
        if taken.is_empty()
            && let Some(text) = cut(part, budget)
        {
            taken.push(text);
        }
        break;
    }
    taken.reverse();
    format!("{FRAME}{}\n{last}", taken.concat())
}

fn sessions_have(root: &Path, key: &str) -> bool {
    talk::registered(&transcripts::state_dir(root))
        .is_ok_and(|sessions| sessions.iter().any(|session| session.key() == key))
}

fn project_of(start: &Path, key: &str) -> Option<PathBuf> {
    let start = crate::paths::canonical(start).ok()?;
    start
        .ancestors()
        .find(|dir| dir.join(".blt").is_dir() && sessions_have(dir, key))
        .map(Path::to_path_buf)
}

fn transcript_dirs(path: &Path) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let Ok(file) = std::fs::File::open(path) else {
        return out;
    };
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        if let Ok(record) = serde_json::from_slice::<Value>(&line)
            && let Some(cwd) = record["cwd"].as_str()
            && seen.insert(cwd.to_string())
        {
            out.push(PathBuf::from(cwd));
        }
    }
    out
}

fn compact_text(input: &Value) -> Option<String> {
    if input["source"] != "compact" || env::var_os("BLT_LOOP_SUPERVISED").is_some_and(|v| v == "1")
    {
        return None;
    }
    let sid = input["session_id"].as_str().filter(|sid| !sid.is_empty())?;
    let key = format!("claude:{sid}");
    let transcript = input["transcript_path"]
        .as_str()
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let mut places: Vec<PathBuf> = env::var_os("CLAUDE_PROJECT_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .into_iter()
        .collect();
    places.extend(input["cwd"].as_str().map(PathBuf::from));
    let root = places
        .iter()
        .find_map(|place| project_of(place, &key))
        .or_else(|| {
            transcript
                .as_deref()
                .map(transcript_dirs)
                .unwrap_or_default()
                .iter()
                .find_map(|place| project_of(place, &key))
        })?;
    let parts = transcript
        .as_deref()
        .and_then(|path| talk::exchanges(path).ok())
        .unwrap_or_default();
    let shown = crate::quote(&crate::path_bytes(&root), false);
    let last = format!(
        "Before your next answer, run cd {} && blt-loop navigate load --days 2 and read the file it names, whole.",
        String::from_utf8_lossy(&shown)
    );
    Some(line_of(&context(&parts, &last)))
}

pub(crate) fn run(args: &[std::ffi::OsString]) -> io::Result<u8> {
    if args.first().is_some_and(|arg| arg == "compact")
        && args[1..].iter().any(|arg| arg == "--help" || arg == "-h")
    {
        let usage = crate::help::usage_for_hook();
        io::stdout().write_all(format!("{usage}\n").as_bytes())?;
        return Ok(0);
    }
    if args.len() != 1 || args[0] != "compact" {
        io::stderr().write_all(b"blt-loop: usage: blt-loop hook compact\n")?;
        return Ok(2);
    }
    std::panic::set_hook(Box::new(|_| {}));
    let line = std::panic::catch_unwind(|| {
        let mut raw = Vec::new();
        io::stdin().read_to_end(&mut raw).ok()?;
        compact_text(&serde_json::from_slice::<Value>(&raw).ok()?)
    });
    if let Ok(Some(line)) = line {
        let mut out = io::stdout().lock();
        let _ = out.write_all(line.as_bytes());
        let _ = out.write_all(b"\n");
        let _ = out.flush();
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: usize = 9_000;

    const LAST: &str = "Before your next answer, run cd /p && blt-loop navigate load --days 2 and read the file it names, whole.";

    fn part(time: &str, kind: Kind, text: &str) -> Exchange {
        Exchange {
            time: time.to_string(),
            kind,
            text: text.to_string(),
        }
    }

    fn checked(parts: &[Exchange]) -> String {
        let line = line_of(&context(parts, LAST));
        assert!(line.chars().count() <= MAX, "{}", line.chars().count());
        let value: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["hookSpecificOutput"]["hookEventName"], "SessionStart");
        assert!(line.starts_with(
            "{\"hookSpecificOutput\":{\"hookEventName\":\"SessionStart\",\"additionalContext\":\""
        ));
        value["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn no_parts_gives_the_frame_and_the_instruction() {
        assert_eq!(checked(&[]), format!("{FRAME}\n{LAST}"));
    }

    #[test]
    fn parts_go_oldest_first_from_the_newest_back() {
        let parts = [
            part("10:00", Kind::Person, &"old ".repeat(3000)),
            part("10:01", Kind::Navigator(None), "middle"),
            part("10:02", Kind::Person, "newest"),
        ];
        let text = checked(&parts);
        assert_eq!(
            text,
            format!("{FRAME}\n## 10:01 navigator\nmiddle\n\n## 10:02 person\nnewest\n\n{LAST}")
        );
    }

    #[test]
    fn a_multi_byte_text_at_the_limit_stays_whole() {
        let empty = line_of(&context(&[], LAST)).chars().count();
        let head = escaped("\n## 10:00 person\n") + escaped("\n");
        let fits = MAX - empty - head;
        let words = "ż".repeat(fits);
        let text = checked(&[part("10:00", Kind::Person, &words)]);
        assert!(
            text.contains(&format!("## 10:00 person\n{words}\n")),
            "{text}"
        );
        assert_eq!(
            line_of(&context(&[part("10:00", Kind::Person, &words)], LAST))
                .chars()
                .count(),
            MAX
        );
        let over = format!("{words}ż");
        let text = checked(&[part("10:00", Kind::Person, &over)]);
        assert!(text.contains("## 10:00 person\n[cut]\n"), "{text}");
    }

    #[test]
    fn one_long_part_keeps_its_heading_and_end() {
        let words = format!("START{}END", "x".repeat(20_000));
        let line = line_of(&context(
            &[part("09:00", Kind::Navigator(None), &words)],
            LAST,
        ));
        assert_eq!(line.chars().count(), MAX);
        let text = checked(&[part("09:00", Kind::Navigator(None), &words)]);
        assert!(text.contains("## 09:00 navigator\n[cut]\nxxx"), "{text}");
        assert!(text.contains("xEND\n"), "{text}");
        assert!(!text.contains("START"), "{text}");
        assert!(text.ends_with(LAST), "{text}");
    }

    #[test]
    fn escapes_count_against_the_limit() {
        let words: String = "\"\\\u{1}\n\t".repeat(4_000);
        let text = checked(&[
            part("08:00", Kind::Person, "older"),
            part("08:01", Kind::Person, &words),
        ]);
        assert!(text.contains("## 08:01 person\n[cut]\n"), "{text:.200}");
        assert!(!text.contains("older"));
        let small: String = "\"\\".repeat(100);
        let text = checked(&[
            part("08:00", Kind::Person, "older"),
            part("08:01", Kind::Person, &small),
        ]);
        assert!(
            text.contains(&format!("## 08:01 person\n{small}\n")),
            "{text}"
        );
        assert!(text.contains("older"));
    }
}

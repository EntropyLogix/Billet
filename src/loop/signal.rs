use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SignalMode {
    Off,
    Bell,
    All,
}

impl SignalMode {
    pub(crate) fn parse(value: Option<&str>) -> SignalMode {
        match value {
            Some("all") => SignalMode::All,
            Some("bell") => SignalMode::Bell,
            _ => SignalMode::Off,
        }
    }
}

#[cfg(unix)]
fn message(issue: &str, detail: &str) -> String {
    format!("{issue}: {detail}")
}

#[cfg(target_os = "macos")]
fn applescript_quote(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(target_os = "macos")]
fn notification(issue: &str, detail: &str) -> Option<(PathBuf, Vec<String>)> {
    let program = crate::on_path("osascript", None)?;
    let script = format!(
        "display notification \"{}\" with title \"blt-loop\"",
        applescript_quote(&message(issue, detail))
    );
    Some((program, vec!["-e".to_string(), script]))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn notification(issue: &str, detail: &str) -> Option<(PathBuf, Vec<String>)> {
    let program = crate::on_path("notify-send", None)?;
    Some((
        program,
        vec!["blt-loop".to_string(), message(issue, detail)],
    ))
}

#[cfg(not(unix))]
fn notification(_issue: &str, _detail: &str) -> Option<(PathBuf, Vec<String>)> {
    None
}

fn send(mode: SignalMode, issue: &str, detail: &str) {
    if mode == SignalMode::Off {
        return;
    }
    let mut err = io::stderr().lock();
    let _ = err.write_all(b"\x07");
    let _ = err.flush();
    drop(err);
    if mode != SignalMode::All {
        return;
    }
    let Some((program, args)) = notification(issue, detail) else {
        return;
    };
    let _ = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub(crate) fn question(mode: SignalMode, issue: &str, question: &str) {
    send(
        mode,
        issue,
        &format!("question for the person in {question}"),
    );
}

pub(crate) fn stop(mode: SignalMode, issue: &str) {
    send(mode, issue, "stop for the person");
}

pub(crate) fn ended(mode: SignalMode, issue: &str) {
    send(mode, issue, "cruise run ended");
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::applescript_quote;

    #[test]
    fn applescript_quote_escapes_quotes_and_backslashes() {
        assert_eq!(
            applescript_quote("a \"quote\" and \\ and\nnewline"),
            "a \\\"quote\\\" and \\\\ and newline"
        );
    }
}

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[cfg(unix)]
fn message(issue: &str, question: &str) -> String {
    format!("{issue}: question for the person in {question}")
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
fn notification(issue: &str, question: &str) -> Option<(PathBuf, Vec<String>)> {
    let program = crate::on_path("osascript", None)?;
    let script = format!(
        "display notification \"{}\" with title \"blt-loop\"",
        applescript_quote(&message(issue, question))
    );
    Some((program, vec!["-e".to_string(), script]))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn notification(issue: &str, question: &str) -> Option<(PathBuf, Vec<String>)> {
    let program = crate::on_path("notify-send", None)?;
    Some((
        program,
        vec!["blt-loop".to_string(), message(issue, question)],
    ))
}

#[cfg(not(unix))]
fn notification(_issue: &str, _question: &str) -> Option<(PathBuf, Vec<String>)> {
    None
}

pub(crate) fn question(issue: &str, question: &str) {
    let mut err = io::stderr().lock();
    let _ = err.write_all(b"\x07");
    let _ = err.flush();
    let Some((program, args)) = notification(issue, question) else {
        return;
    };
    let _ = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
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

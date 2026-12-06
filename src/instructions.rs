use crate::store;
use std::fs;
use std::path::Path;

macro_rules! text {
    ($heading:literal) => {
        concat!(
            $heading,
            "\n\n",
            "This project uses `blt`. Do not keep task lists in other Markdown or TODO files. Use your todo or plan tool only for the steps of this task. Record in `blt` all work that must outlive this session.\n",
            "If `blt` is not installed, ask a person to install it (https://github.com/EntropyLogix/Billet#install).\n\n",
            "- `blt ready` lists approved work that is ready to do. `blt show ID` reads one issue. Work only within its description. Use the printed ID (for example `B12`) in commands and messages. A person may give only the number (`12`).\n",
            "- Claim before work: `blt claim ID --by NAME`. NAME is your role or session name, not the account or machine name. Use `--force` only when a person allows it for that issue.\n",
            "- Submit finished work with `blt review ID --summary TEXT`. People approve, revise, return for rework, and close issues, unless a person lets you do it for that issue.\n",
            "- If a person asked for an issue or agreed to it, add it with `blt add TITLE --body TEXT`. Work you found yourself is a proposal: add it with `blt add TITLE --body TEXT --proposed` and put a `blt note ID TEXT` on the issue where you found it.\n",
            "- The issue description is the contract. When decisions change, rewrite it with `blt update ID --body - --if-version V`; do not add to its end. Before the update, run `blt show ID` again, after your own claim and notes. V is its `Version:` line. Make your change on the description in that output, and keep changes by others. If the update is refused, read the issue again and make your change on the new text. Put long reports in the `Documents:` directory from `blt show ID`, not in other directories.\n",
            "- Keep large work in one issue and put its steps in that issue's documents, not in new issues. Work that must be done before your issue is a blocker when it has its own issue or is outside your issue. If it has no issue, add one with `blt add TITLE --body TEXT --proposed`. Then run `blt dep add ID BLOCKER` (ID waits for BLOCKER), put a `blt note` on your issue, and run `blt unclaim ID`. A closed blocker no longer blocks, but the link stays. Use `blt dep rm` only to undo your own mistake, with a note.\n",
            "- If you stop, leave a `blt note`. Run `blt unclaim ID` if you will not continue.\n",
            "- Project facts are below. Read them with `blt recall [TOPIC]`; record lasting facts with `blt remember TOPIC TEXT`; remove facts no longer true with `blt forget TOPIC`. Keep personal preferences in your own memory.\n",
            "- If `blt ready` warns or lists nothing, run `blt check` and tell a person. Do not remove dependencies or approve proposals to unblock work.\n"
        )
    };
}

pub(crate) const WORKFLOW: &str = text!("Billet workflow");
pub(crate) const MCP_INSTRUCTIONS: &str = "Use these MCP tools, not `blt` in a shell. Each tool does what the `blt` command of the same name does. If a person refuses a call, do not retry it in a shell.";
const LINE: &str = "This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): if the `blt` workflow is not already in your context, run `blt start` and follow its rules; if `blt` is missing, ask a person to install it.";
const OLD_LINE: &str = "This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): run `blt start` before you begin and follow its rules; if `blt` is missing, ask a person to install it.";

fn bare(line: &str) -> &str {
    line.strip_suffix('\n')
        .unwrap_or(line)
        .trim_end_matches('\r')
}

fn has(text: &str, wanted: &str) -> bool {
    text.split_inclusive('\n').any(|line| bare(line) == wanted)
}

fn present(text: &str) -> bool {
    has(text, LINE) || has(text, OLD_LINE)
}

pub(crate) fn update(text: &str) -> Option<String> {
    if has(text, LINE) {
        if !has(text, OLD_LINE) {
            return None;
        }
        return Some(
            text.split_inclusive('\n')
                .filter(|line| bare(line) != OLD_LINE)
                .collect(),
        );
    }
    if has(text, OLD_LINE) {
        return Some(
            text.split_inclusive('\n')
                .map(|line| {
                    let body = bare(line);
                    if body == OLD_LINE {
                        format!("{LINE}{}", &line[body.len()..])
                    } else {
                        line.to_string()
                    }
                })
                .collect(),
        );
    }
    let newline = if text.as_bytes().windows(2).any(|b| b == b"\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut out = text.to_string();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push_str(newline);
        }
        if !out.ends_with(format!("{newline}{newline}").as_str()) {
            out.push_str(newline);
        }
    }
    out.push_str(LINE);
    out.push_str(newline);
    Some(out)
}

pub(crate) fn problem(root: &Path) -> Option<(String, &'static str)> {
    let path = root.join("AGENTS.md");
    let missing = || {
        Some((
            "Billet instructions are missing".to_string(),
            "run `blt init` to add the instructions",
        ))
    };
    match store::metadata_cause(&path, false) {
        Err(e) => Some((e, "fix AGENTS.md by hand")),
        Ok(None) => missing(),
        Ok(Some(_)) => match fs::read_to_string(&path) {
            Err(e) => Some((format!("cannot read: {e}"), "fix AGENTS.md by hand")),
            Ok(text) if present(&text) => None,
            Ok(_) => missing(),
        },
    }
}

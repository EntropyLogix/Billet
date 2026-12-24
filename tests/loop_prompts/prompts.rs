use super::{manifest, recipe};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Output(&'static str, usize, &'static str);

type Fields<'a> = &'a [(&'a str, &'a str)];

const BLT: &str = "cd <case>/work && blt";
const LOOP: &str = "blt-loop";
const CLOSE: &str = "cd <case>/work && blt-loop close B1";
const FINISH: &str = "cd <case>/work && blt-loop close B1 --finish --summary TEXT";
const DESIGN: Output = Output("design/lifecycle", 0, "stdout");
const EXTRA: Output = Output("audit/review-checkout", 2, "stdout");
const BRANCH_CLOSE: Output = Output("close/branch", 0, "stdout");
const ARCHIVE: Output = Output("archive/lifecycle", 0, "stdout");
const DESIGN_DOC: Output = Output("design/lifecycle", 0, "work/.blt/docs/100000000a/design.md");
const FLOW: Output = Output("flow/forms", 0, "stdout");
const SKILL_PATHS: Output = Output("config/json-encoding", 0, "stdout");

struct Snapshots {
    omit: Option<Output>,
}

impl Snapshots {
    fn output(&self, output @ Output(case, call, target): Output) -> Result<String, String> {
        if self.omit == Some(output) {
            return Err(format!("{case} call {call} has no {target}"));
        }
        let dir = manifest().join("tests/snapshots/loop").join(case);
        let expected: Value = serde_json::from_slice(
            &fs::read(dir.join("expected.json")).map_err(|err| err.to_string())?,
        )
        .map_err(|err| format!("{case}: {err}"))?;
        let output = &expected[call];
        let value = match target {
            "stdout" | "stderr" => &output[target],
            path => &output["files"][path]["file"],
        };
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{case} call {call} has no {target}"))
    }
}

fn fill(source: &str, fields: Fields<'_>) -> Result<String, String> {
    let mut rendered = String::new();
    let mut rest = source;
    while let Some((before, tail)) = rest.split_once("{{") {
        let (field, after) = tail.split_once("}}").ok_or("unclosed field")?;
        let value = fields
            .iter()
            .find_map(|(name, value)| (*name == field).then_some(*value))
            .ok_or_else(|| format!("no snapshot value for {{{{{field}}}}}"))?;
        rendered.push_str(before);
        rendered.push_str(value);
        rest = after;
    }
    rendered.push_str(rest);
    Ok(rendered)
}

fn source_files(root: &Path) -> Vec<PathBuf> {
    let mut names = vec![PathBuf::from("README.md"), PathBuf::from("SKILL.md")];
    for group in ["roles", "templates"] {
        for entry in fs::read_dir(root.join(group)).unwrap() {
            let entry = entry.unwrap();
            if entry.path().extension().is_some_and(|ext| ext == "md") {
                names.push(Path::new(group).join(entry.file_name()));
            }
        }
    }
    names.sort();
    names
}

fn role(name: &str) -> Option<(Output, Fields<'static>)> {
    let witness: (Output, Fields<'static>) = match name {
        "architect" => (
            Output("design/lifecycle", 2, "stdout"),
            &[
                ("ID", "B1"),
                ("BLT", BLT),
                ("DOCUMENT", ".blt/docs/100000000a/architecture.md"),
            ],
        ),
        "archive-audit" => (
            Output("archive/lifecycle", 3, "stdout"),
            &[("BLT", BLT), ("LOOP", LOOP)],
        ),
        "archivist" => (ARCHIVE, &[("BLT", BLT)]),
        "audit" => (
            EXTRA,
            &[
                ("ID", "B1"),
                ("ROUND", "01"),
                ("REPORT", ".blt/docs/100000000a/review/round-01/audit-3.md"),
                ("LOOP", LOOP),
            ],
        ),
        "auditing" => (EXTRA, &[("AUDITOR", "3")]),
        "brainstorm" => (Output("navigate/start", 9, "stdout"), &[("LOOP", LOOP)]),
        "closer-branch" => (
            BRANCH_CLOSE,
            &[
                ("WORKTREE", "<case>/code"),
                ("BRANCH", "b1"),
                ("MAIN", "<case>/work"),
                ("MAIN_BRANCH", "main"),
                ("CLOSE_COMMAND", CLOSE),
                ("FINISH", FINISH),
            ],
        ),
        "closer-main" => (
            Output("close/main", 0, "stdout"),
            &[
                ("MAIN", "<case>/work"),
                ("MAIN_BRANCH", "main"),
                ("CLOSE_COMMAND", CLOSE),
                ("FILES", "code.txt new.txt"),
                ("FINISH", FINISH),
            ],
        ),
        "closer" => (
            BRANCH_CLOSE,
            &[
                ("ID", "B1"),
                ("ROUND", "01"),
                ("WORKTREE", "<case>/code"),
                ("BRANCH", "b1"),
                ("MAIN_BRANCH", "main"),
                ("LOOP", LOOP),
                ("BLT", BLT),
            ],
        ),
        "common" => (DESIGN, &[("ID", "B1"), ("BLT", BLT), ("LOOP", LOOP)]),
        "config" => (
            Output("config/forms", 0, "stdout"),
            &[
                ("CONFIG", ".blt/config.json"),
                ("LOOP_FILE", "<case>/xdg/config/blt/loop.json"),
                ("LOCAL_LOOP_FILE", ".blt/loop.json"),
                ("BLT", BLT),
                ("LOOP", LOOP),
            ],
        ),
        "compact" => (Output("navigate/compact", 0, "stdout"), &[("LOOP", LOOP)]),
        "contract-audit" => (
            Output("design/lifecycle", 4, "stdout"),
            &[("ID", "B1"), ("BLT", BLT)],
        ),
        "designer" => (
            DESIGN,
            &[
                ("ID", "B1"),
                ("BLT", BLT),
                ("DOCUMENT", ".blt/docs/100000000a/design.md"),
            ],
        ),
        "gate" => (
            Output("audit/review-checkout", 11, "stdout"),
            &[
                ("ID", "B7"),
                ("ROUND", "01"),
                ("BLT", BLT),
                ("LOOP", LOOP),
                (
                    "REPORT",
                    ".blt/docs/70000000a7/review/round-01/audit-gate.md",
                ),
                (
                    "DECISION",
                    ".blt/docs/70000000a7/review/round-01/decision.md",
                ),
            ],
        ),
        "dev" => (
            Output("dev/checkout", 7, "stdout"),
            &[
                ("ID", "B4"),
                ("ROUND", "02"),
                ("BLT", BLT),
                ("LOOP", LOOP),
                ("WORKTREE", "<case>/work"),
                (
                    "DECISION",
                    ".blt/docs/400000000d/review/round-01/decision.md",
                ),
                ("HANDOFF", ".blt/docs/400000000d/review/round-02/handoff.md"),
            ],
        ),
        "invoke-off" => (Output("invoke/files", 1, "stdout"), &[("LOOP", LOOP)]),
        "invoke" => (Output("invoke/files", 4, "stdout"), &[("LOOP", LOOP)]),
        "lead" => (
            Output("audit/review-checkout", 4, "stdout"),
            &[
                ("ID", "B2"),
                ("ROUND", "02"),
                ("BLT", BLT),
                ("LOOP", LOOP),
                (
                    "REPORT",
                    ".blt/docs/200000000b/review/round-02/audit-lead.md",
                ),
                ("HANDOFF", ".blt/docs/200000000b/review/round-02/handoff.md"),
                (
                    "DECISION",
                    ".blt/docs/200000000b/review/round-02/decision.md",
                ),
            ],
        ),
        "navigator" => (
            Output("navigate/start", 0, "stdout"),
            &[("BLT", BLT), ("LOOP", LOOP)],
        ),
        "supervised-role" => (Output("dev/checkout", 3, "stdout"), &[]),
        "supervisor" => (
            Output("work/profile", 1, "stdout"),
            &[("ID", "B1"), ("BLT", BLT), ("LOOP", LOOP)],
        ),
        _ => return None,
    };
    Some(witness)
}

fn template(name: &str) -> Option<(Output, Fields<'static>)> {
    let witness: (Output, Fields<'static>) = match name {
        "architecture" => (
            Output(
                "design/lifecycle",
                2,
                "work/.blt/docs/100000000a/architecture.md",
            ),
            &[("ID", "B1")],
        ),
        "audit" => (
            Output(
                "audit/review-checkout",
                2,
                "work/.blt/docs/100000000a/review/round-01/audit-3.md",
            ),
            &[("ID", "B1"), ("ROUND", "01"), ("AUDITOR", "3")],
        ),
        "contract-audit" => (
            Output(
                "design/lifecycle",
                4,
                "work/.blt/docs/100000000a/contract-audit.md",
            ),
            &[("ID", "B1")],
        ),
        "decision" => (
            Output(
                "audit/review-checkout",
                0,
                "work/.blt/docs/100000000a/review/round-01/decision.md",
            ),
            &[("ID", "B1"), ("ROUND", "01")],
        ),
        "design" => (DESIGN_DOC, &[("ID", "B1")]),
        "handoff" => (
            Output(
                "dev/checkout",
                3,
                "work/.blt/docs/100000000a/review/round-01/handoff.md",
            ),
            &[("ID", "B1"), ("ROUND", "01"), ("LOOP", LOOP)],
        ),
        _ => return None,
    };
    Some(witness)
}

fn headings(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| {
            let rest = line.trim_start_matches('#');
            rest.len() < line.len() && (rest.is_empty() || rest.starts_with([' ', '\t']))
        })
        .collect()
}

fn summary(source: &str, snapshots: &Snapshots) -> Result<bool, String> {
    let archive_stdout = snapshots.output(ARCHIVE)?;
    let bad = snapshots.output(Output("archive/refusals", 14, "stderr"))?;
    let finished = snapshots.output(Output("archive/lifecycle", 1, "stdout"))?;
    let dir = manifest().join("tests/snapshots/loop/archive/lifecycle");
    let recipe = recipe::load(&dir.join("recipe.json"))?;
    let checked = recipe.calls[1]
        .setup
        .iter()
        .find_map(|step| match step {
            recipe::Step::Write { path, bytes }
                if path == "work/.blt/docs/500000000e/summary.md" =>
            {
                std::str::from_utf8(bytes).ok()
            }
            _ => None,
        })
        .ok_or("no summary in the archive recipe")?;
    let good = fill(source, &[("ID", "B5")])?;
    let bad_heading = fill(source, &[("ID", "B1")])?;
    let first = bad_heading.lines().next().ok_or("no summary title")?;
    Ok(archive_stdout.contains(source)
        && finished.lines().any(|line| line == "B5: archived")
        && bad.contains(&format!(
            "must begin with \"{first}\" and have only the template headings"
        ))
        && headings(&good) == headings(checked))
}

fn matched(name: &str, source: &str, snapshots: &Snapshots) -> Result<bool, String> {
    if let Some(name) = name
        .strip_prefix("roles/")
        .and_then(|p| p.strip_suffix(".md"))
        && let Some((output, fields)) = role(name)
    {
        let actual = snapshots.output(output)?;
        let want = fill(source, fields)?;
        return Ok(actual
            .match_indices(&want)
            .any(|(i, _)| !want.is_empty() && (i == 0 || actual.as_bytes()[i - 1] == b'\n')));
    }
    if let Some(name) = name
        .strip_prefix("templates/")
        .and_then(|p| p.strip_suffix(".md"))
        && let Some((output, fields)) = template(name)
    {
        let actual = snapshots.output(output)?;
        let want = fill(source, fields)?;
        if name == "handoff" {
            return Ok(actual
                == want.replacen(
                    "\nFingerprint:",
                    "\nWorktree: <case>/work\nBranch: main\nFingerprint:",
                    1,
                ));
        }
        return Ok(actual == want);
    }
    match name {
        "README.md" => {
            let (_, section) = source
                .split_once("\n## The loop\n")
                .ok_or("no loop section")?;
            let (body, _) = section
                .split_once("\n## ")
                .ok_or("no end of loop section")?;
            let body = format!("{}\n", body.trim_start_matches('\n'));
            Ok(snapshots.output(FLOW)? == fill(&body, &[])?)
        }
        "SKILL.md" => {
            fill(source, &[])?;
            let actual = snapshots.output(SKILL_PATHS)?;
            Ok([
                ".claude",
                ".agents",
                ".gemini/antigravity-cli",
                ".gemini/config",
            ]
            .iter()
            .all(|dir| actual.contains(&format!("<home>/{dir}/skills/blt-loop/SKILL.md"))))
        }
        "roles/receive-audit.md" => {
            let actual = snapshots.output(Output(
                "receive-audit/accepted-and-cache",
                0,
                "receive-codex.prompt",
            ))?;
            let prefix = format!(
                "{}\n\nRole: audit-2\n",
                fill(source, &[])?.trim_end_matches('\n')
            );
            Ok(actual.starts_with(&prefix))
        }
        "roles/supervised.md" => {
            let actual = snapshots.output(Output(
                "session/git-failure-after-start",
                0,
                "xdg/state/blt-loop/1111111111111111/c00000000001/sessions/01/supervised",
            ))?;
            Ok(actual
                == fill(
                    source,
                    &[
                        ("ID", "B1"),
                        (
                            "DOCUMENT",
                            ".blt/docs/c00000000001/questions/01-designer.md",
                        ),
                    ],
                )?)
        }
        "templates/summary.md" => summary(source, snapshots),
        _ => Err("no snapshot case".into()),
    }
}

fn check(name: &str, source: &str, snapshots: &Snapshots) -> Result<(), String> {
    match matched(name, source, snapshots) {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("loop/{name}: text not found in the snapshot case")),
        Err(err) => Err(format!("loop/{name}: {err}")),
    }
}

#[test]
fn all_prompt_sources_have_snapshot_output() {
    let dir = manifest().join("loop");
    let snapshots = Snapshots { omit: None };
    let failures: Vec<_> = source_files(&dir)
        .iter()
        .filter_map(|path| {
            let name = path.to_string_lossy().replace('\\', "/");
            let source = fs::read_to_string(dir.join(path)).unwrap();
            check(&name, &source, &snapshots).err()
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn prompt_coverage_rejects_missing_witnesses() {
    let dir = manifest().join("loop");
    for (name, output) in [
        ("roles/designer.md", DESIGN),
        (
            "roles/supervised-role.md",
            Output("dev/checkout", 3, "stdout"),
        ),
        ("templates/design.md", DESIGN_DOC),
        ("SKILL.md", SKILL_PATHS),
        ("README.md", FLOW),
    ] {
        let source = fs::read_to_string(dir.join(name)).unwrap();
        let baseline = Snapshots { omit: None };
        check(name, &source, &baseline).unwrap();
        let mutant = Snapshots { omit: Some(output) };
        let err = check(name, &source, &mutant).unwrap_err();
        assert!(err.contains(&format!("loop/{name}:")), "{err}");
    }
    let source = fs::read_to_string(dir.join("roles/designer.md")).unwrap();
    let mutant = source.replacen("{{DOCUMENT}}", "{{UNRECORDED}}", 1);
    assert_ne!(source, mutant);
    let err = check("roles/designer.md", &mutant, &Snapshots { omit: None }).unwrap_err();
    assert!(
        err.contains("no snapshot value for {{UNRECORDED}}"),
        "{err}"
    );
}

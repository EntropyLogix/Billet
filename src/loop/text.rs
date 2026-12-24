use std::io::{self, Write};

pub const USAGE: &str = r#"Usage:
  blt-loop dev ID                 developer: implement or fix
  blt-loop audit ID               contract auditor on open issues, lead auditor on review
  blt-loop audit ID --extra [N]   extra auditor N (the next free one without N)
  blt-loop audit ID --gate        gate auditor: first audit of a round; cannot accept
  blt-loop audit ID...            archive auditor: check uncommitted archive summaries
  blt-loop design ID              designer: design what the user sees
  blt-loop arch ID                architect: write the contract
  blt-loop close ID               closer: integrate and close an accepted issue
  blt-loop close ID...            closer: commit uncommitted issue archives
  blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]
                                  person, or navigator with --by navigator
                                  when the work contract allows: accept a
                                  round without audit, or start a round for
                                  code changed after acceptance
  blt-loop contribute ID [--force]
                                  contributor: send a closed fork issue
                                  to upstream as a pull request;
                                  --force: do not stop for files that
                                  look like secrets
  blt-loop sync                   take new upstream work into main; give
                                  new numbers to fork-only issues
  blt-loop receive [N] [--no-audit|--audit-only]
                                  owner: list open fork pull requests with
                                  no N, or review and take pull request N;
                                  --audit-only: audit and report only;
                                  --no-audit: take without audit, only
                                  when the person said so
  blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]
                                  supervisor: run the whole loop for one issue
                                  in one background engine;
                                  --profile NAME: that profile for the new run;
                                  else the default of your agent (loop file);
                                  --role ROLE=NAME[,NAME...]: role entries from
                                  named agents in the loop file (repeat per role);
                                  --profile and --role apply only to the IDs of
                                  the same command;
                                  N limits contract audits and review rounds,
                                  each on its own (default: "rounds" of the
                                  profile, else 3)
  blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT
                                  answer a stop of a run: prepare, rework,
                                  one-more-round, one-more-audit, go-to-dev,
                                  again or stop
  blt-loop archive ID...          archivist: sum up closed issues, remove other docs
  blt-loop config [--show]        configurator: the project's worktrees and
                                  the agent and model of each role;
                                  with --show, only print the settings
  blt-loop status [ID [ROUND]]    rounds, verdicts, and the next step;
                                  with no ID, the loops that wait for the
                                  person, with the question file;
                                  with ROUND, that round's verdicts and findings
  blt-loop stats [--by agent|role|issue] [--json]
                                  round stats by agent, role or issue
  blt-loop report ID              run summary: sessions, time, tokens
  blt-loop navigate               navigator: long session with the person;
                                  keeps decisions and open threads in notes
  blt-loop flow                   the review loop, step by step
  blt-loop fingerprint            code fingerprint for a handoff

Internal forms, for agents, not for people:
    blt-loop archive --finish ID...
    blt-loop close ID --finish [--summary TEXT]
    blt-loop close ID --rebase
    blt-loop close ID --approve-conflict KEY
    blt-loop close ID --finish-conflict [--summary TEXT]
    blt-loop close ID --check-base
    blt-loop close ID --gates-passed CHECK
    blt-loop invoke
    blt-loop session start ID ROLE [--extra N]
    blt-loop session one ID ROLE [--extra [N]] [--profile NAME] [--role ROLE=NAME[,NAME...]]...
    blt-loop session start ID audit --gate
    blt-loop session one ID audit --gate [--profile NAME] [--role ROLE=NAME[,NAME...]]...
                                  ROLE: design, arch, dev, audit, gate or close
                                  --gate: the gate auditor, same as ROLE gate
    blt-loop session wait ID [--timeout SECONDS]
    blt-loop session answer ID QUESTION-FILE
    blt-loop session stop ID
    blt-loop session probe AGENT MODEL EFFORT
    blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]]
                                  navigator: run the loop in one background
                                  engine; waits, prints events, stops and
                                  Next; --profile and --role apply to the IDs
                                  of this command; --parallel N runs up to N
                                  issues at the same time; --rounds N sets the
                                  limits; --allow-peak allows peak hours for
                                  one run; --wait waits until there is a
                                  reason to return; --wake sets the minutes
                                  (default 50) or off
    blt-loop navigate cruise stop [ID...]
                                  navigator: stop the running sessions of
                                  those issues and take them out of the run
    blt-loop navigate make
    blt-loop navigate place DIR
    blt-loop navigate shared DIR
    blt-loop navigate shared --no
    blt-loop navigate channel
    blt-loop navigate channel DIR
    blt-loop navigate channel --no
    blt-loop navigate listen start|always
    blt-loop navigate talk ask|free
    blt-loop navigate say [--wake NAME[,NAME...]|all] [--] TEXT
    blt-loop navigate inbox [--wait]
    blt-loop navigate commit
    blt-loop navigate chapter NAME TEXT
    blt-loop navigate use CHAPTER
    blt-loop navigate topic [CHAPTER.]TOPIC [TEXT]
    blt-loop navigate decide [CHAPTER.]TOPIC TEXT [--replaces N]
    blt-loop navigate open [CHAPTER.]TOPIC TEXT
    blt-loop navigate done [CHAPTER.]THREAD
    blt-loop navigate show [CHAPTER.]TOPIC [--history]
    blt-loop navigate show chapter CHAPTER [--history]
    blt-loop navigate find TEXT [--full]
    blt-loop navigate find -- TEXT [--full]
    blt-loop navigate brainstorm [--history]
    blt-loop navigate brainstorm [CHAPTER.]TOPIC [--save]
    blt-loop navigate show brainstorm [CHAPTER.]TOPIC [DATE]
    blt-loop navigate close brainstorm [CHAPTER.]TOPIC SUMMARY
    blt-loop navigate reopen brainstorm [CHAPTER.]TOPIC [DATE]
    blt-loop navigate remove brainstorm [CHAPTER.]TOPIC [DATE]
    blt-loop navigate close chapter CHAPTER SUMMARY
    blt-loop navigate close topic [CHAPTER.]TOPIC SUMMARY
    blt-loop navigate close decision [CHAPTER.]TOPIC N
    blt-loop navigate close thread [CHAPTER.]THREAD [RESULT]
    blt-loop navigate reopen chapter CHAPTER
    blt-loop navigate reopen topic [CHAPTER.]TOPIC
    blt-loop navigate reopen decision [CHAPTER.]TOPIC N
    blt-loop navigate reopen thread [CHAPTER.]THREAD
    blt-loop navigate remove chapter CHAPTER
    blt-loop navigate remove topic [CHAPTER.]TOPIC
    blt-loop navigate remove decision [CHAPTER.]TOPIC N
    blt-loop navigate remove thread [CHAPTER.]THREAD
    blt-loop navigate move chapter FROM TO
    blt-loop navigate move FROM.TOPIC TO
    blt-loop navigate move decision [FROM.]TOPIC N [TO.]TOPIC
    blt-loop navigate move thread [CHAPTER.]THREAD [CHAPTER.]TOPIC
    blt-loop navigate rename chapter CHAPTER NEW
    blt-loop navigate rename topic [CHAPTER.]TOPIC NEW
    blt-loop navigate load [--full] [--today | --days N | --day YYYY-MM-DD | --all]
                                  navigator: the notes and the talk of the
                                  chosen days in one file to read; no
                                  option: all days; --full: no compact file
    blt-loop navigate load --list
    blt-loop navigate compact [YYYY-MM-DD] [--draft | --write | --drop]
                                  navigator: make a short form of the talk
                                  of one day with the person
    blt-loop hook compact
                                  Claude Code SessionStart hook after a
                                  compaction; prints only in a navigator
                                  session

When the notes have chapters, give the chapter for each topic and thread.
Each edit changes all its files in one step or none.

Run blt-loop inside the project that holds the Billet registry. In a linked
git worktree it uses the main checkout's registry and records the worktree
as the place of the code. When BLT_DIR is set and not empty, it uses the
registry BLT_DIR names, as blt does.
"#;

const README: &str = include_str!("../../loop/README.md");

macro_rules! embed {
    ($($path:literal),* $(,)?) => {
        &[$(include_str!($path)),*]
    };
}

static ROLE_AND_TEMPLATE_TEXTS: &[&str] = embed![
    "../../loop/roles/architect.md",
    "../../loop/roles/archive-audit.md",
    "../../loop/roles/archivist.md",
    "../../loop/roles/auditing.md",
    "../../loop/roles/audit.md",
    "../../loop/roles/brainstorm.md",
    "../../loop/roles/closer-branch.md",
    "../../loop/roles/closer-main.md",
    "../../loop/roles/closer.md",
    "../../loop/roles/common.md",
    "../../loop/roles/compact.md",
    "../../loop/roles/config.md",
    "../../loop/roles/contract-audit.md",
    "../../loop/roles/designer.md",
    "../../loop/roles/dev.md",
    "../../loop/roles/gate.md",
    "../../loop/roles/invoke.md",
    "../../loop/roles/invoke-off.md",
    "../../loop/roles/lead.md",
    "../../loop/roles/navigator.md",
    "../../loop/roles/receive-audit.md",
    "../../loop/roles/supervised-role.md",
    "../../loop/roles/supervised.md",
    "../../loop/roles/supervisor.md",
    "../../loop/templates/architecture.md",
    "../../loop/templates/audit.md",
    "../../loop/templates/contract-audit.md",
    "../../loop/templates/decision.md",
    "../../loop/templates/design.md",
    "../../loop/templates/handoff.md",
    "../../loop/templates/summary.md",
];

pub(crate) fn lines(bytes: &[u8]) -> impl DoubleEndedIterator<Item = &[u8]> {
    bytes
        .strip_suffix(b"\n")
        .unwrap_or(bytes)
        .split(|b| *b == b'\n')
        .filter(move |_| !bytes.is_empty())
}

pub(crate) fn c_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t'..=b'\r')
}

pub fn flow(out: &mut impl Write) -> io::Result<()> {
    let _ = std::hint::black_box(ROLE_AND_TEMPLATE_TEXTS);
    for line in README
        .lines()
        .skip_while(|line| *line != "## The loop")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .skip_while(|line| line.trim_matches([' ', '\t']).is_empty())
    {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

pub(crate) fn write_rendered(
    out: &mut impl Write,
    template: &str,
    fields: &[(&[u8], &[u8])],
) -> io::Result<()> {
    for line in lines(template.as_bytes()) {
        let mut rest = line;
        while let Some(start) = rest.windows(2).position(|pair| pair == b"{{") {
            let Some(stop) = rest[start + 2..].windows(2).position(|pair| pair == b"}}") else {
                break;
            };
            let name = &rest[start + 2..start + 2 + stop];
            match fields.iter().find(|(key, _)| *key == name) {
                Some((_, value)) => {
                    out.write_all(&rest[..start])?;
                    out.write_all(value)?;
                    rest = &rest[start + stop + 4..];
                }
                None => {
                    out.write_all(&rest[..start + 1])?;
                    rest = &rest[start + 1..];
                }
            }
        }
        out.write_all(rest)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

const SUPERVISED_ROLE: &str = include_str!("../../loop/roles/supervised-role.md");

pub(crate) fn role_instructions(
    out: &mut impl Write,
    templates: &[&str],
    fields: &[(&[u8], &[u8])],
) -> io::Result<()> {
    out.write_all(b"\n--- instructions ---\n\n")?;
    for template in templates {
        write_rendered(out, template, fields)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

pub(crate) fn supervised_role_end(
    out: &mut impl Write,
    fields: &[(&[u8], &[u8])],
) -> io::Result<()> {
    if std::env::var_os("BLT_LOOP_SUPERVISED").is_some_and(|value| value == "1") {
        write_rendered(out, SUPERVISED_ROLE, fields)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

pub(crate) fn instructions(
    out: &mut impl Write,
    template: &str,
    fields: &[(&[u8], &[u8])],
) -> io::Result<()> {
    role_instructions(out, &[template], fields)
}

pub(crate) fn render_loop_name(
    self_path: &std::path::Path,
    loop_name: &[u8],
    blt_dir: Option<&[u8]>,
) -> Vec<u8> {
    let self_bytes = crate::path_bytes(self_path);
    let blt_var = blt_dir
        .map(<[u8]>::to_vec)
        .or_else(|| std::env::var_os("BLT_DIR").map(|v| v.as_encoded_bytes().to_vec()));
    let newline =
        self_bytes.contains(&b'\n') || blt_var.as_ref().is_some_and(|v| v.contains(&b'\n'));
    if !newline {
        return loop_name.to_vec();
    }
    let mut call = match &blt_var {
        Some(value) => {
            let mut call = b"BLT_DIR=".to_vec();
            call.extend_from_slice(&crate::quote(value, true));
            call.extend_from_slice(b" exec ");
            call.extend_from_slice(&crate::quote(&self_bytes, true));
            call
        }
        None => {
            let mut call = b"exec env -u BLT_DIR ".to_vec();
            call.extend_from_slice(&crate::quote(&self_bytes, true));
            call
        }
    };
    call.extend_from_slice(b" \"$@\"");
    let mut wrapped = b"blt_loop_line=$(printf \"\\n.\"); ".to_vec();
    wrapped.extend_from_slice(&call);
    let mut out = b"sh -c ".to_vec();
    out.extend_from_slice(&crate::quote(&wrapped, true));
    out.extend_from_slice(b" sh");
    out
}

pub(crate) mod steps {
    use super::{Write, io};

    #[derive(Clone, Debug)]
    pub(crate) struct Step {
        pub name: &'static str,
        pub detail: &'static str,
        pub time: Option<String>,
    }

    impl Step {
        pub(crate) fn new(name: &'static str, detail: &'static str, time: Option<String>) -> Step {
            Step { name, detail, time }
        }
    }

    pub(crate) fn minutes(secs: u64) -> String {
        let minutes = secs / 60;
        let seconds = secs % 60;
        if minutes > 0 && seconds == 0 {
            format!("{minutes} minute{}", if minutes == 1 { "" } else { "s" })
        } else if minutes > 0 {
            format!(
                "{minutes} minute{} {seconds} second{}",
                if minutes == 1 { "" } else { "s" },
                if seconds == 1 { "" } else { "s" }
            )
        } else {
            format!("{seconds} second{}", if seconds == 1 { "" } else { "s" })
        }
    }

    pub(crate) fn limit(secs: u64) -> String {
        format!("up to {}", minutes(secs))
    }

    pub(crate) fn print_list(steps: &[Step]) {
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "Steps:");
        for (index, step) in steps.iter().enumerate() {
            let mut line = format!("  {}. {}", index + 1, step.name);
            if !step.detail.is_empty() || step.time.is_some() {
                line.push_str(" (");
                if !step.detail.is_empty() {
                    line.push_str(step.detail);
                }
                if let Some(time) = &step.time {
                    if !step.detail.is_empty() {
                        line.push_str(", ");
                    }
                    line.push_str(time);
                }
                line.push(')');
            }
            let _ = writeln!(out, "{line}");
        }
        let _ = out.flush();
    }

    pub(crate) fn line(index: usize, total: usize, step: &Step) -> String {
        let mut text = format!("Step {}/{}: {}", index + 1, total, step.name);
        if let Some(time) = &step.time {
            text.push_str(&format!(" ({time})"));
        }
        text
    }

    pub(crate) fn stopped(index: usize, total: usize, step: &Step) -> String {
        format!("Stopped at step {}/{}: {}", index + 1, total, step.name)
    }
}

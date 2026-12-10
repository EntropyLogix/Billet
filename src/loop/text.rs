use std::io::{self, Write};

pub const USAGE: &str = r#"Usage:
  blt-loop dev ID                 developer: implement or fix
  blt-loop audit ID               contract auditor on open issues, lead auditor on review
  blt-loop audit ID --extra [N]   extra auditor N (the next free one without N)
  blt-loop audit ID...            archive auditor: check uncommitted archive summaries
  blt-loop design ID              designer: design what the user sees
  blt-loop arch ID                architect: write the contract
  blt-loop close ID               closer: integrate and close an accepted issue
  blt-loop close ID...            closer: commit uncommitted issue archives
  blt-loop contribute ID [--force]
                                  contributor: send a closed fork issue
                                  to upstream as a pull request;
                                  --force: do not stop for files that
                                  look like secrets
  blt-loop sync                   take new upstream work into main; give
                                  new numbers to fork-only issues
  blt-loop receive N [--no-audit|--audit-only]
                                  owner: review and take a fork pull
                                  request; --audit-only: audit and
                                  report only; --no-audit: take without
                                  audit, only when the person said so
  blt-loop work ID [--profile NAME] [--rounds N]
                                  supervisor: run the whole loop for one issue;
                                  --profile NAME: that profile; else the
                                  default of your agent (loop file);
                                  N limits contract audits and review rounds,
                                  each on its own (default: "rounds" of the
                                  profile, else 3)
  blt-loop archive ID...          archivist: sum up closed issues, remove other docs
  blt-loop config [--show]        configurator: the project's worktrees and
                                  the agent and model of each role;
                                  with --show, only print the settings
  blt-loop status ID [ROUND]      rounds, verdicts, and the next step;
                                  with ROUND, that round's verdicts and findings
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
    blt-loop session one ID ROLE [--extra [N]]
                                  ROLE: design, arch, dev, audit or close
    blt-loop session wait ID [--timeout SECONDS]
    blt-loop session answer ID QUESTION-FILE
    blt-loop session stop ID
    blt-loop session probe AGENT MODEL EFFORT
    blt-loop navigate make
    blt-loop navigate place DIR
    blt-loop navigate chapter NAME TEXT
    blt-loop navigate use CHAPTER
    blt-loop navigate topic [CHAPTER.]NAME
    blt-loop navigate decide [CHAPTER.]TOPIC TEXT
    blt-loop navigate open [CHAPTER.]TOPIC TEXT
    blt-loop navigate done [CHAPTER.]THREAD
    blt-loop navigate show [CHAPTER.]TOPIC
    blt-loop navigate move FROM.TOPIC TO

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
    "../../loop/roles/closer-branch.md",
    "../../loop/roles/closer-main.md",
    "../../loop/roles/closer.md",
    "../../loop/roles/common.md",
    "../../loop/roles/config.md",
    "../../loop/roles/contract-audit.md",
    "../../loop/roles/designer.md",
    "../../loop/roles/dev.md",
    "../../loop/roles/invoke.md",
    "../../loop/roles/invoke-off.md",
    "../../loop/roles/lead.md",
    "../../loop/roles/navigator.md",
    "../../loop/roles/receive-audit.md",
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

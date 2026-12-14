# B129 round 50: questions of the lead

## Question

Round 50 (stage 14 rework) lead audit: accepted, no findings
(`.blt/docs/50887669ec/review/round-50/audit-lead.md`). D1 and D2 of
round 49 are done:
- D1: `README.md:58-59,139-149` says each Cargo install form gives `blt`
  and `blt-loop`, and the skill comes from `loop/install.sh`; no old-tag
  text; `packaging/check-release.sh 1.5.0` passes; no `jq` in the seven
  files.
- D2: `tests/cli.rs:25243-25251` tests a wrong `blt` version next to a
  right `blt-loop`; my mutant (drop the `blt` version compare) fails it
  at `tests/cli.rs:25229`.
All gates pass in my runs: fmt, `git diff --check`, Clippy, Windows
Clippy, `cargo test --locked` 569, `cargo +1.89 test --locked` 569,
`cargo package`, temporary `cargo install` (both programs, 1.5.0).

1. Report 2 (`review/round-50/audit-2.md`) is still "in progress" (only
   the template). Do I wait for it? Advice: yes, wait, then decide with
   it.

Scope points (advice in brackets; no contract change is needed):

2. If report 2 has no findings, the decision is `accepted`: stage 14 is
   accepted. Then you commit stage 14 on the issue branch, return the
   issue with the reason "final audit", and the lead audits the whole
   branch against `main` (Q3, QB). Your checks stay: CI on three systems,
   release trial on `main`, the Git Bash archive install on Windows.
   [yes]
3. `README.md:58-59` tells a crates.io user to run `loop/install.sh`,
   which is not in the crate; the link to the blt-loop section names the
   release archive and a clone. This is the text the round 49 decision
   asked for. [keep]

## Answer

## Answer

1. Report 2 is done now (review/round-50/audit-2.md); decide with it.
2. Yes.
3. Keep.

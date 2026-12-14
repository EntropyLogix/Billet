# Decision: B129, round 50

## Verdict

accepted

## Changes

None. Stage 14 (switch and remove) is accepted with no open findings
(Q3).

D1 and D2 of round 49 are done:
- D1: `README.md:58-59,138-149` names `blt` and `blt-loop` for each Cargo
  install form and `loop/install.sh` for the agent skill; the old-tag
  sentence is gone; `v1.5.0` is only on line 143, the line that
  `packaging/check-release.sh:29` checks; `sh packaging/check-release.sh
  1.5.0` passes; no `jq` in the seven files of Done when 9.
- D2: `tests/cli.rs:25243-25251` (wrong `blt` version next to a
  right-version `blt-loop`); the mutant that drops
  `&& [ "$blt_version" = "blt $version" ]` fails it at
  `tests/cli.rs:25229` (my run and report 2).

All gates pass (my runs; report 2 for most of them): fmt,
`git diff --check`, Clippy, Windows Clippy, `cargo test --locked` 569,
`cargo +1.89 test --locked` 569, `cargo package`, temporary
`cargo install --path . --locked` (both programs, 1.5.0). The navigator's
runs on this fingerprint are green: billet-mac 3 of 3, billet-win (note
2026-12-14 04:48:09). Proof: `audit-lead.md` and `audit-2.md`,
"Verified claims".

Next steps (Q3, QB; no closer): the person commits stage 14 on the issue
branch, then returns the issue with the reason "final audit"; the lead
audits the whole branch against `main`. The person's checks stay: CI on
three systems, release trial on `main`, Git Bash archive install on
Windows. No install from the branch into the person's `PATH`; no push.

## Rejected points

| Point | Reason |
| --- | --- |
| `README.md:58-59` tells a crates.io user to run `loop/install.sh`, which is not in the crate | The person keeps it (answer 3): it is the text the round 49 decision asked for, and the linked blt-loop section names the release archive and a clone. |

## Decided by the person

- Question 1 (`questions/07-lead.md`): report 2 is done (no findings);
  this decision uses it.
- Question 2: yes; stage 14 accepted, then commit, "final audit", and the
  person's checks.
- Question 3: keep the README text.
- No contract point changed.

## Sources

- `blt show B129` (Done when 1, 7, 9, 10; Q3, QB, QD; navigator note
  2026-12-14 04:48:09).
- `review/round-49/decision.md`; `review/round-50/handoff.md`; reports
  `review/round-50/audit-lead.md` and `review/round-50/audit-2.md`.
- My runs: all gates, Windows Clippy, package and temporary install,
  `check-release.sh`, `jq` search, D2 mutant.

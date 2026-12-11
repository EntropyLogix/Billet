# Decision: B129, round 17

## Verdict

changes needed

## Changes

Stage 3 (`navigate`) is accepted with no open findings. The only report
used is `audit-lead.md` of this round. Round 16 D1 is done (test
`tests/cli.rs:37592`; mutant M6 caught; all gates pass). The verdict
starts stage 4 under Q3; it asks for no more stage 3 changes. In night
mode the navigator commits stage 3 on `b129-port-blt-loop-to-rust`
(note of 2026-12-10 21:13:50). Do not start stage 4 before that commit.

### D1 (P2) Stage 4: Loop file, config, invoke

- Change: record the stage 4 goldens from `v1.5.0` before porting, then
  port `config [--show]`, `invoke`, and the reading and checking of the
  loop file and its profiles (architecture stage 4; `v1.5.0` lines
  1044-1080, 1321-1395, 4252-4386), and turn on the hand-off for
  `config` and `invoke`. Keep E5 for the loop file path on Windows
  (`%APPDATA%\blt\loop.json`). New error lines use the 1.5.0 form
  `blt-loop: <message>` plus `Next:` where the command's other refusals
  have one.
- Where: `src/loop/` (for example `src/loop/config.rs`), `loop/bin/loop`
  (hand-off only), `tests/golden/loop/config/**`,
  `tests/golden/loop/invoke/**`, `tests/loop_golden.rs`, and the harness
  in `tests/cli.rs` if needed.
- Done when: recorded goldens cover `config`, `config --show` and
  `invoke` of the 1.5.0 usage, their usage refusals, a success path and
  each kind of refusal, and a missing, a bad and a good loop file
  (with profiles). Each written case has its reason in the handoff. All
  goldens pass against the shell and the Rust hand-off; all CLI tests
  pass with the hand-off on. A mutant for each behavior point of the
  stage is caught by its tests. The README gates,
  `cargo +1.89 test --locked`, and
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass. While night mode lasts, no push and no CI run; when the person
  ends it, a green CI run of the handoff tree on `b129-ci` (run ID and
  commit in `handoff.md`), as in the note of 2026-12-10 12:10:58. No
  install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| `flock` on a folder fails on some file systems | Not reproduced (round 16 and 17 reports, "Not verified"). |
| Loop file lock on `/` when HOME is missing | Not reproduced with two users; short wait only (round 16 and 17 reports, "Not verified"). |

## Decided by the person

No contract point changed. Stage 4 starts only after the commit of
stage 3 (Q3). The macOS and Windows runs of stage 3 wait for the CI
check by hand that the night mode note names.

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (E5, Approach, stage 4);
  `review/round-16/decision.md`; `review/round-17/handoff.md`;
  `review/round-17/audit-lead.md`.

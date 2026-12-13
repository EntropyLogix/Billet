# Decision: B129, round 45

## Verdict

changes needed

## Changes

Stage 13 (`work`, `session`) is not accepted yet. Round 44 D1, D2 and D4
are done; D3 is done on Linux and Windows. Linux gates pass (my runs: fmt,
Clippy, Windows Clippy, `git diff --check`, `cargo test --locked` 577,
`cargo +1.89 test --locked` 577, `tests/cli.rs` with no `blt` 488).
Mutants for D4 and for the `audit` gate on a developer claim are caught.
The only change is the red macOS golden. This is a fix round of stage 13
(Q3): no stage 13a work, no commit, push, CI run or install from the
branch.

### D1 (P1) macOS: `session/git-failure-after-start` passes

- Change: make the case pass on macOS. Today its shell side fails there
  in call 0 at `normalize[2]` (the `tmp=<tmp>/` rule on
  `sessions/01/info`): "rule temp anchor not found". First find, on
  `billet-mac` (`tmp/remote-test.sh`, one run at a time), what the 1.5.0
  shell writes to the `tmp=` line (and `Log:`) there. Then use a means the
  harness already has: skip only the shell side on macOS (G5
  `skip_shell_macos`), or a G4 normalizer rule that covers the macOS form
  of that value. Keep the Rust/hand-off side of the case running on
  macOS. Do not change the recorded Linux bytes. Write the cause and the
  chosen means in the handoff.
- Where: `tests/golden/loop/session/git-failure-after-start/recipe.json`
  (or `tests/loop_golden/normalize.rs` if the normalizer rule is the
  fix).
- Done when: `cargo test --locked` is green on `billet-mac` in the
  navigator's runs after the handoff, with this case run there on the
  Rust side; all goldens still pass on Linux and Windows. (lead-1, 2-1)

For the change: the README gates, `cargo +1.89 test --locked`, Windows
Clippy, and `tests/cli.rs` with no `blt` on `PATH` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, 2-1 "the sandbox and the normalizer use the `TMPDIR` form `/var/folders/...`" (the cause) | Taken as the same finding as lead-1, not as the cause: `tests/loop_golden/sandbox.rs:15-17` makes the case base with `fs::canonicalize`, so `TMPDIR` is already the real path; the `Log:` text in the log is the call output before normalization. The cause is not verified; D1 asks the developer to find it on `billet-mac`. |

## Decided by the person

- Question 1 (`questions/03-lead.md`): report 2 is done; decide with it.
- No contract point changed.

## Sources

- `blt show B129` (Done when 2, 3, 4, 5, Q3, QA, QC; note 2026-12-13
  18:11:42); `architecture.md` (G4, G5, stage 13).
- `review/round-44/decision.md` (D1-D4); `review/round-45/handoff.md`;
  reports `review/round-45/audit-lead.md` and `review/round-45/audit-2.md`.
- `tmp/remote/billet-mac-20261213-{182119,183758,185450}.log`;
  `tmp/remote/billet-win-20261213-182119.log`.
- `git show v1.5.0:loop/bin/loop` (`state_dir` at 7528; session start
  `mktemp -d` and `tmp=` near 8050).
- My runs: all gates, `cargo +1.89 test --locked`, `tests/cli.rs` with no
  `blt`; mutants M1, M2 in a temp clone (removed).

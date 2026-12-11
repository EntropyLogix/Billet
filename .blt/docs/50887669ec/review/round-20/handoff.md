# Handoff: B129, round 20

## Summary

Stage 4 fix D1 is ready for audit. Local gates pass. Stage 5 did not
start.

## Changes

- `src/loop/navigate.rs`: tell an unset `HOME` from an empty one. Show
  empty paths and leave a failed `~/` expansion empty, as in 1.5.0.
- `navigate place` without a loop file path checks the target before
  refusing. It does not write notes if it cannot save their path.
- `tests/golden/loop/navigate/unix-unset-home/`: five calls check exit
  code, stdout, stderr and changed files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: start and topic | `navigate/unix-unset-home` calls 0 and 1 check `Notes:  (default) does not exist` and `the notes directory  does not exist.` with its `Next:` line. Neither writes files. |
| D1: place | Calls 2 and 3 check exit 2 and no file changes. `place /` gives `the file  was not made by blt-loop.` and its `Next:` line. `place notes` gives `cannot write ` with an empty path. |
| D1: make | Call 4 checks `Notes: made ` and `Not committed: index.md, open.md`. It checks the new notes folder, index, open file and topics folder. |
| D1: hand-off and mutant | `cargo test --locked -q --test loop_golden loop_goldens -- --exact` passed in a fresh scratch copy with hand-off replay for ported written cases. With `.or_else(|| Some(Vec::new()))` in `home()`, the same command failed at `navigate/unix-unset-home [handoff] call 0`: `Notes: ~/...` instead of an empty path. The worktree harness did not change. |
| D1: empty HOME | The diff in `src/loop/navigate.rs` leaves `HOME=""` as `Some` with no bytes, so the old path rules still run. This round did not add a separate case for an empty value. |
| Q3 and round 18 D1-D3 | `git status` and the diff from `486d107` show the stage 4 work and this fix, with no stage 5 work. The full tests still pass, including the prior config and invoke cases. |

## Contract notes

- No `Contract notes:` IDs in the role header.
- `navigate/unix-unset-home` is `written` (G3). A Linux probe with
  `git archive v1.5.0 loop` showed shell `HOME: parameter not set`
  lines. The case omits those lines (E1) and the `mv` error for
  `place notes`; it keeps the `blt-loop:` lines. The shell leaves
  `notes/` set up after that failed write. Rust leaves no files, as
  P5 and E3 require all writes to pass or none to take effect.
- No CLI tool shim changes. End-of-port checks wait for their stages.

## Checks run

- `cargo fmt` and `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -q -- -D warnings`: pass.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: pass,
  495 tests each, including 440 CLI tests and all goldens.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -q -- -D warnings`: pass.
- `git diff --check`: pass.
- No macOS or Windows run. No commit, push, CI run or install from
  the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e diff b306bb394022 untracked 9f3a03eccb06

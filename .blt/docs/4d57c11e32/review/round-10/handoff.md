# Handoff: B190, round 10

## Summary

Fixes after round-09: D1 (cruise wait that sees the last close now waits for the run end, in both wait paths) and D2 (tests for the issue read after the close lock in `close ID --finish`, `--rebase`, `--check-base`). No contract, design or architecture change.

## Changes

- D1, `src/loop/engine.rs:985` `cruise_issues_remain`: new shared check. An issue in the queue remains when its run state is not `closed`, `stopped` or `ended`, and its ID is not in the given done list.
- D1, `src/loop/cruise.rs:273-282` (`wait_cruise`): the IDs from `Step: closer ID, ..., closed` lines in the new events are the done list. The issue whose close line is read does not count as remaining while its run state is not yet written. With no other issue remaining, the wait goes on until the end file, and prints the end lines and `Next: none`.
- D1, `src/loop/engine.rs:1241-1270` (`wait_cruise_issue`, the path of `session wait ID` on a cruise issue): this was the path of the failing test `loop_engine_session_wait_restarts_cruise_driver`, not `wait_cruise`. Before, it stopped as soon as the issue's run state was `closed`, before the driver wrote the end. Now, when the issue's run state is final, it stops only if another queue issue remains; else it waits for the end file (the driver restart check stays in the loop). A stop of this issue still stops the wait at once.
- D2, `tests/cli.rs:60023` helper `close_form_reads_issue_again_after_lock_wait`, and tests at `tests/cli.rs:60074`, `:60083`, `:60089`.
- D1 tests: `tests/cli.rs:13436` (one issue: the call that sees the close prints the end), `tests/cli.rs:13463` (two issues: the wait stops at the first close).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `loop_engine_session_wait_restarts_cruise_driver` 180 times, 60 at the same time, no failure | Command: the `cli` test binary with `--exact loop_engine_session_wait_restarts_cruise_driver`, 3 batches of 60 processes at the same time. With only the `wait_cruise` change: 163 pass, 17 fail (`tests/cli.rs:57350`, output ended with `Next: run blt-loop navigate cruise again` and no `Run ended:`). With the `wait_cruise_issue` change: 180 pass, 0 fail. |
| D1: one issue that closes gives `Run ended: 1 issue: 1 closed, 0 stopped` and `Next: none` in the call that sees `Step: closer ... closed` | `session wait` path: `tests/cli.rs:57330` asserts the close line, `Run ended: 1 issue: 1 closed, 0 stopped` and `ends_with("Next: none\n")` in one call (180 of 180 pass, above). `navigate cruise` path: `tests/cli.rs:13436` asserts the same in the call that has the close line; 40 of 40 pass at the same time. |
| D1: a cruise with a second issue still running still stops the wait at the first close | `tests/cli.rs:13463`: the call with `Step: closer FIRST ..., closed` has no `Run ended:`, no `Step: closer SECOND,`, and does not end with `Next: none`; then the run ends with `Run ended: 2 issues: 2 closed, 0 stopped`. 40 of 40 pass at the same time. |
| D1: mutant of the `wait_cruise` change | Not verified by a failing test: with the done list empty (`&[]`) in `src/loop/cruise.rs:282`, `tests/cli.rs:13436` passed 60 of 60 at the same time. In this path the time between the close line and the run state write is too short to hit without a delay hook. The `session wait` path change is shown by the 17 of 180 failures before it. |
| D2: `--finish` reads the issue again after the lock | `tests/cli.rs:60074`: the command waits (`waits for the close of FIRST`), `blt rework` on the issue, the lock is freed; asserts stderr `blt-loop: B2 is claimed: the closer works on an issue in review whose last decision is accepted.` then `Next: blt-loop dev B2` (`tests/cli.rs:60061`), and the status stays `claimed`. Mutant `Close::new(issue)` in place of `fresh` at `src/loop/close.rs:1684`: only this test fails. |
| D2: `--rebase` | `tests/cli.rs:60083`, same asserts. Mutant at `src/loop/close.rs:1752`: only this test fails. |
| D2: `--check-base` | `tests/cli.rs:60089`, same asserts. Mutant at `src/loop/close.rs:1816`: only this test fails. |
| D2: handed-over code passes | `cargo test -q --test cli reads_issue_again_after_lock_wait`: 4 passed. |
| Rejected point (`work ID` and `navigate cruise ID` at the same time) | No change. Code read: the cruise start and add paths call `busy_issue` (`src/loop/cruise.rs:105`, called at `:437` and `:510`) without the issue lock; the issue lock is taken only later, in `src/loop/cruise.rs:690-694`. `src/loop/work.rs` has no `lock_issue` or `IssueLock` call. So the start paths do not take the issue lock for the busy check. Not reproduced. |

## Contract notes

## Checks run

Run in `/config/workspace/Billet-b190` with the default `TMPDIR`:

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass (exit 0).
- `cargo test --locked`: pass (exit 0); `cli` 728 passed, 0 failed, 1 ignored; other test binaries 23, 62 and 14 passed.
- Stress runs and mutants as in Evidence; every mutant was undone (`cmp` with the saved file: same).
- No `_engine` process left after the runs (`pgrep -af _engine`: none).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff a79a5ea007c1 untracked e69de29bb2d1

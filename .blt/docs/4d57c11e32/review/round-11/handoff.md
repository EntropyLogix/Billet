# Handoff: B190, round 11

## Summary

Fix of round-10 D1: one "last close" rule for both cruise wait paths (`wait_cruise` and `wait_cruise_issue`). An issue whose `Step: closer ID, ..., closed` line is in the events of this call counts as done, also when it is not the issue of `session wait ID`. The call that sees the last close of the run waits for the end and prints the end lines and `Next: none`. A test pause in the driver makes the window between the close line and `state=closed` certain. No contract, design or architecture change.

## Changes

- `src/loop/engine.rs:1009` `closed_ids`: the IDs of `Step: closer ID, ..., closed` lines in some events (was inline in `wait_cruise`).
- `src/loop/engine.rs:1017` `run_end_due`: the one rule. Done list = IDs of close lines in the events, plus the own issue of `session wait ID` when given; true when the list is not empty and no other queue issue remains (`cruise_issues_remain`, `src/loop/engine.rs:985`, not changed).
- `src/loop/cruise.rs:255` `wait_cruise`: the wait loop keeps the events it has taken (`seen`). It decides on `seen` plus the new events (peek). On a stop, a close line, or the end of the time it takes the events; then it uses the rule again on the events it took. If they have the last close and no stop, it does not return: it waits for the end file and prints the end lines and `Next: none`. So a close line that comes between the peek and the take cannot give a call with the last close and no end. `has_stop_line` at `src/loop/cruise.rs:340`.
- `src/loop/engine.rs:1261` `wait_cruise_issue` (`session wait ID` on a cruise issue): the same form. The own issue counts as final when its run state is final or its close line is in the events. It stops at its final state only when another queue issue remains (`:1294`, `run_end_due` with the close lines of the events and the own ID); after the take, the same check again (`:1306`). A stop of the own issue still stops the wait at once; the driver restart check stays in the loop.
- `src/loop/engine/driver.rs:680`, `:682`, `:1759` `pause_after_close_write`: with `BLT_LOOP_TEST_CLOSE_PAUSE` set, the driver waits 1500 ms after the close line and again after `state=closed` (before the end). Test use only, as `BLT_LOOP_TEST_PAUSE_FILE`.
- Tests: `tests/cli.rs:13445` (the pause added to the one-issue `navigate cruise` test), `:13494` helper `session_wait_until`, `:13507`, `:13529` new.
- Work accident, repaired: my first edit script cut `src/loop/engine.rs` from the first `let timeout = ...` line, which is in `wait_work`, not in `wait_cruise_issue`; it removed the rest of `wait_work` and the first lines of `wait_cruise_issue`. The file has no copy in git (intent-to-add only). I put back the lost part of `wait_work` from a full read of `src/loop/engine.rs` at 2026-12-17 16:27 UTC (round 07, in a session transcript). Evidence that it is the same text: the kept first part of `wait_work` was byte-equal to that read (checked by the script); `wait_work` was 102 lines at 16:27, at 17:23 (round 08, `grep -n` output in a transcript: lines 1115 to 1217) and before my change (lines 1139 to 1241 from the line of `wait_cruise_issue`); no handoff or decision of rounds 08 to 10 names `wait_work`. The header of `wait_cruise_issue` is from my read of it at the start of this round. The full suite passes (work wait tests included). Auditors: please read `wait_work` (`src/loop/engine.rs:1159`) with care.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: pause between close line and `state=closed` | `src/loop/engine/driver.rs:680` (after `append_events` of the close line), `:682` (after `state=closed`); used by the three tests below through `BLT_LOOP_TEST_CLOSE_PAUSE`. |
| D1: one issue, `navigate cruise` call with the close line has `Run ended: 1 issue: 1 closed, 0 stopped` and ends with `Next: none`; fails with the done list empty | `tests/cli.rs:13436` with the pause (`:13445`). Mutant "M4 full" (`wait_cruise` passes no events to `run_end_due`, `src/loop/cruise.rs:276` and `:287`): this test fails. Mutant "M4 rule" (`run_end_due` done list starts empty, `src/loop/engine.rs:1017`): this test and `:13529` fail. |
| D1: B1 and B2 (`--parallel 1`), after B1 closed, the `session wait B1` call with `Step: closer B2, ..., closed` has `Run ended: 2 issues: 2 closed, 0 stopped` and ends with `Next: none`; fails on round-10 code | `tests/cli.rs:13529`: first call with the B1 close has no B2 close; the call with the B2 close asserts the end line and `ends_with("Next: none\n")`. Round-10 rule (done list only the own ID, mutant: `end_due` with no events): this test fails, the other three pass. |
| D1: a test fails in each run when `wait_cruise_issue` stops at a final run state of its issue with no other issue remaining | `tests/cli.rs:13507` (one issue, `session wait ID` calls until the close line; asserts `Run ended: 1 issue: 1 closed, 0 stopped` and `Next: none`). Mutant "M5 full" (`end_due` always false in `wait_cruise_issue`, so it stops at its final state): `:13507` and `:13529` fail. |
| D1: `tests/cli.rs:13463` (wait stops at the first close while another issue runs) still passes | `cargo test -q --test cli -- last_close wait_stops_at_a_close`: 4 passed. |
| D1: stable, not only under stress | The cli test binary with filter `last_close wait_stops_at_a_close`, 3 batches of 20 processes at the same time: 60 PASS, 0 FAIL. `pgrep -af _engine` after: none. |
| Mutants that one check alone does not catch | Mutant "M4b" (only the first check in `wait_cruise`, `src/loop/cruise.rs:276`, with no events) and "M5" (only the first check in `wait_cruise_issue`, `:1294`, with no `end_due`): the 4 tests pass. Reason: the second check after the take (`src/loop/cruise.rs:287`, `src/loop/engine.rs:1306`) uses the same rule and goes on waiting, so the output is the same; the first check only saves an early take of the events. The mutants that remove the rule from the whole path (above) fail. Every mutant undone (`cmp` with the saved file: same). |
| Rejected point (`work ID` and `navigate cruise ID` at the same time) | No change. |

## Contract notes

## Checks run

Run in `/config/workspace/Billet-b190` with the default `TMPDIR`:

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0; `cli` 730 passed, 0 failed, 1 ignored; other test binaries 14, 62 and 23 passed.
- Stress run and mutants as in Evidence.
- No `_engine` process left (`pgrep -af _engine`: none).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 1983e0afe4f6 untracked e69de29bb2d1

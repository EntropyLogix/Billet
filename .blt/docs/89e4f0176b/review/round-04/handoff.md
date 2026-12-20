# Handoff: B236, round 04

## Summary

Fixed round 03 D1 (`lead-1`): a fresh start that sees a busy issue now checks for a live cruise under the cruise end lock. If a cruise is live, it retries through the normal add path. If no cruise is live, it keeps the busy-issue refusal. Added a fresh-issue test gate and one test with two cases: the shared ID alone and the shared ID with one new ID.

## Changes

- `src/loop/cruise.rs`: adds the test gate `BLT_LOOP_TEST_FRESH_ISSUE_GATE` at the first issue read of a fresh start. On a busy issue, checks `settings` and `end` under `engine::lock_cruise_end`. A live run returns `retry()` so the outer loop enters the normal add path (`running_run`); no live run returns the same busy denial as before. Uses the existing lock and run ID; adds no lock or state file.
- `tests/cli.rs`: adds `loop_cruise_fresh_start_joins_live_run_on_shared_issue`. It holds one fresh start at its first issue read, starts a cruise for the same issue, waits for the developer session to run (gate marker `CRUISE_HOLD_FILE`, not a sleep), releases the gate, and checks both cases.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 03 D1 (`lead-1`): fresh start joins a live cruise before a busy-issue refusal | `tests/cli.rs:24323` (`loop_cruise_fresh_start_joins_live_run_on_shared_issue`): case `extra=false` starts with the shared ID alone and asserts exit `0`, `Already in the run: {first}`, no `Added:` line, unchanged `run-id`, one queue line for the issue, and `run-id` in its state. Case `extra=true` starts with the shared ID plus one new ID and also asserts `Added:   {second}`, unchanged `run-id`, queue `{first}\n{second}\n`, and `run-id` in both states. Before the fix, the test failed with `cruise-fresh-issue-join-alone: waiting start failed: blt-loop: B1 has a running run or session; cruise starts no second one.` (`cargo test --locked --offline --quiet --test cli loop_cruise_fresh_start_joins_live_run_on_shared_issue`: 1 failed). After the fix: 1 passed. Source: `src/loop/cruise.rs:1487`, `src/loop/cruise.rs:1504`. |
| Round 03 D1: busy refusal stays when no cruise is live and the add path keeps its checks | `tests/cli.rs:66600` (`loop_engine_cross_mode_refusals`) passed. The add path still checks busy issues in `src/loop/cruise.rs:885`. |
| Round 03 D1: distinct-ID fresh starts still join one run | `tests/cli.rs:24259` (`loop_cruise_two_fresh_starts_join_one_run`) passed. |
| Contract point 1: an answer starts only the driver of its own run | `tests/cli.rs:23678` (`loop_cruise_old_answer_starts_no_new_driver`) passed in the full suite. |
| Contract point 2: fresh start joins or checks under the end lock; the driver acts only on its own run | New D1 test at `tests/cli.rs:24323` passed; `tests/cli.rs:24259` passed; `tests/cli.rs:24017` (`loop_cruise_old_driver_prepare_leaves_the_new_run`) passed in the full suite. Source: `src/loop/cruise.rs:1504`, `src/loop/review_role.rs:776`, `src/loop/engine/driver.rs:1843`. |
| Contract point 3: a failed `events` read is an error with the path, keeps the end and sends no signal | `tests/cli.rs:24517` (`loop_cruise_failed_events_read_keeps_the_end`) passed in the full suite. |
| Done when: old-code failure for the new test | New test failed before the fix (command above, 1 failed with the busy-issue refusal) and passed after the fix. Earlier contract points are unchanged this round and their tests pass in the full suite. |
| Normal start, add, answer, stop and end output unchanged | Full test suite passed: 885 cli passed, 1 ignored, including all cruise tests. |
| No new lock or state file | Code read: `src/loop/cruise.rs:1504` calls existing `engine::lock_cruise_end`; only the test gate env name `BLT_LOOP_TEST_FRESH_ISSUE_GATE` is new. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `git diff --check`: exit 0
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0
- `cargo test --locked --offline --quiet`: exit 0 (14 lib, 79 bin, 885 cli passed / 1 ignored, 23 loop_prompts)
- `cargo test --locked --offline --quiet --test cli loop_cruise_fresh_start_joins_live_run_on_shared_issue`: 1 passed
- `cargo test --locked --offline --quiet --test cli loop_cruise_two_fresh_starts_join_one_run`: 1 passed
- `cargo test --locked --offline --quiet --test cli loop_engine_cross_mode_refusals`: 1 passed
- `blt-loop fingerprint`: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 80a5a6bc61e9 untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b236
Branch: b236-keep-a-cruise-answer-start-and-end-in-their-own-run
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 80a5a6bc61e9 untracked e69de29bb2d1
Change: 26ba2c49e014067910821b9eb1817fd9835b494c
Change base: 45779a165621f40cae59cf33f821e434d22e8a7a
Change tree: cb1f858aa16f188ef42a590dc39ab59d1611155a

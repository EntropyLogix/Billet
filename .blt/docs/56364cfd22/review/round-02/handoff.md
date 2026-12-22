# Handoff: B272, round 02

## Summary

The `--wait` loop is one new design (`wait_for_reason` in `src/loop/cruise.rs`): peek events without taking them, decide the reason, print and flush, then take what was printed. Plain `cruise` with no `--wait` is the old code again (`wait_cruise` is as in `HEAD`; it only hands over when `--wait` is set). D1 to D7 are done. Nothing is disputed.

## Changes

- `src/loop/engine.rs`: `peek_batch_in_run` (reads events and stop marks, moves nothing), `print_peeked_in_run` (under the end lock and the events lock: refuses if the end file is there or the offset moved, writes and flushes `stdout`, then moves the offset and records the stops), `driver_alive_in_run`, `Printed`.
- `src/loop/cruise.rs`: `wait_for_reason` (loop), `wait_return`, `wait_end_return`, `wake_return`, `wait_gone`, `stopped_state`, `stop_blocks`; `emit_shared` is the old channel code with a head builder (it knows if this waiter took messages and can skip); `emit_cruise_with_shared` is a thin wrapper, so plain cruise prints as before. `ended_run_read`, the closed-ID return, the old-end return and the run-gone returns print `Reason:` first when `--wait` is set. Unit tests for `--wake` minutes and default.
- `tests/cli.rs`: 14 new tests (below). `loop/README.md`, `loop/roles/navigator.md` and 2 snapshots say what D2 and D3 decide.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 take only what is printed | `loop_cruise_wait_union_of_two_waiters_across_a_reason_and_a_wake_prints_every_step_once` (each of 3 steps once in the union; wake is one line). `loop_cruise_wait_with_a_closed_stdout_loses_no_stop` (first wait fails on a closed stdout; new wait returns `Reason: stop` with the `Stop:` block, and again a third time). |
| D2 line 1 is `Reason:` | Tests check line 1 and last line: ended run before the wait `loop_cruise_wait_after_an_ended_run_...`; second waiter at the end (`BLT_LOOP_TEST_END_GATE` makes both race) `loop_cruise_wait_second_waiter_at_the_end_of_a_run_names_the_reason` (`Reason: end\nNext: none\n`); closed ID `loop_cruise_wait_for_a_closed_id_...` (exact text); old unread end before a new run `loop_cruise_wait_that_replaces_an_unread_end_...`; wake with start lines `loop_cruise_wake_with_start_lines_...`. |
| D3 unanswered stop | `loop_cruise_wait_returns_at_once_for_a_stop_that_was_printed_and_not_answered` (one issue: returns with `Reason: stop` and the ID, within 20 s). `loop_cruise_wait_goes_on_while_another_issue_moves_and_the_wake_names_the_stopped_one` (two issues: the wait goes on 2 s, the wake names the stopped ID, no `Nothing needs an answer`, no moving ID). |
| D4 message only when taken | `loop_cruise_two_waiters_and_one_message_return_it_once`: one returns `Reason: message` with the text; the other is still waiting 1 s later, then ends with `Reason: end` and no message. |
| D5 dead driver | `loop_cruise_wait_starts_a_dead_driver_again_and_the_run_goes_on_without_a_wake` (kill -9 of the driver during `--wait`; the wait returns with the close and `Next: none`; issue closed; no wake). |
| D6 mutants | (1) `loop_cruise_wait_returns_closed_when_one_issue_closes_and_the_other_runs`, `loop_cruise_wait_returns_end_without_closed_after_the_run_is_stopped`. (2) unit tests `wake_minutes_are_read_as_minutes_without_the_test_override`, `wake_defaults_to_fifty_minutes_and_off_never_wakes` (run with `cargo test --bins`). (3) `loop_cruise_wait_second_waiter_keeps_waiting_for_a_later_reason_and_both_name_a_reason`. |
| D7 documents | `loop/README.md` (wait section), `loop/roles/navigator.md`; `cargo test --test loop_prompts`: 23 passed. |

New tests fail without the fix. I changed the new code one line at a time and ran the named test (the round 01 code is not saved, so these are mutants of the new code):

| Mutant | Failing test |
| --- | --- |
| offset written before `stdout` (`engine.rs` `print_peeked_in_run`) | `..._closed_stdout_loses_no_stop` |
| `head(!messages.is_empty())` to `head(true)` | `loop_cruise_two_waiters_and_one_message_return_it_once` |
| no `ensure_cruise_driver` in the wait loop | `..._starts_a_dead_driver_again...` (61 s) |
| stuck-stop check off | `..._returns_at_once_for_a_stop_that_was_printed...` (20 s) |
| wake always says nothing needs an answer | `..._wake_names_the_stopped_one` |
| `closed` not a reason / not a due event | `..._returns_closed_when_one_issue_closes...` |
| offset check removed in `print_peeked_in_run` | union test and later-reason test |
| `Moved` returns instead of going on | union, later-reason and message tests |
| end not named `end` | `..._returns_end_without_closed...` |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok.
- `cargo test --locked`: 14, 101 (bins), 997 (cli, 1 ignored), 23 (loop_prompts) passed, 0 failed.
- Not run: Windows (cruise tests are `cfg(unix)`).
- A writer of events waits while a waiter writes to `stdout` under the events lock (as the end return did before).

## Disputed

None.

## Unrelated problems recorded

None new. `loop_cruise_retries_other_roles_over_own_in_progress_reports` is flaky also on `ea660dd` (round 01 decision); it passed in the full run.

Worktree: /config/workspace/Billet-b272
Branch: b272-let-cruise-wait-in-the-background-until-there-is-a-reason-to-return
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7b5e31da6f64 untracked e69de29bb2d1

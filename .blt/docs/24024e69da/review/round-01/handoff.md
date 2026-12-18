# Handoff: B199, round 01

## Summary

The cause is in the product, not in a time limit. `session wait` could show a stop block and leave the same block unread; the next `session wait` then showed the old stop, already answered. The load runs also found a second engine race: the cruise driver could start a session of an issue that a `work` run owns. Both are fixed, each with a test that fails on the old product code. The other loop engine tests now wait for a state, not for a fixed time.

## Changes

Product behavior (the contract asks what and why):

- `src/loop/engine.rs`, `src/loop/cruise.rs`: the driver writes the `stop` file first and adds the block to `events` after it, both under the issue lock. The three wait commands (`wait_work`, `wait_cruise_issue`, `wait_cruise`) read the `stop` file without the lock, so they could run between the two writes. They now read the stop with `settled_stop` (it takes the issue lock), then read the events. A stop block is shown one time, and an answered stop is not shown again.
- `src/loop/engine/driver.rs`, `issue_terminal`: after `cruise stop ID` and `work ID`, a cruise driver in the middle of a step still had the old issue list, saw the new run as running, and started a second dev session in the same worktree. The `work` run then waited for that session. A driver now leaves an issue alone when its run file names the other mode. Only a written `kind` counts, so an incomplete run file does not end a run.

Tests (`tests/cli.rs`):

- New `wait_until`, `work_wait_until`, `open_gate`, and `CRUISE_GATE` in the agent stub: a role waits until the test opens the gate. This replaces `CRUISE_SLEEP` where the test needs a running session.
- `cruise_wait_until` and `wait_for_path` use a 120 second limit. Waits that end on a stop or on the run end use `LONG_WAIT`; they return at once when the state comes.
- `cruise_finish` checks that the output ends with `Next: none`. Before, the end of an earlier run in the same output was enough.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Find why the test fails | Before the change, 200 runs, 66 at a time: 13 failed, all at the `status` check after the second `session wait` (`left: 0, right: 1`, B2 proposed) |
| Fix the cause: stop block | `loop_engine_session_wait_takes_the_stop_block_that_is_being_written` (tests/cli.rs:58637), work and cruise. Old product code with the new tests: failed. New code: passes |
| Fix the cause: two drivers | `loop_engine_cruise_driver_starts_no_role_of_a_work_run` (tests/cli.rs:58932). Old product code with the new tests: failed. New code: passes. Found as a stop of 120 seconds in `loop_engine_stop_removes_id_and_modes_refuse_live_runs`; the saved state showed a cruise session of an issue with `kind=work` |
| Other loop engine tests | Before the change, 113 loop tests, 8 runs each, 66 at a time: 11 tests failed at least once. After it, the fixed tests pass 200 times in a row (next row) |
| 200 times in a row on a busy machine | 58 tests (each fixed test and the users of the changed wait helpers with time limits), 200 runs each, 44 at a time, while 4 full `cli` suites ran in a loop (load average about 150 on 22 CPUs). 57 tests: 200 of 200, with `loop_engine_repeated_stop_block_appended_and_printed_once`. `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` failed 3 of 200: the test changed the `stop` file before it stopped the driver. The order is now corrected; that test alone then passed 200 of 200 (Rust 1.89 build) with the 4 suites running. The other 57 were not run 200 times again after this change, which is only in that test |
| No product behavior change unless the cause is there | See Changes |
| Gates | See Checks run |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: passes
- `cargo clippy --locked --all-targets -- -D warnings`: passes
- `cargo test --locked`: exit code 0 (`cli`: 740 passed, 1 ignored)
- `cargo +1.89 test --locked`: exit code 0 (`cli`: 740 passed, 1 ignored)
- The full `cli` suites used as load: 32 of 36 passed. In the other 4 only `loop_contribute_again_*` tests failed, on the 30 second `receive` limit (B200); a Rust 1.89 build ran near that time.
- `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` is not changed and was not in the 200 run list; it passed in the full suites.

## Disputed

None.

## Unrelated problems recorded

- B200 (proposed): `loop_contribute_again_accepts_a_candidate_pushed_by_receive` has a 30 second limit and failed 2 times in 8 full suite runs under load. In the final load run three more `loop_contribute_again_replays_two_receives_past_*` tests failed on the same limit. They are `receive` tests, not loop engine tests.

Worktree: /config/workspace/Billet-b199
Branch: b199-make-the-repeated-stop-block-test-stable-under-load
Fingerprint: HEAD 991c46e1013b737bc83d3f97edfc5c36cacf2e13 diff 2edff4886c07 untracked e69de29bb2d1

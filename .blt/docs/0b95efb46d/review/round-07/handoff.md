# Handoff: B228, round 07

## Summary

D1 and D2 of round 06 are fixed. For D1, every cruise driver start gets the run ID of its caller. The driver lock file is opened only after `in_run` accepts that run. The end lock is not held while the driver lock or the driver start waits. Before a start, the run is checked again under the end lock. The driver also gets the run ID and writes its PID only inside `in_run`, and only when the same run has no end. A caller whose run is gone or changed takes the `Next: none` path and gives no signal. For D2, the last queue read and write of `navigate cruise stop` now use one queue lock, inside the run check.

## Changes

- `src/loop/engine.rs`: `ensure_cruise_driver` takes the caller's run ID and returns false for another run. It opens the lock in `in_run`, waits for it without the end lock, checks the run and driver files in `in_run`, and starts the driver outside the end lock. `session wait` checks and starts the driver only through these guarded paths.
- `src/loop/engine/driver.rs`: a cruise driver receives the run ID. It writes `driver.pid` inside `in_run` only for the same run with no end; without the argument it reads the current ID once, as before for direct test starts.
- `src/loop/cruise.rs`: the attach, start and stop paths pass their run ID to `ensure_cruise_driver`; false uses `print_run_gone`. The final stop queue update reads and writes the queue in one `with_queue_lock` call.
- `src/loop/answer.rs`: the answer path passes the current run ID to the changed driver start API.
- `tests/cli.rs`: tests for an old driver start and for overlapping stop removals.
- `tests/cli/loop_navigator_fault.c`: the Linux test library can pause after a chosen `flock` and after the close of that lock file.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 06 D1, case group: a driver start outlives its cruise run | `tests/cli.rs:23437` `loop_cruise_old_driver_start_leaves_a_new_run`. The test pauses a cruise attach after it takes `driver.lock`, stops the old issue, reads and removes the old end, and starts a new run without a driver. Assertions: the old call exits 0, stdout is exactly `Next: none\n`, stderr has no bell, and the new run has no `driver.pid` and no `driver.lock`. The test passed alone and in both full suites. |
| Round 06 D1: a wait for the right run still starts a missing driver | `tests/cli.rs:22708` `loop_engine_cruise_session_wait_signals_a_new_stop_once`. It starts a cruise with `BLT_LOOP_INTERNAL=1`, so there is no driver, then runs `session wait` without it. The wait prints the stop and one bell, which the driver must have made. The test passed alone and in both full suites. |
| Round 06 D1: old live and end readers still keep a new run | `tests/cli.rs:22998` `loop_cruise_old_end_reader_keeps_a_new_run`, `tests/cli.rs:23075` `loop_session_wait_keeps_its_own_cruise_run`, and `tests/cli.rs:23137` `loop_old_live_reader_keeps_a_new_cruise_run` each passed alone and in both full suites. |
| Round 06 D2, case group: overlapping stop removals lose one removal | `tests/cli.rs:23504` `loop_cruise_stop_overlap_keeps_both_removals`. The run has three issues. The first `navigate cruise stop` is paused after it takes the queue lock for its final update; `session stop` for the second issue reaches the same lock and prints `nav-blocked`. The first lock close is paused, the second stop finishes, then the first finishes. Assertions: both exit 0 and the queue is exactly the third issue. The test passed alone and in both full suites. |
| Contract point 1: signals for new stops in work and cruise, no repeat, cruise end signal | `tests/cli.rs:22569` `loop_engine_work_signals_a_new_stop_once`, `tests/cli.rs:22609` `loop_engine_cruise_signals_a_new_stop_and_the_end`, and `tests/cli.rs:22708` passed in both full suites. `tests/cli.rs:22754` covers no signal for waiting. |
| Contract point 2: `"all"`, `"bell"`, `"off"`, and no key; the loop by hand follows the setting | `tests/cli.rs:22469` `loop_session_wait_signals_follow_the_signal_setting` covers every value and no key in a loop by hand. It passed in both full suites. |
| Contract point 3: a wrong value is off, does not stop a run, and is shown with valid values | `tests/cli.rs:22469` covers the wrong value and the printed valid values; `tests/cli.rs:22668` covers a cruise run with a wrong value. Both passed in both full suites. |
| Contract point 4: configurator question and README text | `tests/cli.rs:16950` `loop_role_texts_name_stats_and_quality_notes` checks the configurator text and the README signal section. It passed in both full suites. |
| Done when: README gates | The commands under `Checks run` all exited 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: 14 + 76 + 826 passed, 1 ignored; 23 passed; 0 failed.
- `cargo +1.89 test --offline --locked --quiet`: the same counts; 0 failed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff d92ffa53cde1 untracked e69de29bb2d1
Change: 815da12b55303636052a69ed06b14a5338966a54
Change base: ce893c41d7b1149b653b9559d1f1359c200cfb27
Change tree: 56d42ec03817ba0c6635beb7b8de67d8f3669e0b

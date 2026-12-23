# Handoff: B279, round 01

## Summary

Only tests/cli.rs changed. Product code is not changed. Test 1 and 10 more tests now wait for the step, not for one 1 s call. Test 2 does not fail in my runs; its cause is not found.

## Changes

Method: a temporary probe (removed) slept 3 s before each engine session start (in `pause_before_launch`). With the probe, 12 tests failed. After the changes the full cli suite passes with the 3 s delay (1050 passed).

Changed tests (all in tests/cli.rs):
- loop_engine_session_limit_applies_to_an_added_cruise_issue (test 1): `cruise_wait_until` for the `dev ... started` step.
- loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak: `cruise_wait_until` for `started`.
- loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak: wait for both table rows (`cruise_wait_until_parts`), checks on the last output.
- loop_cruise_rework_after_closer_stop_starts_next_round: wait for `round 02, handoff written`.
- loop_cruise_wake_returns_one_line_and_other_steps_come_once_at_the_next_return: wait for `started`.
- held_run (helper, used by the cruise wait tests: union, second waiter, pipe nobody reads, stopped run): wait for `started`; before, the events file was not there yet.
- loop_cruise_wait_without_a_stop_calls_blt_only_a_few_times: same wait for `started` (same call as held_run, not failing; changed for the same cause).
- loop_cruise_replays_unread_devin_limit_with_original_deadline: first call waits for the wait line, so the first run's lines are read there and not in the later output (`!rest.contains("waits until")` stays).
- loop_cruise_keeps_unread_agy_limit_when_progress_write_fails: first call waits for `started` before the test puts the blocker in the state dir (else the driver failed on an earlier write).
- loop_engine_failed_closer_start_releases_close_lock: wait for the `Stop: ... failed` line.
- loop_engine_session_limit_above_one_runs_two_then_waits: `CRUISE_GATE=dev` and `open_gate` after the table check, not `CRUISE_SLEEP dev:3` (with a slow start the 3 s sessions ended before the table showed both running). Same checks.

Looked at and kept: the other tests with a short `BLT_LOOP_WAIT` (about 100). They pass with the 3 s delay; they already wait for events (`wait_for_events`, `wait_until`, `cruise_wait_until`, `cruise_finish`) or check state, refusals, or a result that does not need a started session. Tests that check the short wait itself (for example `loop_cruise_without_wait_keeps_the_wait_variable`, `loop_cruise_wake_*`) stay. This is by the delay run and by reading the changed ones, not by reading every one of them.

## Evidence

| Item | Evidence |
| --- | --- |
| Test 1 waits with cruise_wait_until | tests/cli.rs, loop_engine_session_limit_applies_to_an_added_cruise_issue; failed with the 3 s delay before (usage of "waits for a free place"), passes with it after |
| Test 2 cause | Not found. `loop_cruise_retries_other_roles_over_own_in_progress_reports`: 15 runs under CPU load (22 cores, 22 busy loops), 30 runs with 6 in parallel + 44 busy loops + delays 0 to 3 s in launch and worker start, all pass. It makes one call with the default wait (540 s), not a short wait. Test is not changed. I did not find that the test or the product is wrong |
| Forced delay 3 s | Full cli suite with the probe: before 12 failed, after 0 failed (1050 passed) |
| Tests 1 and 2, 30 of 30 under load | 44 busy loops, 6 parallel, 5 rounds: 30 passes of test 1 and 30 passes of test 2 |
| Gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, same with `--target x86_64-pc-windows-msvc`: clean. `cargo test --locked`: all pass (cli 1050 passed, 1 ignored) |
| Product code unchanged | `git status`: only tests/cli.rs |

## Contract notes

None.

## Checks run

fmt, clippy (host and x86_64-pc-windows-msvc), `cargo test --locked`, forced-delay full run, load runs above.

## Disputed

Test 2: the contract says to find the cause by a forced delay. I could not make it fail, so I changed nothing. If it fails again, keep its output; a person can decide.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b279
Branch: b279-do-not-let-cruise-tests-depend-on-a-fast-machine
Fingerprint: HEAD bc258f14a83310be5ad328c28b3d4812f7a8f2e3 diff 437b1695bf5c untracked e69de29bb2d1

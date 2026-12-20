# Handoff: B228, round 03

## Summary

Fixed D1 and D2. An ended cruise is claimed by one reader with one atomic
directory rename before final read, output, signals and cleanup. A new run
uses the original directory and is never removed by an old reader. One
`navigate cruise` call signals at most once for new stops across its old end
read and its new run wait; the end signal stays separate.

## Changes

- `src/loop/engine.rs`: `CruisePaths::from_dir`; `claim_cruise_end` locks a
  sibling end lock, checks `end`, and renames the run directory to a unique
  `cruise.ended.<id>` directory; `cruise_end_claim_active` detects an active
  claim. `wait_cruise_issue` claims the same way before its final event read,
  signal state write and cleanup.
- `src/loop/cruise.rs`: `ended_run_read` and `wait_cruise` claim the ended
  run directory and use the claimed paths. A shared `stop_signaled` flag
  stops a second stop signal in the same `navigate cruise` call. A lost
  claim prints `Next: none` without an end signal or cleanup.
- `tests/cli.rs`: D1 tests for two readers of one ended run, a new run during
  the old reader, and the issue wait cleanup; D2 test for an old end read and
  a new run stop in one call.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: one reader handles and signals the end; old reader keeps new run state | `src/loop/engine.rs:82` `claim_cruise_end` atomically renames the run directory under a lock; used in `src/loop/cruise.rs:280` `wait_cruise`, `src/loop/cruise.rs:428` `ended_run_read`, and `src/loop/engine.rs:1711` `wait_cruise_issue`. `tests/cli.rs:22983` `loop_cruise_end_claim_signals_once_and_keeps_a_new_run`: first reader blocks on locked `stop-shown.guard` after printing the old stop and `Next: none`; second `navigate cruise` exits 0 with `Next: none` and empty stderr; `navigate cruise NEW` creates `cruise/settings` while the first reader is still blocked; after release the first reader has stderr `b"\x07\x07"` (old stop and one end), and the new `settings` file still exists. |
| D1: issue wait cleanup uses the same claim step | `tests/cli.rs:23062` `loop_cruise_issue_wait_claim_keeps_a_new_run`: old `session wait` blocks on locked `stop-shown.guard`; `navigate cruise NEW` creates `cruise/settings`; after release old wait has stderr `b"\x07"` (new stop only) and the new `settings` file still exists. |
| D2: one stop signal across old end read and new run wait; end signal separate | `src/loop/cruise.rs:280` `wait_cruise` and `src/loop/cruise.rs:428` `ended_run_read` share `stop_signaled`; `ended_run_read` calls `signal::ended` separately. `tests/cli.rs:23129` `loop_cruise_restart_collects_new_stops_in_one_signal`: one call prints the old stop, `Run ended:` and the new stop, and has stderr `b"\x07\x07"` (one stop bell and one old end bell). |
| Contract points 1 to 4 from rounds 01 and 02 | Unchanged tests `loop_engine_work_signals_a_new_stop_once`, `loop_engine_cruise_signals_a_new_stop_and_the_end`, `loop_engine_cruise_session_wait_signals_a_new_stop_once`, `loop_engine_cruise_waiting_does_not_signal`, `loop_engine_cruise_signals_two_new_stops_once`, `loop_engine_cruise_signals_new_stops_across_readers`, `loop_engine_cruise_end_read_skips_a_stop_already_shown`, `loop_session_wait_signals_follow_the_signal_setting`, `loop_engine_wrong_signal_counts_as_off_and_does_not_stop_the_run`, `loop_role_texts_name_stats_and_quality_notes`, and `loop_signal_state_write_failure_keeps_stop_output` all pass in the full suite. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: pass
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: pass
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: pass
- `cargo test --offline --locked --quiet`: pass (14, 76, 822 passed 1 ignored, 23)
- `cargo +1.89 test --offline --locked --quiet`: pass (same counts)
- `git diff --check`: pass

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff 63bef2e79d3d untracked e69de29bb2d1

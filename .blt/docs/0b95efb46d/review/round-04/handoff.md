# Handoff: B228, round 04

## Summary

Fixed round 03 D1 and D2 with the design in `feedback-3.md`: a reader locks `cruise.end.lock` before it checks, reads, prints, writes the offset and removes the run directory (src/loop/engine.rs:1124,1165). Each run has a `run-id` file; a reader keeps its start ID and takes the end only if the ID is the same (src/loop/engine.rs:100,1124; src/loop/cruise.rs:290,438; src/loop/engine.rs:1801). The offset is written after the output is printed (src/loop/engine.rs:1165). A new cruise start takes the same lock while it clears the old run and writes the new ID (src/loop/cruise.rs:682,700,726). The rename claim, `*.ended.*` directories and `cruise_end_claim_active` are removed. `navigate cruise` and `session wait` both use the shared `take_cruise_end` and `finish_cruise_end` functions.

## Changes

- `src/loop/engine.rs`: added the end lock, run ID read/write, shared end read/finish with offset write after printed output, and stale-ID handling.
- `src/loop/cruise.rs`: removed the rename claim and active-claim check; wired `navigate cruise` end reads to the shared functions; start holds the end lock and writes the run ID.
- `tests/cli.rs`: replaced the rename-claim tests with D1 and D2 tests (`loop_cruise_old_end_reader_keeps_a_new_run`, `loop_cruise_end_retry_and_second_reader`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 03 D1, case group: stale reader ID for `navigate cruise` and `session wait` | `tests/cli.rs:22998` `loop_cruise_old_end_reader_keeps_a_new_run`. For both reader kinds: old reader pauses before the lock, another call reads the old end, a new cruise starts and stops, old reader resumes and prints exactly `Next: none\n` with empty stderr, the new `end` file stays, then a new `navigate cruise` prints the new end, gives one bell (`\x07`) and removes the directory. Test passes. |
| Round 03 D2, case group A: failed offset write keeps the end | `tests/cli.rs:23075` `loop_cruise_end_retry_and_second_reader`. A directory at `events.loop-tmp` makes the first reader fail after output without writing the offset; the end stays. Removing the fault and retrying prints `Run ended: 1 issue: 0 closed, 1 stopped`, ends with `Next: none\n`, gives one bell (`\x07`) and removes the directory. Test passes. |
| Round 03 D2, case group B: killed reader waiting for `events.guard` | Same test. With `events.guard` held, the reader takes the end lock (checked with `try_lock` = `WouldBlock`), is killed, then the guard is released and the retry prints the end, gives one bell and removes the directory. Test passes. |
| Round 03 D2, case group C: second reader of an end being read | Same test. While the first reader holds the end lock and waits for `events.guard`, a second reader waits before the lock; the first gives one bell, the second prints `Next: none\n` with empty stderr, and the directory is removed. Test passes. |
| Contract point 1: new stop and end signals, once per call | Existing tests pass in the full suite: `loop_engine_cruise_signals_a_new_stop_and_the_end`, `loop_engine_cruise_session_wait_signals_a_new_stop_once`, `loop_engine_cruise_signals_new_stops_across_readers`, `loop_engine_cruise_end_read_skips_a_stop_already_shown`, `loop_cruise_restart_collects_new_stops_in_one_signal`. |
| Contract points 2 and 3: `"signal"` values, default, wrong value, `config --show` | Existing tests pass in the full suite: `loop_session_wait_signals_follow_the_signal_setting`, `loop_engine_wrong_signal_counts_as_off_and_does_not_stop_the_run`. |
| Contract point 4: configurator question and README | No change in round 04; full suite passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: 14 + 76 + 822 passed, 1 ignored; 23 passed; 0 failed.
- `cargo +1.89 test --offline --locked --quiet`: 14 + 76 + 822 passed, 1 ignored; 23 passed; 0 failed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff 2a2660568301 untracked e69de29bb2d1

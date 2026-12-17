# Audit: B190, round 04 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 8d5f54ce8426 untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree gives `HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 8d5f54ce8426 untracked e69de29bb2d1`. I changed no file of the worktree. Handoff `Contract notes: None`, so no contract note ID is missing. Reports used: this lead report only; the header names no other auditor report, and `blt-loop status B190` shows no other report.

## Findings

### lead-1 (P2) A restart between the stop block append and its marker prints the stop block twice

- Kind: forced failure
- Where: `src/loop/engine.rs:308-317` (`append_stop_block` appends the block, then `mark_stop_block` writes `stop-event`), `src/loop/engine/driver.rs:153-162` (restarted cruise driver appends again when the marker is missing), `src/loop/cruise.rs:315-325` (`wait_cruise` fallback)
- Problem: the stop block append and the announcement marker are two separate writes. If the driver exits after `append_events` and before `mark_stop_block` writes `stop-event`, the events file holds the block for the current stop occurrence, the stop file holds its occurrence, and the marker is absent. The restarted driver then sees `stop_block_announced` false and appends the block again, and `navigate cruise` prints two identical `Stop:` blocks for one stop. This breaks "Each stop prints one `Stop:` block" (design V2). The round-03 fix added this window between the append and the marker.
- Reproduce: probe in a copy of the worktree (deleted): `cruise_setup` with claude; proposed issue `B1`; `navigate cruise B1` with `BLT_LOOP_WAIT=2` reaches `Stop: B1 round 00: not ready: proposed`; kill the driver; change the stop occurrence to a new value, remove `<state>/B1/stop-event`, and append the same stop block to `cruise/events` (the state after `append_events` and before `mark_stop_block`); `navigate cruise` with `BLT_LOOP_WAIT=1` prints two copies of `Stop: B1 round 00: not ready: proposed` and its `Answer:` lines before `Issues:`. The events file then holds three copies of the block (the old one and two for the new occurrence).
- Expected: after a driver exit between the stop block append and the marker write, a restarted driver and `navigate cruise` print the `Stop:` block once, with its answer command; no second block is appended for the same stop occurrence.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14 passed; blt-loop unit 62 passed; cli 701 passed, 1 ignored; loop_prompts 23 passed). `ps -eo args= | grep -c '[_]engine'` after the suite: 0. `blt-loop fingerprint` matches the handoff.
- Previous decision round-03 D1: fixed. `write_stop` gives each stop a new occurrence and clears `stop-event` (`src/loop/engine.rs:248-257`); `stop_block_announced` checks the marker occurrence and the block at the recorded end (`src/loop/engine.rs:272-297`); the restarted driver and `wait_cruise` use it (`src/loop/engine/driver.rs:153-162`, `src/loop/cruise.rs:315-325`). `tests/cli.rs:57458` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` passes in the worktree suite; it checks the `Stop:` block and `Answer:` lines in `navigate cruise`, the same block in `status ID`, and `navigate cruise stop`.
- Mutant: in a copy of the worktree (deleted), replacing the `stop_block_announced` checks in the restarted driver and in `wait_cruise` with whole-file `bytes_contain` made `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` fail at `tests/cli.rs:57501` with `Issues:\n  B1  stop: not ready\nNext: answer each stop above, then run blt-loop navigate cruise again` and no `Stop:` line; restored code passes. The new test catches the round-03 defect as handoff claims.
- Round-04 state cleanup: `stop-event` is removed by `reset_issue_state` (`src/loop/engine.rs:666-683`), `session::new_run` (`src/loop/session.rs:361-372`) and the ended `work` cleanup (`src/loop/engine.rs:1054-1070`); no test was added for those cleanup names and they need none.
- Points without mutants: the round-04 cleanup names are state cleanup without a new behavior test; the duplicate-block finding is checked by the probe above and needs no mutant. No other behavior point has a new or changed test in round 04.

## Not verified

- The exact timing of a real driver kill between `append_events` and `mark_stop_block` was not raced; the probe put the state files in that state.
- A wait timeout between `write_stop` and `append_stop_block` (the same window between the stop file and the events file) was not reproduced.
- Other crash windows between state writes and event appends (for example `mark_done` before `append_events`) were not probed.
- Windows, long paths and case-insensitive file systems were not tested; the engine tests are unix-only.

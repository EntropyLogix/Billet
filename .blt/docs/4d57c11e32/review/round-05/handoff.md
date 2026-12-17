# Handoff: B190, round 05

## Summary

Round 05 fixes D1 (lead-1): the stop block append and its announcement
marker are consistent in both crash windows. The engine writes the stop
marker with the event range before it appends the block, and recovers a
stop block that is already at the end of the events file with no marker.
A driver exit after the append no longer appends or prints a second stop
block for the same stop occurrence.

## Changes

- `src/loop/engine.rs`: the `stop-event` marker has `occurrence`, `start`
  and `end`; `stop_block_announced` checks the block at the recorded range;
  `append_stop_block` writes the marker before the append; when the marker
  is missing and the block is already at the end of the events file, it
  does not append a second block and records the marker when that block is
  unread.
- `tests/cli.rs`: new test
  `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): post-append/pre-marker state prints one stop block and appends no second block | `tests/cli.rs:57524` `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`: proposed issue stops `not ready`; driver killed; stop occurrence changed to a new value; `stop-event` removed; the full stop block appended to `cruise/events`; `navigate cruise` prints the `Stop:` first line once and the `Answer:` lines once; `cruise/events` bytes equal the bytes after the test append; `status ID` shows the same block once. |
| Round-03 repeated-stop lost-event test still passes | `tests/cli.rs:57458` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` passes. Mutant with whole-file `bytes_contain` in `wait_cruise` fails at `tests/cli.rs:57501` with only the issue row and `Next:`; restored code passes. |
| Existing lost-stop event test still passes | `tests/cli.rs:57398` `loop_engine_cruise_prints_stop_block_when_event_is_lost` passes; the driver repairs the missing block in `cruise/events` from the stop file. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: lib 14 passed; blt-loop unit 62 passed; cli 702 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff f9f4c62c093f untracked e69de29bb2d1

# Handoff: B190, round 04

## Summary

Round 04 fixes D1 (lead-1): a repeated stop block is no longer hidden when
its new event is lost while an identical old block is still in
`cruise/events`. The engine gives each stop occurrence an ID and records
which stop block was appended; the restarted cruise driver and the
`navigate cruise` fallback check the current occurrence instead of searching
the whole event file.

## Changes

- `src/loop/engine.rs`: `Stop` has an `occurrence` field set by
  `write_stop`; `stop_event_path`, `stop_block_announced`,
  `mark_stop_block` and `append_stop_block` record and check whether the
  current stop occurrence is in the event file; `clear_stop`,
  `write_stop`, `reset_issue_state` and the ended work cleanup remove the
  `stop-event` file; path-based `contains_bytes` is replaced by
  `bytes_contain`.
- `src/loop/engine/driver.rs`: stop writes are mutable and append through
  `append_stop_block`; the restarted cruise driver checks
  `stop_block_announced` and appends via `append_stop_block`.
- `src/loop/cruise.rs`: `wait_cruise` fallback checks
  `stop_block_announced` and does not duplicate a block already in the
  consumed events.
- `src/loop/session.rs`: new-run cleanup removes `stop-event`.
- `tests/cli.rs`: new test
  `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): repeated stop block prints when the new event is lost | `tests/cli.rs:57458` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost`: proposed issue stops `not ready`; driver killed; `answer again` with `BLT_LOOP_INTERNAL=1`; saved stop file restored and answer removed, so identical old block stays in `cruise/events` and the new event is lost; `navigate cruise` prints `Stop: ID round 00: not ready: proposed`, its `Answer:` lines and `Next: answer each stop above`; `status ID` shows the same block. With whole-file `contains_bytes` checks in the driver and `wait_cruise` (mutant) the test fails at `tests/cli.rs:57501` with only the issue row and `Next:`; restored code passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: lib 14 passed; blt-loop unit 62 passed; cli 701 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 8d5f54ce8426 untracked e69de29bb2d1

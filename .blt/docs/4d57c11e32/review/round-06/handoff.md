# Handoff: B190, round 06

## Summary

Round 06 fixes D1 (lead-1) and the repeated-stop kind as one change:
each stop occurrence now has its own mark in the events file, and the
engine matches a stop block by that mark, not by equal text. The mark line
is internal and is removed from reader output, so the visible `Stop:`
block stays as in design V2. A repeated identical stop after `answer
again` appends a new marked block and prints it once. A lost event after
`write_stop` and a restart after block append before the marker write
both recover by the current occurrence mark.

## Changes

- `src/loop/engine.rs`: `stop_mark_line` writes `# blt-loop stop
  OCCURRENCE` before the visible block; `find_stop_block` finds the current
  occurrence mark in raw events and checks the block at that range;
  `append_stop_block` writes the marker and appends the marked block for
  an occurrence not in events; `strip_stop_marks` removes mark lines from
  `peek_new_events` and `consume_events`; `trailing_block_start` (equal
  text match) is removed.
- `tests/cli.rs`: new test
  `loop_engine_repeated_stop_block_appended_and_printed_once`; updated
  `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` and
  `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`
  to use a new stop occurrence and its mark; helpers `stop_mark` and
  `replace_occurrence`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): repeated identical stop after `answer again` appends the new block, returns at the stop and prints it once | `tests/cli.rs:57626` `loop_engine_repeated_stop_block_appended_and_printed_once`: proposed issue stops `not ready`; `answer ID again`; `navigate cruise` with `BLT_LOOP_WAIT=5` returns in under 3 s and prints the block and both `Answer:` lines once; raw `cruise/events` has two copies of the block; second `navigate cruise` prints no block; `status ID` shows the block once. Same test in `work`: `session wait ID` prints the block once, raw work `events` has two copies after `answer ID again` and `session wait ID` returns in under 3 s. |
| Mark by occurrence, not equal text | `src/loop/engine.rs:307-390`: the mark line holds `stop.occurrence`; `find_stop_block` matches the mark line and the block at its recorded range; mark lines are stripped before reader output (`peek_new_events`, `consume_events`). Equal-text `trailing_block_start` is gone. |
| Event lost between `write_stop` and `append_events` (round 03) | `tests/cli.rs:57471` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost`: old block stays in events, stop file gets new occurrence, no marker; `navigate cruise` appends the new block (`events` has two copies) and prints the block once; `status ID` shows it once. |
| Restart between block append and stop-event mark (round 04) | `tests/cli.rs:57547` `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`: new-occurrence marked block appended without marker; `navigate cruise` prints the block once, appends no second block (`events` bytes unchanged), `status ID` shows it once. |
| Existing lost stop event test still passes | `tests/cli.rs:57411` `loop_engine_cruise_prints_stop_block_when_event_is_lost` passes; empty events and missing offset still print the block from the stop file. |
| Mutant: restore round-05 trailing-block text branch | In a temporary mutant of `src/loop/engine.rs` (restored after), the old trailing equal-text branch in `append_stop_block` makes `loop_engine_repeated_stop_block_appended_and_printed_once` fail at `tests/cli.rs:57650` (`waited for timeout`, no new block in events); restored code passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: lib 14 passed; blt-loop unit 62 passed; cli 703 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0.
- After the mutant check and restore: `cargo fmt --all -- --check` pass; all 4 `stop_block` tests pass; no `_engine` process left.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 97982403ee86 untracked e69de29bb2d1

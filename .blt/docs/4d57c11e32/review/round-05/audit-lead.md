# Audit: B190, round 05 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff f9f4c62c093f untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree gives `HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff f9f4c62c093f untracked e69de29bb2d1`. I changed no file of the worktree. Handoff `Contract notes: None`, so no contract note ID is missing. Reports used: this lead report only; the header names no other auditor report, and `blt-loop status B190` shows no other report.

## Findings

### lead-1 (P1) A repeated identical stop after `answer again` is missing from the events file and `navigate cruise` waits to the timeout

- Kind: normal use
- Where: `src/loop/engine.rs:308-335` (`trailing_block_start` and the trailing-block branch of `append_stop_block`), `src/loop/engine.rs:248-256` (`write_stop` clears the marker), `src/loop/cruise.rs:270-277` and `src/loop/cruise.rs:315-325` (`wait_cruise` returns only on a new `Stop:` event and prints the block in the fallback), `src/loop/engine/driver.rs:1226-1228` (`stop_issue` calls `append_stop_block`), `src/loop/engine.rs:1095-1101` (`wait_work` fallback).
- Problem: `write_stop` gives each stop occurrence a new `occurrence` and removes `stop-event`. The rendered stop block has no occurrence, so a repeated stop with the same kind, detail, round, lines and commands has the same bytes as the old block (for example `answer ID again` on a `not ready` proposed issue, or a `failed` role that fails again). `append_stop_block` sees no marker, finds the identical old block at the end of the events file, sees that the reader offset is at or past it (`start >= offset` is false), writes no marker and returns without appending. The events file gets no event for the new stop occurrence. `wait_cruise` returns at a stop only when the new events hold a `Stop:` line, so `navigate cruise` does not return at the stop and waits the full timeout (`BLT_LOOP_WAIT`, 540 s by default). It then prints the block from the fallback; every later `navigate cruise` prints the same block again while the stop is open, because `stop_block_announced` stays false. In `work`, `session wait` also finds no `Stop:` line in the events and prints the block from the fallback, and the new stop is missing from the events history. This breaks "Each stop prints one `Stop:` block" (design V2) and "The command returns at the first new stop, close, or end of the run, or after about 9 minutes" (design V1, Return).
- Reproduce: probe in a copy of the worktree (deleted): `cruise_setup` with claude; proposed issue `B1`; `navigate cruise B1` with `BLT_LOOP_WAIT=2` reaches `Stop: B1 round 00: not ready: proposed`; `answer B1 again --reason "still proposed"`; the running driver writes the stop again with a new `occurrence` and the same block text. `cruise/events` stays at 212 bytes and `events.offset` stays `212`. `navigate cruise` with `BLT_LOOP_WAIT=2` takes 2.03 s and prints the block from the fallback; a second `navigate cruise` with `BLT_LOOP_WAIT=1` takes 1.03 s and prints the same block again. In `work` on the same state, `events` stays at 212 bytes and `session wait` prints the block from the fallback. With the trailing-block branch of `append_stop_block` removed in a copy (mutant), `answer again` appends the new block (`events` 212 to 424 bytes), `navigate cruise` returns in 0.02 s and prints the block once, and the next wait does not print it.
- Expected: after `answer ID again` leaves the issue at a stop with the same block, the engine records the new stop occurrence in the events file and marks it announced. `navigate cruise` returns at the stop without waiting for the timeout and prints the `Stop:` block and its answer commands once; a later wait while that stop is open does not print the block again; `status ID` shows the same block; `session wait ID` in `work` reads the block from the events. Add a test for this normal repeated-stop flow; the round-05 new test does not catch it.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14 passed; blt-loop unit 62 passed; cli 702 passed, 1 ignored; loop_prompts 23 passed). `ps -eo args= | grep -c '[_]engine'` after the suite: 0. `blt-loop fingerprint` matches the handoff.
- Previous decision round-04 D1:
  - Post-append/pre-marker state: `tests/cli.rs:57524` `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` passes (ran it: 1 passed). I read its assertions at `tests/cli.rs:57577-57597`: one `Stop:` line and one set of answer lines in `navigate cruise`, `cruise/events` bytes equal the bytes after the test append, same block once in `status ID`. It starts the state with the block already appended at the end of `cruise/events`, no `stop-event` and a new stop occurrence; `append_stop_block` writes the marker at the trailing block and appends no second block.
  - Round-03 repeated-stop lost-event test: `tests/cli.rs:57458` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` passes (ran it: 1 passed).
  - Existing lost-stop event test: `tests/cli.rs:57398` `loop_engine_cruise_prints_stop_block_when_event_is_lost` passes (ran it: 1 passed).
  - Mutant M1 in a copy of the worktree (deleted): `wait_cruise` fallback checks `bytes_contain` on the whole `cruise/events` file instead of `stop_block_announced`; `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` fails at `tests/cli.rs:57501` with only the issue row and `Next:`; restored code passes. This confirms the handoff mutant claim and the round-04 done-when item.
- Mutants for the new test (copy of the worktree, deleted):
  - M2: `append_stop_block` back to append then `write_stop_marker`, with no trailing-block branch: `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` fails at `tests/cli.rs:57578` with two `Stop: B1 round 00: not ready: proposed` lines (`left: 2`, `right: 1`); restored code passes.
  - M3: remove only the trailing-block branch of `append_stop_block` (keep marker before append): the same test fails at `tests/cli.rs:57578` (`left: 2`, `right: 1`); restored code passes. M3 also makes the lead-1 probe append the repeated block and pass, which confirms the branch causes lead-1.
- Handoff evidence table (`handoff.md:27-29`): each named test line and assertion was read and run as listed above.
- Behavior points with new or changed tests in round 05: the D1 trailing-block recovery has mutants M2 and M3 and is caught by the new test; the repeated-stop normal flow has no test and is lead-1.
- No other code or document change is listed in the round-05 handoff; the body of `src/loop/engine.rs` and `tests/cli.rs` around the changed functions were read.

## Not verified

- The exact timing of a real driver kill between `append_events` and `mark_stop_block` was not raced; the round-05 test puts the state files in that state.
- A reader between `write_stop_marker` and `append_events` inside `append_stop_block` was not raced; by code reading `wait_work` breaks on `read_stop` and can print the block from the fallback before the append, then print it from the event on the next wait. A probe with a pause between the marker write and the append would confirm it.
- Other crash windows between state writes and event appends (for example `mark_done` before `append_events`) were not probed.
- Windows, long paths and case-insensitive file systems were not tested; the engine tests are unix-only.

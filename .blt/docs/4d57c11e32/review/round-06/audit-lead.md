# Audit: B190, round 06 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 97982403ee86 untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree gives `HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 97982403ee86 untracked e69de29bb2d1`. I changed no file of the worktree. Handoff `Contract notes: None`, so no contract note ID is missing. Reports used: this lead report only; the header names no other auditor report, and `blt-loop status B190` shows no other report.

## Findings

### lead-1 (P1) `navigate cruise stop` can end the run before the stopped states are written

- Kind: normal use
- Where: `src/loop/cruise.rs:658-723` (`stop_command` removes the IDs from the queue in `write_queue` at `:672`, before it writes `StoppedInfo` and `state=stopped` at `:716-717` for each issue), `src/loop/engine/driver.rs:146-165` (`tick_cruise` calls `finish_cruise` when the queue becomes empty), `src/loop/engine/driver.rs:254-266` (`finish_cruise`), `:311-370` (`end_events` counts only issues whose run state is `closed` or `stopped`).
- Problem: after `navigate cruise stop` empties the queue, a driver tick in the window before the stopped states are written sees no issues, ends the run, and builds the end report from the roster. The issues still have `state=running`, so the report is `Run ended: 0 issues: 0 closed, 0 stopped` and has no stopped rows. The stop command then writes the stopped states, so `status ID` shows them stopped but the run report is gone and wrong. The same output appeared once when `loop_engine_cruise_add_options_and_ended_read` failed at `tests/cli.rs:56231` during a full test run under load (in a copy with an unrelated mutant that does not touch this code); the test passes on a rerun.
- Reproduce: in a copy of the worktree, add a 500 ms sleep in `src/loop/cruise.rs` in `stop_command` after the `with_queue_lock` block (the queue is written, the stopped states are not yet written). Probe: two prepared issues, `navigate cruise B1 B2 --parallel 2` with `CRUISE_SLEEP=dev:30` and `BLT_LOOP_WAIT=1`; both run `dev`; `navigate cruise stop` prints `Stopped: B1 (dev, round 01, session ended)`, `Stopped: B2 (dev, round 01, session ended)`, `Next: none`; the next `navigate cruise` prints `Run ended: 0 issues: 0 closed, 0 stopped` and `Next: none` instead of `Run ended: 2 issues: 0 closed, 2 stopped` with two stopped rows.
- Expected: `navigate cruise stop` and the run end never race: after the command, the run report has `Run ended: N issues: 0 closed, N stopped` and one stopped row for each stopped issue (`ID  stopped: KIND, round NN (SIGNER: ANSWER: REASON)` as in design T8), with `Next: none`. Add a test that covers this order (for example a delay or a locked state between the queue change and the stopped states).

### lead-2 (P2) No test: the internal stop mark lines are removed from reader output

- Kind: normal use
- Where: `src/loop/engine.rs:341-356` (`strip_stop_marks`), `:602-647` (`peek_new_events`, `consume_events`), `tests/cli.rs:57626` (`loop_engine_repeated_stop_block_appended_and_printed_once`), `:57471`, `:57547` (the other stop block tests).
- Problem: round 06 adds the internal event line `# blt-loop stop OCCURRENCE` (`stop_mark_line`, `engine.rs:308-316`) and strips it from reader output in `strip_stop_marks`. The handoff says this keeps the visible `Stop:` block as in design V2. No test checks that the line is absent from `navigate cruise`, `session wait ID` or `status ID` output. A mutant that makes `strip_stop_marks` return the bytes unchanged (`bytes.to_vec()`) passes the four stop block tests and the full CLI suite (703 passed, 1 ignored), while the output of `navigate cruise` and `session wait ID` shows `# blt-loop stop OCCURRENCE` before each `Stop:` block.
- Reproduce: in a copy of the worktree, replace the body of `strip_stop_marks` with `bytes.to_vec()`; run `cargo test --locked --quiet --test cli` (passes) and run the proposed-issue flow from `loop_engine_repeated_stop_block_appended_and_printed_once`: `navigate cruise` prints `# blt-loop stop 4090976-...-0` before `Stop: B1 round 00: not ready: proposed`; after `answer B1 again` the next `navigate cruise` prints the new mark line. With the real code (probe with the same flow), neither output has a `# blt-loop stop` line.
- Expected: add checks in the stop block tests (cruise and `work`) that reader output has no line starting with `# blt-loop stop `, and a mutant that returns the raw marks fails.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14 passed; blt-loop unit 62 passed; cli 703 passed, 1 ignored; loop_prompts 23 passed). `ps -eo args= | grep -c '[_]engine'` after the suite: 0. `blt-loop fingerprint` matches the handoff.
- Previous decision round-05 D1:
  - The new test `tests/cli.rs:57626` `loop_engine_repeated_stop_block_appended_and_printed_once` passes (ran the four `stop_block` tests: 4 passed). I read its assertions at `tests/cli.rs:57636-57717`: cruise and work on a proposed issue stop with `not ready`; after `answer ID again` the wait returns in under 3 s (`BLT_LOOP_WAIT=5`), prints one `Stop:` block and both `Answer:` lines, the raw events file has two copies of the block, a second `navigate cruise` prints no block and `status ID` shows it once; the work part checks the same wait timing, block count and two copies in work `events`.
  - Changed test `tests/cli.rs:57471` `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` passes; it uses a new stop occurrence and its mark (`replace_occurrence`, `:57507`, and the append).
  - Changed test `tests/cli.rs:57547` `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` passes; it removes `stop-event`, appends `stop_mark("new-occurrence")` plus the visible block, and asserts one `Stop:` line, both `Answer:` lines, `events` bytes unchanged and `status ID` shows it once.
  - Existing `tests/cli.rs:57411` `loop_engine_cruise_prints_stop_block_when_event_is_lost` passes.
  - Handoff mutant claim: in a copy, changing `find_stop_block` to an equal-text search (the old trailing-block rule) makes `loop_engine_repeated_stop_block_appended_and_printed_once` fail at `tests/cli.rs:57650` with `waited for timeout` and no new block in events; restored code passes. This confirms the handoff mutant claim.
- Probes in a copy of the worktree (deleted):
  - Mark stripping: a proposed issue in cruise and in `work` prints the stop block once, with no `# blt-loop stop` line in `navigate cruise`, `status ID` or `session wait ID`. This is current behavior (see lead-2 for the missing test).
  - Marker written before the block append: stop file with a new occurrence and `stop-event` marker whose `start`/`end` point past the end of `cruise/events`, no marked block in events; the restarted driver appends the mark and block once, `navigate cruise` returns in under 3 s and prints the block once.
  - The stop race probe with the 500 ms pause reproduces lead-1 (see above).
- Mutants in a copy of the worktree (deleted):
  - Caught: equal-text `find_stop_block` fails the new test at `tests/cli.rs:57650` (`waited for timeout`), as the handoff claims.
  - Caught: deleting the `find_stop_block` recovery branch in `append_stop_block` fails `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` at `tests/cli.rs:57598` with two blocks (`left: 2`, `right: 1`).
  - Survived (finding lead-2): `strip_stop_marks` returning `bytes.to_vec()` passes the four stop block tests and a full CLI run (703 passed, 1 ignored); the probe shows the mark line in `navigate cruise` and `session wait` output.
- Behavior points with new or changed tests in round 06: the D1 repeated stop append and print-once has a mutant caught by the new test; the crash recovery by mark has a mutant caught by the changed round-04 test; the mark uniqueness is covered by the equal-text mutant and the new test; the stripped visible output has no test and its mutant survives (lead-2). No other point of the round-06 change has a new or changed test; text and document points need none.
- Handoff evidence table (`handoff.md:34-39`): each named line and assertion was read and run; all confirmed, except that the "mark lines are stripped before reader output" item has no test (lead-2).
- No other code or document change is listed in the round-06 handoff; the stop code in `src/loop/engine.rs`, its callers in `driver.rs`, `cruise.rs`, `answer.rs` and the stop tests were read.

## Not verified

- The lead-1 race was reproduced with an added 500 ms pause, not raced at its natural window; one full suite run under load hit the same output.
- A crash in the middle of the `append_events` write (a partial mark or partial block) was not probed; by code reading the next append would write a full record after the partial bytes.
- Other crash windows between state writes and event appends remain unprobed.
- Windows, long paths and case-insensitive file systems were not tested; the engine tests are unix-only.

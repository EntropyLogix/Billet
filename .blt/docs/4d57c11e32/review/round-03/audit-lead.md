# Audit: B190, round 03 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 86782f6bc6ce untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree gives `HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 86782f6bc6ce untracked e69de29bb2d1`. I changed no file of the worktree. Handoff `Contract notes: None`, so no contract note ID is missing. Reports used: this lead report only; the header names no other auditor report, and `blt-loop status B190` shows no other report.

## Findings

### lead-1 (P2) Cruise hides a repeated Stop block when the new event is lost

- Kind: forced failure
- Where: `src/loop/engine.rs:411-418` (`contains_bytes` reads the whole events file), `src/loop/engine/driver.rs:153-162` (restarted driver appends a block only when the whole file lacks it), `src/loop/cruise.rs:315-325` (`wait_cruise` fallback uses `contains_bytes` on the whole file)
- Problem: when a stop is answered with `again` and the issue stops with the same block text (for example `not ready` for a proposed issue), the new block equals the old block. If the engine dies between `write_stop` and `append_events` (or that append is lost), the events file still holds the earlier identical block. The restarted driver and `wait_cruise` find it with `contains_bytes` and add nothing. `navigate cruise` then prints `Issues:` and `Next: answer each stop above, then run blt-loop navigate cruise again` with no `Stop:` block and no answer command, while `status ID` prints the block. This breaks "Each stop prints one `Stop:` block" and the round-02 D6 fallback in this case.
- Reproduce: probe in a copy of the worktree (deleted): `cruise_setup` with claude; a proposed issue `B1`; `navigate cruise B1` with `BLT_LOOP_WAIT=2` reaches `Stop: B1 round 00: not ready: proposed`; save `<state>/B1/stop`; kill the cruise driver; run `answer B1 again --reason "still open"` with `BLT_LOOP_INTERNAL=1`; write the saved stop file back and remove the `answer` file (the state between `write_stop` and `append_events` for the repeated stop); `navigate cruise` with `BLT_LOOP_WAIT=1` prints `Issues:\n  B1  stop: not ready\nNext: answer each stop above, then run blt-loop navigate cruise again\n` with no `Stop:` line; `status B1` prints the block.
- Expected: `navigate cruise` (restarted driver or wait fallback) prints the block from the stop file and its answer command, as it does when the events file has no block at all. The check uses the current stop occurrence or only events not yet read, not an identical block anywhere in the events file.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (cli 700 passed, 1 ignored; blt-loop unit 62 passed; loop_prompts 23 passed). `ps -eo args= | grep -c '[_]engine'` after the suite: 0. `blt-loop fingerprint` matches the handoff.
- Round-02 decision items checked:
  - D1 / lead-1: `session_stop` removes a stopped cruise issue from the queue (`src/loop/session.rs:1630-1632`); `loop_engine_session_stop_removes_cruise_queue_id` passes; removing that call fails the test at `tests/cli.rs:57236`.
  - D2 / lead-2: the git wrapper matches `git -C MAIN worktree add` and the test passes in 2.76 s; removing the `dev-prepare.lock` block fails with `worktree preparations overlapped` at `tests/cli.rs:58129`.
  - D3 / lead-3: `process_answer` removes an answered-stop cruise issue from the queue (`src/loop/engine/driver.rs:483-485`); `loop_engine_answer_stop_removes_cruise_queue_id` passes; removing that call fails at `tests/cli.rs:57298`.
  - D4 / lead-4: `wait_work` routes a cruise issue to `wait_cruise_issue` (`src/loop/engine.rs:915-917`); `loop_engine_session_wait_restarts_cruise_driver` passes; removing that branch fails at `tests/cli.rs:57155`.
  - D5 / lead-5: a closer question releases the run lock (`src/loop/engine/driver.rs:573-575`); `loop_engine_closer_question_releases_close_lock` passes; removing that call fails at `tests/cli.rs:57489`.
  - D6 / lead-6: `wait_cruise` and the restarted cruise driver add a missing stop block from the stop file (`src/loop/cruise.rs:314-325`, `src/loop/engine/driver.rs:153-162`); `loop_engine_cruise_prints_stop_block_when_event_is_lost` passes; removing both fallbacks fails at `tests/cli.rs:57429`; the repeated-block case fails (lead-1).
  - D7 / lead-7: the add path dedupes IDs with `seen` (`src/loop/cruise.rs:424-430`); `loop_engine_cruise_add_dedupes_ids` passes; removing the seen check fails at `tests/cli.rs:57345`.
  - D8 / lead-8: `stop_command` falls back to the issue round and next-step role (`src/loop/cruise.rs:688-706`); `loop_engine_cruise_stop_reports_role_and_round_without_session` passes; removing the fallbacks fails at `tests/cli.rs:57384`.
  - D9 / lead-9: `loop/README.md:666` says `Next:`; no lowercase `next:` remains in the file.
  - D10 / lead-10: `.blt/docs/4d57c11e32/design.md:345` has the `Next:` line for `designer=maybe`; text only, no code change.
  - D11 / lead-11: `answer again` at a failed rework calls `rework_issue` (`src/loop/engine/driver.rs:424-432`, `:513`); `loop_engine_failed_rework_gives_failed_stop` passes; removing the branch fails at `tests/cli.rs:57798`.
- Mutants in a copy of the worktree (copy and probes deleted): caught for D1, D2, D3, D4, D5, D6, D7, D8 and D11 by their named tests as listed above. Points without mutants: D9 and D10 are text or document points and need none. All round-03 behavior points with new or changed tests have mutants.
- Handoff evidence table: each named test line and assertion was read and run; all passed except the D6 fallback gap in lead-1.

## Not verified

- The round-02 race in `cruise::stop_command` (queue written before state and `StoppedInfo`) is still not reproduced.
- Other crash windows between state writes and event appends (for example `mark_done` before `append_events`) were not probed.
- Windows, long paths and case-insensitive file systems were not tested; the engine tests are unix-only.

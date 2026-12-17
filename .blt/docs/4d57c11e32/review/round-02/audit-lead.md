# Audit: B190, round 02 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 883f5f1ef8ba untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree gives the same line. I changed no file of the worktree. Handoff `Contract notes: None`, so no contract note ID is missing. Reports used: this lead report only; the header names no other auditor report, and `blt-loop status B190` shows no other report.

## Findings

### lead-1 (P2) `session stop` on a cruise issue leaves it in the cruise queue

- Kind: normal use
- Where: `src/loop/session.rs:1601-1660` (`session_stop`), `src/loop/engine.rs:804-815` (`in_live_cruise_run`), `src/loop/cruise.rs:415` (add checks `queue.contains`)
- Problem: `session_stop` writes `stopped` state and stops the sessions of an engine cruise issue, but it does not take the ID out of the cruise queue. `navigate cruise ID` then prints `Already in the run: ID` and cannot add it; `work ID` refuses because `in_live_cruise_run` still finds the ID in the live queue, and its `Next:` tells the person to run `session stop ID` again. The command's own line says `a new run starts with blt-loop work ID`. The issue cannot be added or worked again until the whole cruise run ends.
- Reproduce: probe in a copy of the worktree (not kept): two prepared issues B1, B2, `navigate cruise B1 B2 --parallel 2` with `CRUISE_SLEEP=dev:30`, `BLT_LOOP_WAIT=1`; `session stop B1` prints `Stopped: 01-dev` and `The run of B1 is stopped; a new run starts with blt-loop work B1`; `<state>/cruise/queue` still contains `B1` and `B2`; `work B1` exits 2 with `blt-loop: B1 has a running run or session; work starts no second one.` and `Next: wait for it with blt-loop session wait B1, or stop it with blt-loop session stop B1`; `navigate cruise B1` prints `Already in the run: B1`.
- Expected: a stopped cruise issue is no longer in the cruise queue, as with `navigate cruise stop` and `answer ID stop`; `work B1` and `navigate cruise B1` work again (or `session stop` refuses for a cruise issue and names `navigate cruise stop`).

### lead-2 (P2) The worktree preparation test does not test serialization; its claim in the handoff is false

- Kind: normal use
- Where: `tests/cli.rs:57680-57686` (`loop_engine_worktree_preparation_runs_one_at_a_time` wrapper), `src/loop/review_role.rs:613-628` (`worktree_add` runs `git -C MAIN worktree add ...`), `src/loop/session.rs:668-686` (`prepare_dev` lock)
- Problem: the git wrapper tests `[ "$1" = "worktree" ] && [ "$2" = "add" ]`, but the invocation is `git -C <main> worktree add ...`, so `$1` is `-C` and the wrapper never makes the directory, writes `wt-overlap`, or sleeps. The test passes in 0.58 s and the `dev-prepare.lock` serialization is still untested. The handoff claim `Without dev-prepare.lock the marker is written` is not true.
- Reproduce: in a copy, remove the lock block in `prepare_dev` (`src/loop/session.rs:668-686`); run `cargo test --test cli loop_engine_worktree_preparation_runs_one_at_a_time`: it passes in 0.58 s, with no `wt-overlap` file.
- Expected: the wrapper matches the real `git -C ... worktree add` call (or wraps it in another way) and the test fails, with an overlap marker, when `dev-prepare.lock`/`File::lock` is removed.

### lead-3 (P2) No test: `answer stop` takes the ID out of the cruise queue

- Kind: normal use
- Where: `src/loop/engine/driver.rs:464-466` (`process_answer` `stop`), `tests/cli.rs:57120` (`loop_engine_stop_removes_id_and_modes_refuse_live_runs` uses only `navigate cruise stop`)
- Problem: the round-02 change adds `engine::remove_from_cruise_queue` for an `answer stop`, and handoff evidence `lead-3 / 2-2` names `loop_engine_stop_removes_id_and_modes_refuse_live_runs` as proof. That test only calls `navigate cruise stop`, never `answer stop`. A mutant that deletes the `remove_from_cruise_queue` call in `process_answer` passes all four point tests (`loop_engine_stop_removes_id_and_modes_refuse_live_runs`, `loop_engine_stop_of_one_issue_does_not_stop_others`, `loop_engine_not_ready_stops_and_again`, `loop_engine_answer_refusals_and_cruise_stop_named`). With the mutant, the issue stays in the queue and cannot be worked or added again (same state as lead-1).
- Reproduce: in a copy, delete `engine::remove_from_cruise_queue(&issue.root, &issue.id)?;` in `process_answer`; run the four tests above: all pass. With the mutant, a probe with a proposed issue B1 and a running prepared issue B2 prints after `answer B1 stop --reason leave`: queue still `B1 B2`, `work B1` exits 2, `navigate cruise B1` prints `Already in the run: B1`.
- Expected: a test where `answer ID stop` on a stop that allows `stop` (for example `not ready`) removes the ID from the cruise queue, and `work ID` and `navigate cruise ID` work again; the mutant fails that test.

### lead-4 (P2) No test: `session wait ID` on a cruise issue waits on the cruise run and restarts its driver

- Kind: normal use
- Where: `src/loop/engine.rs:906-908` (`wait_work` cruise branch), `tests/cli.rs:57060` (`loop_engine_session_wait_on_cruise_issue_starts_no_work_driver` accepts `running`)
- Problem: removing the `run_kind() == "cruise"` branch in `wait_work` passes the round-02 test for 2-1: `ensure_work_driver` still blocks a work driver, the test accepts `running`, and it never kills the cruise driver. With the mutant, `session wait ID` on a cruise issue does not read the cruise events, does not restart the cruise driver when it is gone, and leaves the issue stuck.
- Reproduce: in a copy, delete `if run.state().run_kind() == "cruise" { return wait_cruise_issue(run, timeout_secs); }` at `src/loop/engine.rs:906-908`; `cargo test --test cli loop_engine_session_wait_on_cruise_issue_starts_no_work_driver` passes. With the mutant, kill the cruise driver during a dev session, then run `session wait ID --timeout 10`: it prints `running` and `Next: blt-loop session wait ID` and the issue stays `claimed`, with no restart.
- Expected: a test that kills the cruise driver and calls `session wait ID`; it prints the cruise events, the cruise driver restarts and goes on (issue closes, no second role session), and the mutant fails.

### lead-5 (P2) No test: a closer question releases the close lock for other issues

- Kind: normal use
- Where: `src/loop/engine/driver.rs:553-555` (release on a closer question in `process_completed`), `tests/cli.rs:57512` (`loop_engine_closer_question_stop_and_session_answer` has one issue)
- Problem: removing the `release_run` call when a closer writes a question passes both `loop_engine_closer_question_stop_and_session_answer` and `loop_engine_stop_of_one_issue_does_not_stop_others`. By code read (`busy_holder` in `driver.rs:1098-1128`), with the mutant another issue's closer sees the first issue's `run` lock and prints `waits for the close of B1` instead of closing while B1 waits for the person. That breaks `A stop of one issue does not stop the others`.
- Reproduce: in a copy, delete `if role == "closer" { let _ = close_lock::release_run(...); }` at `driver.rs:553-555`; run the two tests above: both pass. Current code releases the lock; probe with two accepted issues and `CRUISE_QUESTION_ROLE=closer` shows B1 at `question of the closer` and B2 closer starts and closes in parallel.
- Expected: a test with two accepted issues where B1's closer asks a question and B2's closer starts and closes while B1 waits for the answer; the mutant fails because B2 prints `waits for the close of B1`.

### lead-6 (P2) Cruise runs print no `Stop:` block when the stop event is lost

- Kind: forced failure
- Where: `src/loop/cruise.rs:255-336` (`wait_cruise` only looks at the event file), `src/loop/engine.rs:983-989` (`wait_work` renders the block from the stop file), `src/loop/engine/driver.rs:1211-1213` (`write_stop` then `append_events`)
- Problem: if the engine dies between writing the stop file and appending the `Stop:` block to the event file (or the event lines are lost), a restarted driver sees the stop file (`drive_issue` returns) and appends nothing. `navigate cruise` never reads the stop file for the block: after its wait it prints the `Issues:` table with `stop: preparation` and `Next: answer each stop above, then run blt-loop navigate cruise again`, without any `Stop:` block or answer command above. `status ID` prints the block, and `wait_work` has the fallback.
- Reproduce: probe in a copy: `navigate cruise B1` on an unprepared issue reaches the `preparation` stop; kill the driver, write an empty `cruise/events`, delete `cruise/events.offset`, run `navigate cruise` with `BLT_LOOP_WAIT=1`: output is `Issues:\n  B1  stop: preparation\nNext: answer each stop above, then run blt-loop navigate cruise again\n` with no `Stop:` line; `status B1` shows the block.
- Expected: `navigate cruise` (or the restarted driver) prints the `Stop:` block from the stop file when the events do not have it, as `wait_work` does; a test covers the lost-event state.

### lead-7 (P3) Duplicate IDs on add print a false `Already in the run` and a double `Added` row

- Kind: normal use
- Where: `src/loop/cruise.rs:410-451` (add path; the new-run path dedupes with `seen` at `:486-490`, the add path does not)
- Problem: while a run is active, `navigate cruise B2 B2` (B2 not in the run) prints `Already in the run: B2` and `Added:   B2, B2`, runs `new_issue_state` twice for B2, and then `append_queue` reports B2 as already added.
- Reproduce: probe in a copy: active run with B1; `navigate cruise B2 B2` with `BLT_LOOP_WAIT=1`; output starts `Already in the run: B2\nAdded:   B2, B2\n`.
- Expected: duplicate IDs in the arguments are added once and printed once (`Added:   B2`), with no `Already in the run` for an ID that was not in the run.

### lead-8 (P3) `navigate cruise stop` prints empty role and round for an issue with no session

- Kind: normal use
- Where: `src/loop/cruise.rs:663-709` (`stop_command`: fallback reads `last-role`/`last-round` progress, which are empty before any session; no fallback to `issue.rounds`)
- Problem: design V6 gives `Stopped: B12 (dev, round 02, session ended)`. Stopping an issue at the `preparation` stop, or one still waiting for a free place, prints `Stopped: B1 (, round , not running)` with an empty role and an empty round.
- Reproduce: probe in a copy: `navigate cruise B1` on an unprepared issue reaches `preparation`; `navigate cruise stop B1` prints `Stopped: B1 (, round , not running)` and `Next: none`.
- Expected: the V6 line has a non-empty role and round, for example `round 00` before the first review round, not empty fields.

### lead-9 (P3) README Navigator has lowercase `next:`

- Kind: normal use
- Where: `loop/README.md:666`
- Problem: the new Navigator paragraph says `` `next:` says `run blt-loop navigate cruise again` ``. Design T3 and the accessibility rule use the fixed label `Next:`, and every command prints `Next:`.
- Reproduce: read `loop/README.md:666`.
- Expected: `Next:`.

### lead-10 (P3) Design T5 omits the `Next:` line for `designer=maybe`

- Kind: normal use
- Where: `.blt/docs/4d57c11e32/design.md:345` (T5 bullet), `src/loop/answer.rs:218-223` (code returns `Some(&prepare_full)`)
- Problem: T5 says `answer refusals (each with a Next:)`, but the bullet `blt-loop: designer=maybe is not valid; use needed, no or done.` has no `Next:`; the code prints `Next: blt-loop answer B14 prepare designer=needed|no|done architect=needed|no|done contract-audit=needed|no|done auditors=lead|extra --reason TEXT`.
- Reproduce: compare `design.md:345` with `answer.rs:218-223` and `tests/cli.rs` `loop_engine_preparation_stops_and_answers` assertion on `designer=maybe`.
- Expected: T5 lists that `Next:` line (designer text change, text only).

### lead-11 (P3) In cruise, `answer again` at a failed rework stop returns to `changes needed` and does not retry the rework

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:413-431` (`process_answer` `again` resets role counters only when `stop_role` is set; `rework_issue` failed stops have no role), `:474-497` (`rework_issue`), `:1034-1053` (`Lead` branch)
- Problem: after `answer ID rework` fails `blt rework`, the stop is `failed` with `Log: blt failed: rework failed` and answers `again`/`stop`. Answering `again` in cruise writes `failed round 01: again: ...`, does not call `blt rework` again, and prints the `changes needed` stop again. In `work`, the next tick calls `rework_issue` again. The modes differ here beyond the named `changes needed` difference, and V3 says `again` runs the stopped step again.
- Reproduce: probe in a copy with a failing `blt` wrapper for `rework`: prepared issue B1 with `CRUISE_VERDICT_R01=changes needed`; `navigate cruise B1` reaches `changes needed`; `answer B1 rework --reason "please fix"` -> next `navigate cruise` prints `Stop: B1 round 01: failed`; `answer B1 again --reason "try again"` -> `navigate cruise` prints `Stop: B1 round 01: changes needed`; `rework-calls` does not grow after `again`.
- Expected: `again` at a failed rework stop runs the rework again (or work and cruise behave the same way); a test covers it.

## Verified claims

- Gates in `/config/workspace/Billet-b190`: `cargo fmt --check` (exit 0), `cargo clippy --all-targets -- -D warnings` (exit 0), `cargo test` (lib 14, blt-loop unit 62, cli 693 passed 1 ignored, loop_prompts 23; exit 0). After the full suite `ps -eo pid,args | grep '[_]engine'` is empty.
- Code state: `blt-loop fingerprint` gives `HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 883f5f1ef8ba untracked e69de29bb2d1`, the handoff's line. `Contract notes: None`; no contract note ID is missing.
- Round-01 decision items checked:
  - lead-1 cleanup: `cleanup_test_processes` and `impl Drop for Supervised` (`tests/cli.rs:12676-12711`) kill engines and assert none stay; the full run left no engine process.
  - lead-2 / 2-1: `ensure_work_driver` returns for `run_kind() == "cruise"` (`engine.rs:679`), `wait_work` routes cruise issues to `wait_cruise_issue` (`engine.rs:906-908`), and the new test passes. The routing is untested (lead-4).
  - lead-3 / 2-2: `stop_command` removes IDs from the queue (`cruise.rs:640-655`); `process_answer` removes the ID (`driver.rs:464-466`); the new stop test passes. The `answer stop` removal is untested (lead-3), and `session stop` still leaves the ID in the queue (lead-1).
  - lead-4 / 2-3: `reset_issue_state` clears `reported`, `statsline`, `stopped` (`engine.rs:578-593`); the reopen test passes and fails when `reported`/`statsline` are removed (mutant below).
  - lead-5 / 2-4: `session_stop` writes `StoppedInfo` and `state=stopped` before killing sessions (`session.rs:1603-1631`); `process_completed` skips exit `stopped` (`driver.rs:513-519`); `loop_engine_session_stop_has_no_failed_stop` passes.
  - lead-6 / 2-5: `rework_issue` is used in the three places (`driver.rs:445`, `626`, `1051`) and an error writes a `failed` stop (`driver.rs:481-496`); `loop_engine_failed_rework_gives_failed_stop` passes. `again` at that stop differs by mode (lead-11).
  - lead-7: tests for 2-6, 2-7, 2-8, 2-9, 2-13 exist; 2-6/2-7/2-8/2-9 read as covering their points. 2-13's test does not test serialization (lead-2), and the closer-question lock release is untested (lead-5).
  - lead-8: tests for 2-10, 2-11, 2-12 exist and pass; the code takes the lock in every close form, archive forms wait and free, and `record_free` checks the driver pid and closer session.
  - lead-9: 2-14 and 2-15 tests pass and the code treats an invalid stop file as missing and ends an empty queue; 2-16 design T5 has the refusal texts, but the `designer=maybe` bullet lacks its `Next:` (lead-10).
- Handoff evidence table: read the named tests and the claimed lines; all confirmed except `lead-7 / 2-13` (false, lead-2), `lead-3 / 2-2` stop-test scope (lead-3), and `lead-7 / 2-7` lock scope (lead-5). The round-01 test failures/finding notes are not repeated here.
- First-round tool/command cases beyond round-01: file and stop/queue failure states were checked again in the round-02 fixes (invalid stop file, missing queue, failed start, failed rework). Other OS, long paths and case-insensitive file systems were not tested (tests are unix-only).
- Mutants in a copy of the worktree (the copy and all probes were deleted):
  - Caught: removing `reported`/`statsline` from `reset_issue_state` fails `loop_engine_reopen_new_run_reports_again_and_new_stats`; changing the question check to `question_pending && role != "closer"` fails `loop_engine_closer_question_stop_and_session_answer`.
  - Survived (findings): removing the cruise branch in `wait_work` passes `loop_engine_session_wait_on_cruise_issue_starts_no_work_driver` (lead-4); removing `remove_from_cruise_queue` in `process_answer` passes the four stop tests (lead-3); removing the `dev-prepare.lock` block in `prepare_dev` passes `loop_engine_worktree_preparation_runs_one_at_a_time` in 0.58 s (lead-2); removing `release_run` on a closer question passes the closer-question and stop-one tests (lead-5).
  - Points without mutants: text and document points (README `Next:`, design T5 `Next:`, config `parallel` text) need none; points checked by a probe or code read with round-01 evidence (not a new or changed test of this round) were not mutated again, per the later-round rule.

## Not verified

- A race in `cruise::stop_command`: the queue is written at `cruise.rs:640-656` before `state=stopped` and `StoppedInfo` at `:676-689`; a driver tick in between could finish the run with `Run ended: 0 issues` and lose the stopped row. Not reproduced; a test would pause the driver between those writes.
- Other crash windows between state writes and event appends (for example `mark_done` before `append_events` in `process_completed`, `driver.rs:558-596`) could lose a `Step:` line; not probed.
- Windows, long paths and case-insensitive file systems were not tested; this host is Linux and the engine tests are unix-only.

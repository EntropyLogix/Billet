# Audit: B252, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B252` printed `Code: matches the handoff (HEAD 5740ace442a176068acef8c04872ab1939a4809d diff 2f7e21710b3f untracked e69de29bb2d1)`. I read the diff of `src/loop/engine/driver.rs`, `src/loop/session.rs`, `src/loop/session_state.rs` and `tests/cli.rs` against `HEAD` in `/config/workspace/Billet-b252`.

## Findings

### lead-1 (P2) The edited real launch test has a race and failed the full suite once

- Kind: normal use
- Where: `tests/cli.rs:22737-22743` (`loop_work_engine_saves_a_real_failed_launch_after_info`); the window is in `src/loop/session.rs:1392-1409` (`new_session_dir` makes `sessions/02`, then `supervised`, the lock and `info` come later).
- Problem: After `answer again`, the test waits until `sessions` has two entries, then at once asserts `sessions/02/info` is a file. The directory exists before `info` is written, so the assert can run in that window. The contract needs the full suite to pass; the handoff says it passed.
- Reproduce: `cargo test --locked --offline --quiet` in the worktree. First run: `loop_work_engine_saves_a_real_failed_launch_after_info --- FAILED`, `panicked at tests/cli.rs:22743:5`, `946 passed; 1 failed`. A second full run and six single runs of the test passed. The line is old (base `tests/cli.rs:22418`), but this round edits this test.
- Expected: The test waits for `sessions/02/info` (not only for the directory count) before it asserts, and the full suite passes on each run.

### lead-2 (P2) No test for `session stop` when the live lock is held and `exit` is saved

- Kind: normal use
- Where: `src/loop/session.rs:2668-2673`.
- Problem: The change adds two results for a held live lock with no running process: refuse when there is no `exit` (tested), and treat the session as idle when `exit` exists (the handoff says "reviewed in code"). No test covers the second result.
- Reproduce: In a copy, remove the `if dir.join("exit").is_file() { idle_locks.push(report_lock); continue; }` block, so stop refuses for a session that has ended. `loop_session_stop_refuses_while_start_holds_lock_before_pid` and `loop_session_wait_and_stop_report_damaged_supervised` both pass. A probe on the real code (hold an exclusive lock on `supervised` of a session with a question) shows the two results: without `exit`, exit code 2 with `the session 01-dev is still starting and cannot be stopped yet.`; with `exit` `0\n`, exit code 0 with `No session of B1 was running.`
- Expected: A test holds the live lock with a saved `exit` and checks that `session stop` succeeds and does not say the session is still starting.

### lead-3 (P2) A damaged `supervised` file of an ended session blocks `session stop`

- Kind: forced failure
- Where: `src/loop/session.rs:2656-2666` (`session_stop`); `src/loop/session.rs:2019-2029` (`session_report`).
- Problem: Case group: `supervised` cannot be opened as a regular file (directory, FIFO, no read permission) in a session that has already ended (`exit` saved, already reported). `session stop` now refuses for the whole run until the person repairs a file of a session that does not run. In the base, `Err(_)` in `session_stop` made the session idle, so stop worked. `session wait` also prints the error on each call, and because `ReportState::Error` ends the wait loop at once, it cannot wait for another session of the same run.
- Reproduce: Probe test in a copy: `session start ID dev` with the fake agent, `session wait` (`01-dev: ended, exit code 0`), then make `supervised` a directory. `session wait ID --timeout 0`: `01-dev: cannot check live lock (supervised is not a regular file)` and `Next: check the session files in .../sessions`. `session stop ID`: exit code 2, `blt-loop: cannot check live lock of 01-dev (supervised is not a regular file).` The same with a regular `supervised` at mode `000`: `Permission denied (os error 13)` in both commands. After the file is repaired, stop prints `No session of B1 was running.` and exit code 0.
- Expected: When the session has a saved `exit` and no running process, a bad `supervised` file does not block `session stop` and does not stop `session wait` from waiting for other sessions. The refusal and the error with `Next:` stay for sessions that have no saved `exit` (the case tested now).

### lead-4 (P3) Resume refusals for a bad `supervised` file give no next step

- Kind: forced failure
- Where: `src/loop/session.rs:2443-2459`.
- Problem: Both new refusals (`the supervised file of 01-dev is missing, so blt-loop cannot resume it.` and `cannot open the supervised file of 01-dev (...)`) pass `None` as the next step. The question stays open and the person gets no action. The refusal just above for a missing session id gives a `Next:` line.
- Reproduce: `loop_session_answer_refuses_missing_or_damaged_supervised` shows the stderr; it has no `Next:` line (code reading of the `crate::refuse(..., None)` calls and `src/loop/main.rs:129-140`).
- Expected: Each of these refusals prints a `Next:` line with an action the person can take (for example stop the run and start the role again, or check the session files), and the test checks it.

## Verified claims

- Gates (worktree): `cargo fmt --all -- --check` exit 0; `git diff --check` exit 0; `cargo clippy --locked --offline --quiet --all-targets -- -D warnings` exit 0; Windows target `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings` exit 0 (in a copy with the same sources). Full suite: first run 1 failure (see `lead-1`), second run all passed (14, 0, 92, 947 + 1 ignored, 23).
- r03 `lead-3` (bad exit text): `session_failed_start` (`src/loop/session_state.rs:335-353`) strips trailing `\n` and fails empty, `1`, and non-digit text other than `stopped`/`gone`. Unit test and `loop_session_wait_treats_bad_exit_text_as_failed_start` pass. Probe: engine `session wait` with `exit` `incomplete\n` prints `Stop: B1 round 01: failed` and the `again`/`stop` `Next:` (the engine path at `src/loop/engine/driver.rs:838` uses the same function).
- r03 `lead-4` (stop before PID): `loop_session_stop_refuses_while_start_holds_lock_before_pid` passes and checks exit code 2, the text, `Next:` and `state=running`. Probe: the same refusal comes while a lock is held during a resume with no `exit`.
- r03 `lead-5` (resume with missing `supervised`): `loop_session_answer_refuses_missing_or_damaged_supervised` passes; it checks no new `supervised`, no `answered`, unchanged `exit`, `reported` and question. Code reading: no state changes before `lock_session_live` at `src/loop/session.rs:2443`.
- r03 `lead-6` (first stop before `mark_done`): the test pauses at `BLT_LOOP_TEST_FAILED_LAUNCH_DONE_GATE` and checks `stop` before `engine_done`. `engine::pause_at_gate` returns at once without its variable (`src/loop/engine.rs:1447-1456`).
- r04 `lead-2` (damaged `supervised`): `loop_session_wait_and_stop_report_damaged_supervised` passes for a directory and a FIFO (2 s hang guard).
- Mutants (copy in a temporary directory, the named tests only):
  - lead-3: drop the non-digit clause: caught (unit test and CLI test); drop the newline strip: caught (both); fail `gone`: caught (unit test).
  - lead-4: treat held lock with no PID and no `exit` as idle: caught (`tests/cli.rs:21730`).
  - lead-4: drop the idle result for held lock with `exit`: not caught, see `lead-2`.
  - lead-5: refuse missing file through the old `?` path: caught (`tests/cli.rs:21799`).
  - lead-6: save the stop after `mark_done`: caught (`tests/cli.rs:22656`).
  - r04 lead-2: drop the check before open: caught (FIFO hang guard); drop both regular-file checks: caught (both tests); stop treats a lock error as idle: caught; wait drops the new `Next:`: caught.
  - Dropping only the check after open in `open_supervised` is not caught; it guards a change of the path between the two calls, which no test can make in a stable way. I do not count it as a contract point.
- Files: checked by a probe (missing, directory, FIFO, unreadable `supervised`; bad, empty and valid `exit`). See `lead-3`.
- Failure in the middle of a change: checked by a probe and test (`session answer` refuses before it changes the question, `answered`, `exit` or `reported`; stop refuses before it changes the run state).
- Parallel work: checked by a probe (stop while a start holds the lock; stop while a resume holds the lock with and without `exit`). Other issues changing main: not used here, because these paths read only session files of one issue.
- Repository (submodules, nested checkouts, renames, long histories): not used here, because no changed code reads git state.
- System: Linux, git 2.43.0; Windows target lint passed. Case-folding file systems and long paths: not used here, because the code uses fixed file names inside the session directory. FIFO is Unix only; the Windows path uses the same regular-file checks.
- Run again or stopped in the middle: checked by a probe (`session stop` twice after repair; `session wait` again after a saved failed start prints `No session of ... is running or waiting to be reported.`, also in the test).

## Not verified

- `cruise stop` uses `stop_sessions_of` (`src/loop/session.rs:2583-2604`), which still skips a session whose start holds the live lock before PID. The contract names a manual start only; I did not probe cruise stop during an engine launch. A probe holding an engine launch at `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE` while `navigate cruise stop` runs would show it.
- No Windows runtime: the Windows build passed lint only.

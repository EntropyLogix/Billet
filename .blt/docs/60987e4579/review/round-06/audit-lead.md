# Audit: B248, round 06 (lead)

## Verdict

accepted

No fault in normal use that breaks the contract. Round 05 D1 and D2
are done. Three small points remain; all are rare cases or missing
tests for rare cases (see Findings). Under the navigator note of
2026-12-21 18:57:10 they are proposals, not rework.

## Code state

`Code:` line: matches the handoff (HEAD `da586d9b846c`, diff
`0a942fee3367`, untracked `e69de29bb2d1`). Audited in
`/config/workspace/Billet-b248`. Probes and mutants ran in a copy in
`/tmp/b248-audit/copy`.

## Findings

### lead-1 (P3) No test for a zero or negative PID

- Kind: forced failure
- Where: `src/hold.rs:24-26`; tests `tests/cli.rs:20926`,
  `tests/cli.rs:20971`, unit test `pid_running_sees_this_process_and_rejects_bad_input`
  in `src/loop/session_state.rs`.
- Problem: The contract says zero and negative PIDs do not give
  `running`. The code is right, but no test writes `0` or `-1` in
  `pid`. A mutant that removes the `pid <= 0` check passes the full
  suite (`cargo test --locked --offline --quiet`: all pass). With
  that mutant, `kill(0, 0)` and `kill(-1, 0)` succeed, so such a part
  looks live.
- Reproduce: In a copy, remove `if pid <= 0 { return false; }` from
  `src/hold.rs`. Run the full suite: it passes. My probe (a session
  dir with `info` and `pid` = `0\n`, `-1\n`, empty, `abc\n`; `session
  wait ID --timeout 5`) fails on the mutant and passes on the
  handoff code (each part: `ended, the process is gone without an exit
  code`).
- Expected: A test with `pid` `0` and `-1` that fails when the check
  is removed.

### lead-2 (P3) No test for answer and stop when the report stays busy

- Kind: forced failure
- Where: `src/loop/session.rs:2349-2364` (`session_answer`),
  `src/loop/session.rs:2610-2624` (`session_stop`),
  `src/loop/session.rs:2560-2568` (`stop_sessions_of`);
  `REPORT_LOCK_TIMEOUT` = 30 s in `src/loop/session_state.rs:237`.
- Problem: The contract says a command that cannot take report
  ownership writes no state and gives a `Next:` wait action after its
  timeout. Only `session wait` has a test for this. The handoff says
  answer and stop have no test because the time limit is 30 s.
  Mutant: in `session_stop`, skip a part with a busy report (as
  `stop_sessions_of` does) and do not refuse. The full `tests/cli.rs`
  run passes (902 passed). With it, stop would say no session runs
  while a role runs.
- Reproduce: Apply the mutant above in a copy; `cargo test --locked
  --offline --quiet --test cli`: 902 passed, 0 failed.
- Expected: A test that holds `report.lock` past a short time limit
  for `session answer` and `session stop`, and checks the refusal,
  the `Next:` line, and unchanged `info`, `exit`, `ended`,
  `reported`. This needs a way to make the limit short in tests.

### lead-3 (P3) Stop does not act on a live start before PID

- Kind: normal use (narrow timing window)
- Where: `src/loop/session.rs:2522-2530` (`stop_session_dir` needs a
  PID), `src/loop/session.rs:2628-2642`.
- Problem: While a launcher owns the part before the worker writes
  `pid`, `session stop ID` sees the part as live (`LiveLock::Held`)
  but stops nothing. It prints `No session of ID was running.` Then
  the worker starts and runs to the end. The contract only says stop
  records `stopped` for a live part, so this is not a contract break.
  This is the case "a stop before a PID in a manual start" that is
  already in proposal B252.
- Reproduce: Probe `zprobe_stop_before_pid`: `session start ID dev`
  with `BLT_LOOP_TEST_WORKER_START_GATE` held; `session stop ID`
  gives exit 0 and `No session of B1 was running.`; no `exit` file.
  After the gate opens, `session wait` gives `01-dev: ended, exit
  code 0`.
- Expected: Stop waits for the start to end and then stops the
  worker, or refuses with a `Next:` line. Track in B252.

## Verified claims

Gates, run by me in the worktree:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`: exit 0.
- `git diff --check`: exit 0.
- `cargo test --locked --offline --quiet`: exit 0 (14, 0, 80, 902 with
  1 ignored, 23 passed; 0 failed).
- `cargo check --locked --offline --quiet --target x86_64-pc-windows-msvc --bins`: exit 0.

Previous decision (round 05):

- D1 busy report: done. Read `session_report` (`ReportState::Busy`)
  and `session_wait` (`busy` gives `Next: ... session wait ID`, retry
  every 50 ms). Tests `tests/cli.rs:20493`, `20566`, `20657` pass;
  mutants M2 and M3 below are caught.
- D2 reporter out of live ownership: done. `session_report` takes only
  a shared lock on `supervised` (`try_lock_session_live_shared`).
  Test `tests/cli.rs:20753` passes; mutant M5 is caught.

Handoff claims checked by reading the diff and running the named
tests: report-then-live order in wait, answer and stop; answer
recheck of process and question under the live lock; atomic `exit`
writes; `pid <= 0` and Windows `pid == 0`; failed start in manual
wait, engine wait and cruise; `again` before a second attempt
(`tests/cli.rs:21179`). The worker writes `pid` before it takes the
live lock; the launcher holds the lock until it sees `pid`, and the
live PID covers the short gap, as the contract liveness point allows.

Full-round cases:

- Files missing, unreadable, not made by the tool, empty: checked by
  a probe (`zprobe_pid_values`: `pid` `0`, `-1`, empty, `abc`; no
  `running`). Info-only and `pid` as a directory are covered by
  tests `tests/cli.rs:20467`, `20926`. Lock paths as directories were
  round 05 `lead-3`, rejected; not checked again.
- A tool failing in the middle: checked by a probe
  (`zprobe_resume_failure_saved`: resume worker held at the start
  gate past the 5 s start limit; `session answer` exits 2 with
  `session process did not start`; `exit` = `1`, `ended` set, one new
  `sessions.jsonl` row with `"exit":"1"`; next wait says `ended, exit
  code 1`, no `running`). Fresh launch failure: test `21179` and M8.
- Parallel work: checked by a probe (`zprobe_stop_before_pid`, gives
  lead-3) and by the overlap tests for wait/answer and wait/stop.
  Other loops or issues changing main: not used here, because session
  state is per issue in the state directory, not in git.
- The repository (submodules, nested checkouts, renames, long
  histories): not used here, because the changed code reads no git
  data; it only stores the worktree path as before.
- The system: Windows target check passes; the worker reads the
  prompt through its own locked handle, which Windows needs. File
  systems that ignore letter case: not used here, because all session
  file names differ in more than case. Other git versions and long
  paths: not used here, because no git call or new path form was added.
- A run started again or stopped in the middle: checked by a probe
  (`zprobe_wait_killed_holding_report`: a wait killed at
  `BLT_LOOP_TEST_REPORT_GATE` while it owns the report; the next wait
  reports `01-dev: ended, exit code 0` once, then nothing).

Mutants (in the copy, only the named tests run):

| Point | Mutant | Result |
| --- | --- | --- |
| Launcher owns the part | M1: launcher opens `supervised` without a lock | caught (`20883`) |
| Report lock is not live | M2: busy report gives `Running` | caught (3 tests) |
| No report ownership gives `Next:` | M3: busy gives no `Next:` | caught (3 tests) |
| Answer takes report ownership | M4: answer locks another file | caught (2 tests) |
| Stop leaves a completed part | M5: report takes an exclusive live lock | caught (`20753`) |
| Zero or negative PID | M6: drop `pid <= 0` | not caught by full suite: lead-1 |
| Missing PID is not live | M7: missing `pid` gives live | caught (3 tests) |
| Launch failure saved | M8: no `exit` write on launch failure | caught (`21179`) |
| Failed start needs a stop | M9: no stop for a failed start | caught (3 tests) |
| Next attempt only after `again` | M10: no stop on launch failure | caught (`21179`) |
| Answer keeps ownership until resume | M11: answer drops report lock before resume | caught (`20657`) |
| Busy report refuses answer/stop | M12: stop skips a busy part | not caught by `tests/cli.rs`: lead-2 |

No points about text or documents in this contract need mutants.

## Not verified

- The driver (`process_completed`) reads and marks parts without the
  report lock while a `session answer` runs in an engine run. I saw no
  wrong result in tests; a probe that pauses the driver between its
  `session_running` check and its `exit` read during an answer would
  confirm or clear it.
- Windows behavior was only compiled, not run.

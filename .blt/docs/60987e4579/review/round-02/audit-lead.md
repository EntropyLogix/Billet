# Audit: B248, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `af20ed2e4fc4`, untracked `e69de29bb2d1`. I read the diff from its base.
The worktree was unchanged after the probes and gates.

## Findings

### lead-1 (P1) Bad PID files can still keep a dead session running

- Kind: forced failure
- Where: `src/loop/session_state.rs:205-223`, `src/hold.rs:21-23,66-68`
- Problem: The PID check reads a pipe as if it were a regular file. It also
  accepts `0` and negative numbers on Unix, where the live check can find
  other processes instead of the session worker.
- Reproduce: Make an abandoned session with `info` and no held lock, then
  set `pid` to `0`. Manual and engine `session wait --timeout 0` print
  `running`. Cruise (`BLT_LOOP_INTERNAL=1 BLT_LOOP_WAIT=0`) shows a running
  row with either `0` or `-1`. Replace `pid` with a named pipe with no writer.
  Both waits and the cruise table fail to return within two seconds, even
  with a zero wait limit.
- Expected: Do not wait on a bad PID file or take a process group as proof
  of life. These cases must return promptly without a running row. A live
  worker must still count.

### lead-2 (P1) Wait can write a false exit while an answer starts the worker again

- Kind: normal use
- Where: `src/loop/session.rs:1968-1983,2276-2300`,
  `src/loop/session/worker.rs:144-146`
- Problem: `session answer` removes the old exit before it owns the new
  start. A wait can then write `gone`. The worker keeps that exit instead
  of saving its real result.
- Reproduce: Start with a finished session with a pending question, a dead
  PID, an old log and `exit=0`. Hold the session directory write lock to
  pause `session answer` just after it removes `exit`. Run `session wait`
  and observe the new `exit=gone` before releasing the lock. The answer
  reports `Resumed:` and the fake agent exits 0, but wait reports the
  process gone and `exit` stays `gone`.
- Expected: While the resume is in progress, wait must not write an exit or
  report it as gone. After it ends, wait must show the real exit once.

### lead-3 (P1) Two waits can take each other for a live worker

- Kind: normal use
- Where: `src/loop/session_state.rs:205-210,226-234`
- Problem: A liveness check takes an exclusive lock on `supervised`. If a
  second check tries at the same time, it takes the first check's lock as
  proof of life. This can happen even after the session has a saved exit.
- Reproduce: Make a session with `info`, `supervised`, `exit=1` and
  `reported=ended`, no PID or log, and no launcher or worker. Run parallel
  `session wait ID --timeout 0` calls. In one run with 32 calls at a time,
  2 of 320 printed `01-dev: running`.
- Expected: A status check must not make a dead session look live to any
  other check. The real start and worker locks must still count.

### lead-4 (P1) A saved failed stop can eat the answer `again`

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:615-622,664-674,798-813,1978-1984`
- Problem: The stop and the session done mark are separate. If the stop
  saves but the done mark does not, the driver clears the stop on `again`
  and reports the same failed session as a new stop instead of starting
  again.
- Reproduce: Give a work engine run a failed start with `info`, `exit=1`,
  and no `pid` or `log`. Put a directory at `sessions/01/engine_done`. Wait
  for the failed stop with `Log: none` and `Next:`. Remove the directory,
  answer `again`, and wait again. The answer succeeds, but the next wait
  shows a new stop occurrence for the same session. There is still only
  session 01 and no new start.
- Expected: Once the first stop has been saved, one `again` must start the
  next attempt. It must not show the same failure as a new stop. A stop
  that was never saved must still be restored before a new start.

### lead-5 (P1) A broken exit file hides an incomplete start from manual wait

- Kind: forced failure
- Where: `src/loop/session_state.rs:261-268`, `src/loop/session.rs:1973-1985`
- Problem: With no owner, PID or log, an empty exit is treated as a normal
  result with a blank code. If `exit` is a directory, wait cannot save the
  result and hides the session. Neither case gives a failed start with
  `Next:`.
- Reproduce: Make a manual session with only `info`. Wait gives `failed` and
  `Next:`. Try fresh sessions with the same state plus an empty `exit` or
  a directory named `exit`. Wait gives `ended, exit code ` and a path to a
  log that does not exist for the empty file. For the directory it gives
  `No session of B3 is running or waiting to be reported.`
- Expected: Report the failed start with `Next:` even if saving its exit
  was cut short or still fails. Do not change a valid saved result.

## Verified claims

- The three info-only tests at `tests/cli.rs:20467,20493,20521` verify
  manual wait, engine wait and cruise. They check `failed`, `Next:` and no
  `running`. The manual test also checks `exit=1`. The worker snapshot
  checks the manual end time, session record and reported mark.
- D1: `tests/cli.rs:20553` holds the worker before `pid`, checks that wait
  writes neither `exit` nor `reported`, and checks that the worker's exit 0
  is reported once. Removing the lock check made wait report `failed`.
  The resume and parallel checks found lead-2 and lead-3.
- D2: `tests/cli.rs:20596,20641` check empty and nonempty logs, a PID
  directory and a live PID. Treating a log or an unreadable PID path as
  proof of life failed both tests. `tests/cli.rs:66070` checks that a live
  worker with no PID file still uses its agent place. The bad PID file
  probe found lead-1.
- D3: `tests/cli.rs:20718` blocks the stop write after a real failed spawn,
  then checks the recovered stop, both answers, `Next:`, one session and
  no agent call. Dropping recovery of a failed start made the test launch
  the role again. The probe after a successful stop write found lead-4.
- D4: `tests/cli.rs:20784` checks `Next:` and no `running` while the issue
  lock holds an orphan in place, then checks the failure and both answers.
  It also checks `running` for a live PID. Making the waits print `running`
  without a live session failed the orphan check.
- D5: `tests/cli.rs:20849` checks a failed spawn before `pid` or `log`, the
  saved exit, end time and session record before wait, no agent call, and
  the failed stop with `Next:`. Skipping the exit save failed the test at
  the missing file. The broken exit file probe found lead-5.
- D6: `tests/cli.rs:20933` checks the cruise row with old progress and no
  live session or stop. Making the fallback show a running row failed
  that test.
- All six behavior points in the last decision had a mutant. The three
  info-only cases stayed covered by tests and direct probes; no separate
  mutants were needed for the snapshot text or its time form.
- Gates passed: `cargo fmt --all -- --check`,
  `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`
  (also for `x86_64-pc-windows-msvc`), `git diff --check`, and the full
  `cargo test --locked --offline --quiet` on stable and Rust 1.89
  (1,015 passed, one ignored on each).

## Not verified

- The EntropyFX event does not show what stopped the first launch. The
  forced spawn failure and abandoned folders show the hang path, not
  whether an update or another cruise caused the event.
- The probes ran on Linux; Windows passed the lint gate but did not run
  these cases.

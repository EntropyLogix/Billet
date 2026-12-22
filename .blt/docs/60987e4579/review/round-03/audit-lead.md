# Audit: B248, round 03 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `ae71fbec26d5`, untracked `e69de29bb2d1`. I read the diff from its
base. Its files and git status did not change during the audit.

## Findings

### lead-1 (P1) Wait can still replace a resumed worker's result

- Kind: normal use
- Where: `src/loop/session.rs:1968-2004,2294-2326`;
  `src/loop/session_state.rs:205-210,233-241`;
  `src/loop/session/worker.rs:143-146`.
- Problem: The check that says the old part ended does not protect the
  later writes. An answer can take the lock and clear the old `exit`
  between the check and the write. Wait then writes `gone` over the new
  part. The worker keeps that exit instead of saving its result.
- Reproduce: End a manual role with exit 0 and a pending question.
  Pause `session wait ID --timeout 0` just after its liveness check sees
  the old exit (`strace` delayed the return of that `statx`). Start
  `session answer` and hold the resumed worker before it writes the new
  PID. The answer holds the lock and `exit` is gone. Let wait go on:
  it writes `gone` and says the process is gone. Let the worker go on
  with an agent that exits 0: `Resumed:` prints, but `exit` stays `gone`
  and the next wait does not report exit 0.
- Expected: A wait that started before the answer must not end the new
  part. A wait that starts after the answer takes ownership must also
  leave it alone. Then report exit 0 once.

### lead-2 (P1) The worker lock bars the prompt read on Windows

- Kind: normal use
- Where: `src/loop/session_state.rs:253-262`;
  `src/loop/session/worker.rs:65,96,109-122`;
  `src/loop/session/process.rs:147-151`.
- Problem: The worker locks `supervised` and then reads it through a
  second handle. Rust uses `LockFileEx` for this lock on Windows.
  Windows bars reads of that range from a second handle, even in the
  same process. The worker takes the read error for an empty prompt and
  starts the agent without the supervised instructions.
- Reproduce: In an isolated worker start on Linux, I traced the
  successful exclusive lock on `supervised`, then injected a read
  failure only on its second handle (`strace -P .../supervised`). The
  normal fake Claude call had `--append-system-prompt` and the probe
  text. The call with the read failure had neither, and the worker
  still saved exit 0. This is the second-handle failure specified in
  Microsoft Learn, `Locking and Unlocking Byte Ranges in Files`.
- Expected: A normal start or resume passes the prompt while keeping
  its start lock. A prompt read error must not silently start an agent
  without the instructions.

### lead-3 (P1) Nonempty bad exit text hides an incomplete start

- Kind: forced failure
- Where: `src/loop/session_state.rs:268-279`;
  `src/loop/session.rs:2011-2015,2042-2060`.
- Problem: A nonempty, non-code `exit` is read as a saved exit, even
  when the session has no PID, log or owner.
- Reproduce: Add `exit` with `incomplete\n` to an info-only session.
  Manual wait prints `ended, exit code incomplete` and no `Next:`.
  The same wait reports a separate saved exit 0 as exit 0.
- Expected: Report a failed start and `Next:` for bad exit text; keep
  valid saved exits.

### lead-4 (P1) Stop can miss a worker during a manual start

- Kind: normal use
- Where: `src/loop/session.rs:2423-2429,2470-2499`.
- Problem: Stop sees the live start lock, but skips that role when its
  PID file does not exist yet. It still says the run is stopped.
- Reproduce: Hold a manual worker at `BLT_LOOP_TEST_WORKER_START_GATE`.
  Its session has `info` but no `pid` or `log`. `session stop` prints
  `No session of B1 was running.` and says the run is stopped. Open the
  gate. Start prints `Started: 01-dev`; wait reports exit 0 from the
  fake agent. The start went on after stop returned.
- Expected: Either stop the start, or state that it cannot yet be
  stopped and give the next step.

### lead-5 (P2) An old session without the ownership file cannot resume

- Kind: forced failure
- Where: `src/loop/session_state.rs:244-250`; `src/loop/session.rs:2294`.
- Problem: The handoff says resume creates the ownership file for old
  sessions. `lock_session_live` opens `supervised` without creating it.
- Reproduce: Complete a role with a question, remove `supervised`, and
  run `session answer` in the test copy. It returns 2 with
  `No such file or directory (os error 2)`. The question and stop stay
  in place; no ownership file or `answered` mark is made.
- Expected: Do not claim recovery without proof. If recovery for this
  state is added, keep the prompt and own the start before changing
  the question or clearing its old exit.

### lead-6 (P2) The real launch test can pass with the wrong failed stop

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:1989-2009`; `tests/cli.rs:20848-20930`.
- Problem: The named test proves that the launch saves the exit, but
  not that the launch failure saves the stop before marking the
  session done. Its fault stays on for the next driver pass too.
- Reproduce: In the test copy, remove the launch arm's `stop_issue`
  call but keep `mark_done`. The test passes. A trace shows the launch
  arm marking the session done, then a later prepare failure saving
  another `failed` stop with the same text. Removing just the launch
  arm's exit write does fail the test at the missing exit file.
- Expected: A test for the first stop must distinguish it from a later
  prepare failure, for example by proving the first stop is saved
  before the failed session can be marked done.

## Verified claims

- Round 02 D1: a zero-time manual wait probe with PID `0`, `-1`, a
  named pipe without a writer, and a PID directory found no false
  `running`. A live PID still gave `running`. The permanent wait and
  cruise tests at `tests/cli.rs:20596,20641` check missing or bad PID
  paths and both empty and nonempty logs.
- Round 02 D2: during an engine question resume, a wait that starts
  after the answer has the lock does not write an exit. The gated
  probe then resumed once, saved exit 0 and closed the issue. The
  permanent question test is at `tests/cli.rs:64923`. The reverse
  order and the missing file case give `lead-1` and `lead-5`.
- Round 02 D3: 32 overlapping waits and status calls in the test copy
  found no false `running` on an unlocked `supervised` file, with or
  without a saved exit. `tests/cli.rs:20553` also holds a real first
  start before PID creation, checks no exit or report was written,
  and checks that wait reports exit 0 once.
- Round 02 D4: a new probe made `engine_done` a directory, let the
  driver save the failed stop and die on the mark, removed the fault,
  and answered `again` once. Session 01 was marked, only session 02
  was started, and the old failed stop appeared once. The handoff
  points to `tests/cli.rs:20718` for this case, but that test breaks
  the stop write itself. That test also passed: it recovers the stop
  with no new session or agent call before an answer.
- Round 02 D5 and the contract: `tests/cli.rs:20467,20493,20521` assert
  `failed`, `Next:` and no false `running` for info-only sessions in
  manual wait, work wait and cruise. The empty exit and exit directory
  probes also pass. A valid saved exit stays intact. `lead-3` covers
  the extra case of bad text.
- Round 01 engine and cruise output: `tests/cli.rs:20784` checks the
  orphan timeout with its issue lock held and the failure after
  release. It also checks a live role. `tests/cli.rs:20933` checks
  old progress before a stop can hide the cruise row.
  `tests/cli.rs:20848-20930` checks a real spawn failure after `info`,
  its exit 1, end time and session record, and the failed stop and
  `Next:`. The worker snapshot checks the manual failed start record.
- Files: checked by a probe (missing PID and log, unreadable prompt
  read, non-tool PID pipe and directory, empty exit and invalid text).
- Failure in the middle: checked by a probe (spawn, stop write and
  done mark faults, plus worker read failure). The first two cases
  have permanent tests. See `lead-2` for the read fault.
- Parallel work: checked by a probe (overlapping status checks and
  wait against answer). The full suite also ran the parallel cruise
  and stop test at `tests/cli.rs:64783`. A main advance is not used
  here, because the live and result files are not stored on main and
  the change does not make a git decision.
- Repository: not used here, because submodules, nested checkouts,
  renames and long histories are not read by the new state checks.
- System: checked by a probe for the worker read fault, and by the
  Windows target lint. Another git version, long paths and case
  folding are not used here, because the path names are fixed and
  the new state checks do not call git. Linux used Git 2.43.0.
- Run again or stop in the middle: checked by a probe (answer after a
  failed done mark, resume against wait, and manual stop before PID).
- Mutants in a test copy: the manual info-only test caught removal of
  its fail line; the real launch test caught removal of the saved
  failure exit; engine wait caught a false `running` fallback; the
  cruise table test caught a false `running` row from old progress.
  The failed launch arm without its stop write survived its named
  test (`lead-6`). Direct probes covered PID validation, concurrent
  start and resume, damaged state, and retry recovery. No mutants
  were needed for the text or snapshot form.
- `cargo fmt --all -- --check`, native and Windows target
  `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`,
  and `git diff --check` passed. The full test suite on stable and
  Rust 1.89 passed with 1,015 tests passed and one ignored on each.

## Not verified

- The first EntropyFX failure does not show what prevented the launch.
  The probes show the hang path, not whether an update or another
  cruise was its trigger.
- No Windows runtime was available. The lock and dropped prompt were
  traced on Linux with the documented Windows read fault injected.

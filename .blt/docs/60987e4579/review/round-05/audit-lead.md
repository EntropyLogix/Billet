# Audit: B248, round 05 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD
`da586d9b846cfa53ed25834b064d792d78bd98fd`, diff `d3b33d3190ac`,
untracked `e69de29bb2d1`. I read the diff from its base and checked
that the worktree status did not change.

## Findings

### lead-1 (P1) A second wait says a live role does not exist

- Kind: normal use
- Where: `src/loop/session.rs:1968-1976,2151-2189`
- Problem: A busy report lock gives the same result as having no
  session to report. If it is the only session, the second wait says
  nothing runs and gives no next step. It can do this before PID
  while the launcher is live, or while a worker with a PID is live.
- Reproduce: Run `session one ID dev` with a fake agent held open.
  `session wait ID --timeout 0` alone says `01-dev: running`.
  On Linux, pause wait A for 900 ms at the return from its first
  `flock`, after it takes `report.lock`. Run wait B with the same
  arguments. B prints only `No session of ID is running or waiting
  to be reported.` The worker's PID is live before and after B.
  Repeat with the worker held at `BLT_LOOP_TEST_WORKER_START_GATE`
  before it writes `pid`: B gives the same wrong result while the
  launcher is live. After release, both runs report exit 0.
- Expected: Do not say there is no session just because another
  command owns the report. If the result is not known by the time
  limit, give a `Next:` line to wait again. Do not write state or
  treat a busy report lock as proof that a role is live.

### lead-2 (P1) A wait can make stop overwrite a completed exit

- Kind: normal use
- Where: `src/loop/session.rs:1978-1986,2436-2441,2483-2497`;
  `src/loop/session_state.rs:205-215,237-265`
- Problem: The wait that owns a report still takes the exclusive
  live lock on `supervised`. Other commands see that lock as a live
  launcher or worker, even when `exit` is already saved. A stop can
  overwrite the saved exit and add a false stop to the session record.
- Reproduce: Run `session one ID dev` with a fake agent that exits 0.
  Use `session wait ID` to report exit 0 and check that the worker is
  no longer live. On Linux, pause a second `session wait ID --timeout
  0` at the return from its second `flock`, after it takes
  `supervised`. Run `session stop ID` while the wait is paused.
  Stop prints `Stopped: 01-dev`, replaces `exit` with `stopped`, and
  adds a `"exit":"stopped"` row after the `"exit":"0"` row. In the
  control run, stop with no concurrent wait leaves exit 0 intact.
- Expected: A report must not count as a live launcher or worker in
  other commands. A stop must leave the completed part and its
  saved result alone.

### lead-3 (P2) A bad lock path hides a failed start

- Kind: forced failure
- Where: `src/loop/session.rs:1970-1981,2167-2182`
- Problem: A directory in place of `report.lock` or `supervised`
  does not cause false `running` now, but suppresses both the
  failed-start report and `Next:`.
- Reproduce: In a manual run with only `info` and no PID or log,
  make either lock path a directory. In each case `session wait ID
  --timeout 0` says no session is running or waiting to be reported
  and saves no exit. The info-only control reports failure and
  `Next:`. The normal launch does not make a directory at either path.
- Expected: Give a failure or a next step for the bad lock path.

## Verified claims

- In the base, a failed PID read meant `running`. The driver did
  not handle such a session, so a launch that stopped after writing
  `info` could block the loop. `tests/cli.rs:20928-20989` forces a
  launch error and checks exit 1, the end time, the session record,
  the failed stop, and `Next:`. The test at `20785-20842` checks
  recovery after saving the stop fails.
- `tests/cli.rs:20467-20488,20560-20615` check failure with `Next:`
  and no false `running` in manual wait, engine wait, and cruise.
  The live tests at `20620-20655,20663-20707,20894-20913` check
  liveness with one waiter, not two; see `lead-1`.
- Round 04 D1: The test at `tests/cli.rs:20493-20555` passed alone.
  It checks that a losing wait leaves `info`, `exit` and `reported`
  alone and that an answer waits for the report lock and can exit 0.
  A probe used real waits: A reported a pending question; B's failed
  `report.lock` call was delayed until after A finished and the new
  worker was held before PID. When B went on, it did not say `running`
  or write an exit, end time or report. Release gave one report of exit
  0. A reporter can still be seen as a live owner by stop; see `lead-2`.
- Round 03 D2: The start and resume test compares the prompt passed
  to the fake agent (`tests/cli.rs:17372-17482`). A worker probe saw
  the same file handle take the lock and read the prompt. An `EIO`
  on that read stopped the worker without a fake-agent call. The
  worker prompt snapshot passed with the full suite.
- Files: checked by a probe (missing `info`, missing PID and log,
  empty exit and log, a PID pipe, PID `0` and `-1`, directories at
  the exit and lock paths, and a forced prompt read error).
- Failure in the middle: checked by a probe (failed prompt read
  does not start the agent, and a wait that loses the report lock
  does not change the new part). The launch and stop-write tests
  also check saved failure and recovery without a new launch.
- Parallel work: checked by a probe (two waits, wait against answer,
  and wait against stop). Other issues moving main are not used
  here, because these checks only use the session state.
- Repository: not used here, because the new state checks do not
  read submodules, nested checkouts, renamed paths or history.
- System: checked by a probe on Linux with Git 2.43.0 and by Windows
  target Clippy. Other Git versions, long paths and case folding
  are not used here, because the new checks use fixed names and do
  not depend on a Git version or on names that differ only by case.
- Run again or stop in the middle: checked by a probe (repeat wait
  after failure and after exit 0, wait during resume, and stop
  during a repeat wait); see `lead-2`.
- Mutants in scratch copies: the tests caught a successful saved exit
  for a failed launch, a lost manual `Next:`, false running in work
  wait and in the cruise table, an answer that skipped the report
  lock, and a lost cruise `Next:`. Removing `again` from the shared
  failed stop passed the cruise-only test, which checks the overall
  `Next:` and not the `Answer:` lines. The engine wait test caught
  that mutant at its per-stop `Next:` check. The two-wait and stop
  races were checked by probes directly. Text and configuration
  need no mutant.
- `cargo fmt --all -- --check`, `git diff --check` and Clippy with
  `--all-targets -- -D warnings` passed for the native and
  `x86_64-pc-windows-msvc` targets. The full suite passed on
  stable and Rust 1.89: 1,016 passed, 1 ignored on each.
- No contract notes are due. No other auditor report was present.

## Not verified

- No Windows runtime was available. The prompt handle and read
  error were checked on Linux, and Windows target Clippy passed.
- The first EntropyFX report does not show what stopped that launch.
  The launch probe and the base code show why the loop could hang,
  not whether an update or a parallel cruise stopped the launch.

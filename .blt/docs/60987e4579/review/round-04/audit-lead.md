# Audit: B248, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `444fd4e2f3e4`, untracked `e69de29bb2d1`. I read the diff from
its base. Git status in the worktree did not change during the audit.

## Findings

### lead-1 (P1) Wait lock contention can hide a dead role or end a new part

- Kind: normal use
- Where: `src/loop/session.rs:1968-2013,2237-2244,2303-2335`;
  `src/loop/session_state.rs:205-215,237-265`;
  `src/loop/session/worker.rs:149-151`.
- Problem: The wait contention path uses `session_running` in place
  of report ownership. A wait that holds the lock counts as a live
  role. If the lock is let go just before that check, the other wait
  can see the old exit and go on to write without owning the lock.
- Reproduce: Use a manual dev session with a pending question, exit
  0, a `supervised` file and no live worker. On Linux, use `strace`
  to pause wait A after it takes the exclusive lock. Wait B with
  `--timeout 0` says `01-dev: running` and `Next: ... (the sessions
  still run)`. An answer started at that time is refused with
  `the session 01-dev still runs`. In a second run, delay wait B's
  failed exclusive lock call until A is done. B's shared lock check
  now succeeds. Pause B just after its `statx` sees the old exit.
  Run `session answer` and hold the worker at
  `BLT_LOOP_TEST_WORKER_START_GATE`. B writes `exit=gone`, an end
  time and an `ended` report while the answer owns the new part.
  Let the worker start with an agent that exits 0: `Resumed:` prints,
  but `exit` stays `gone` and no wait reports exit 0.
- Expected: Another wait does not count as a live role and does not
  bar an answer as if a worker were live. A wait that did not get
  ownership does not write from a liveness check. If a live resume
  is held before PID, leave its state alone and report its exit 0
  once after it ends.

### lead-2 (P1) A bad ownership file is treated as a live role

- Kind: forced failure
- Where: `src/loop/session.rs:1970-1974`;
  `src/loop/session_state.rs:257-265`.
- Problem: An error opening the lock file other than `NotFound` is
  taken as proof of a live role, even if there is no worker.
- Reproduce: In an info-only manual session, make `supervised` a
  directory. `session wait ID --timeout 0` says `01-dev: running`
  and saves no failure. The same session with an unlocked regular
  `supervised` file reports a failed start and `Next:` once.
- Expected: A bad ownership file does not show a live role. Report
  the failure or give a next action for the bad file. This needs
  file damage and is not a round blocker under the navigator's note.

## Verified claims

- In the base, a PID read error meant `running`. The driver only
  handles sessions that are not running. This explains the hang
  after `info` was saved but no `pid` or `log` was made.
  `tests/cli.rs:20849-20928` forces a real spawn failure and checks
  exit 1, end time, the session record, the failed stop and `Next:`.
- The five `loop_session_wait_` tests passed. `tests/cli.rs:20467-20550`
  checks `failed`, `Next:` and no false `running` for info-only
  manual wait, engine wait and cruise. A probe also checked a failed
  start with an unlocked `supervised` file. The live-start test at
  `tests/cli.rs:20553` and the live-PID cases at `20596,20641,20784`
  guard against false failure. The full suite ran the stop write
  recovery test at `20718`.
- Round 03 D1: A probe made an answer reach standard input before
  wait took the lock. It then had to wait for the report lock before
  writing. A wait starting after that answer owned the start did
  not write `exit`, an end time or a report before PID. After release,
  exit 0 was saved and reported once. The losing wait can still
  write with no lock; see `lead-1`. The named engine question test
  passed and checks resume, handoff and close (`tests/cli.rs:64968-64988`);
  it does not check the saved exit value or run a wait in the race.
- Round 03 D2: The agent test and worker snapshot passed. The
  test checks the prompt on start and resume (`tests/cli.rs:17412-17482`).
  A worker trace saw one prompt handle, an exclusive lock and a
  read on that handle. Forcing `EIO` on that read made the worker
  fail without calling the agent. The Windows target lint passed.
- Files: checked by a probe (missing PID and log, unlocked or bad
  `supervised`, and a failed prompt read). The full suite also checks
  a PID directory and empty and nonempty logs.
- Failure in the middle: checked by a probe (a locked report against
  resume, and a prompt read error). The named real launch test checks
  a spawn failure; the full suite checks recovery after a stop write
  fails.
- Parallel work: checked by a probe (two waits, and wait against
  answer). Other issues moving main are not used here, because these
  checks read session files, not branch state.
- Repository: not used here, because no new check reads history,
  submodules, nested checkouts or renamed paths.
- System: checked by a probe on Linux with Git 2.43.0, by forcing a
  prompt read error, and by Windows target lint. Other git versions,
  long paths and case folding are not used here, because the check
  uses fixed file names and makes no git decision.
- Run again or stop in the middle: checked by a probe (wait again
  after a saved failure, and wait before and during a held resume).
- Mutants in a copy: the tests caught a wrong saved launch exit,
  loss of the manual and cruise `Next:` lines, false `running` in
  engine wait and the cruise table, and a dropped worker prompt.
  Gating the cruise special case on an existing exit did not fail
  its test: the base path for a role without an exit also prints the
  required failed stop and `Next:`. The overlap cases were checked
  by scheduling both wait orders and the losing wait path. No
  mutants were needed for text or configuration.
- `cargo fmt --all -- --check`, `git diff --check` and Clippy with
  `--all-targets -- -D warnings` passed for native and
  `x86_64-pc-windows-msvc`. The full suite passed on stable and
  Rust 1.89: 1,015 passed, 1 ignored on each.

## Not verified

- No Windows runtime was available. The prompt handle and read
  error were checked on Linux, and the Windows target built for lint.
- The first EntropyFX report does not show what stopped the launch.
  The probe shows how a failed start led to the hang, not that an
  update or another cruise was the trigger.

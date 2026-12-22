# Audit: B248, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matched the handoff: `HEAD da586d9b846cfa53ed25834b064d792d78bd98fd`, diff `b80bec8d1b2e`, untracked `e69de29bb2d1`. I read the full diff from the base. The worktree status stayed the same after the probes. Other local registry changes on main were left alone.

## Findings

### lead-1 (P1) Wait marks a live start as failed

- Kind: forced failure
- Where: `src/loop/session.rs:1496`, `src/loop/session.rs:1952-1970`, `src/loop/session/worker.rs:52-56,135-145`.
- Problem: A wait can mark a start as failed before the launcher or the worker has finished its start work. The false `exit=1` makes the worker skip its real result.
- Reproduce: In a new test project, run `session one B1 dev` under `strace -f -e trace=rename -e inject=rename:delay_enter=1500ms` with a fake agent that exits 0. When `pid.loop-tmp` exists but `pid` does not, run `session wait B1 --timeout 0` outside `strace`. Wait says `failed` with `Next:`. The launch returns 0 and prints `Started:`, the agent runs, and the session still has `exit=1`. A second wait has no result to report.
- Expected: A wait during a live start does not write an exit or a failure report for it. The worker records its real result; an abandoned start still fails.

### lead-2 (P1) A log or a read error still counts as a live process

- Kind: forced failure
- Where: `src/loop/session_state.rs:205-224`; used by `src/loop/session.rs:1954-1956` and `src/loop/cruise.rs:231-244`.
- Problem: The shared live test accepts a log in place of a missing `pid` and returns true when reading `pid` fails for any reason other than `NotFound`. Neither case proves a process is live.
- Reproduce: With no worker and no `exit`, make a session with `info` and only a `log` (empty or with text), or make `pid` a directory. `session wait B1 --timeout 0` prints `01-dev: running`. In a cruise with these states on two queued issues, both rows say `dev, round 01, running (claude)` even after the engine handles the info-only failure of a third issue.
- Expected: Neither command reports a live session for any of these states. The engine can move past the dead session. A real live PID still counts.

### lead-3 (P1) A failed start can be skipped on restart

- Kind: forced failure
- Where: `src/loop/session.rs:1393-1403`, `src/loop/engine/driver.rs:788-792,1942-1958`, `src/loop/engine.rs:742-749`.
- Problem: The launcher writes `engine_done` before the driver saves the failure stop. If saving the stop fails, the next driver ignores the failed start and launches the role again without an answer.
- Reproduce: Run `work B1` with a disposable copy of the loop binary and `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE`. At the pause, remove execute permission from that copy and create a directory at the issue's `stop` path. Spawn fails after `info`; the driver then exits because it cannot rename `stop.loop-tmp` to `stop`. Session 01 has `exit=1` and `engine_done`, with neither `pid` nor `log`. Remove the empty `stop` directory, restore execute permission and run `session wait B1 --timeout 10`. It prints a new `started` step; session 02 runs the fake agent without `answer ... again`. The later stop points to session 02's log.
- Expected: After restart, the driver reports the first failure with `Next:` before starting any new role. The done mark means the stop can be recovered.

### lead-4 (P1) Engine wait says running before it reads an orphan

- Kind: forced failure
- Where: `src/loop/engine.rs:2037-2051,2101-2119`.
- Problem: The work wait timeout falls back to `running` when the driver has not yet saved a stop, without checking if a role runs.
- Reproduce: Seed an engine work run with `info` and no `pid`, `log` or `exit`, and hold its `issue.lock` open with an exclusive file lock. `session wait B1 --timeout 0` starts the driver but prints `running` and `Next: blt-loop session wait B1` while the driver waits for the lock. Release the lock. The next wait reports the same session as `failed` with `Log: none`.
- Expected: The first wait does not say a session is running when no role process is live. It can say it is waiting for the driver to handle the state.

### lead-5 (P2) No test starts a role that fails after writing info

- Kind: forced failure
- Where: `tests/cli.rs:20447-20543`; `src/loop/session.rs:1393-1407`.
- Problem: All three new tests write an abandoned folder directly. They do not cover the launcher saving the failed start.
- Reproduce: In a copy, drop the launcher cleanup for a session with `info` but keep cleanup when no `info` exists. All three tests in `cargo test --quiet --locked --test cli failed_start_without_pid_and_log` pass.
- Expected: A test forces a real launch error after `info` and before `pid` and `log`, then checks the saved failure and `Next:`. Skipping failure persistence breaks the test.

### lead-6 (P2) No test shows a cruise row with stale progress before a stop

- Kind: normal use
- Where: `src/loop/cruise.rs:215-244,277-280`; `tests/cli.rs:20515-20543`.
- Problem: The new cruise test checks the table after a stop is already present and does not set the old progress keys. That stop hides the fallback the change removed.
- Reproduce: In a copy, restore a `running` row at the table fallback when `last-role` is set. All three new tests pass. In a direct probe with old `last-role`, `last-round` and `last-agent` and no driver yet, the unmodified code says `waits for the next step`.
- Expected: A test checks the row with stale progress, no live PID and no saved stop. Restoring the fallback to `running` breaks the test.

## Verified claims

- The handoff's cause matches the code: the launcher writes `info` before the worker saves `pid` and opens `log`. In the copy, reverting the missing-PID branch of `session_running` made all three new tests fail with `running`, as the handoff reports. This proves the hang path, not what made the first launch fail in EntropyFX.
- A direct work probe took execute permission from a disposable copy of the loop binary at the launch pause. With a writable state directory, `session wait` returned `Stop: B1 round 01: failed`, `Log: none` and the `Next:` line for `again` or `stop`. Session 01 had neither `pid` nor `log`; it had `exit=1`, an end time, one failed dev record, and no worker temp folder. The fake agent did not run.
- `cargo test --quiet --locked --test cli failed_start_without_pid_and_log`: all three pass. `tests/cli.rs:20473-20481` checks manual failure, `Next:`, no `running` and exit `1`; `20500-20510` checks the work stop and its exact `Next:`; `20531-20541` checks the cruise stop, `Next:` and no running row for that issue.
- `cargo test --quiet --locked --test loop_prompts -- --exact loop_prompts`: passes. The `session/worker` snapshot checks the new wait result and exit record. The later answer call no longer says the session still runs; it refuses because there is no pending question.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, and `git diff --check` pass. `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked` each pass 14, 80, 891 (1 ignored) and 23 tests in the nonempty groups.
- Files: checked by a probe. A missing `info` was ignored. An empty `info` was reported as a failed unnamed session. An empty or dead `pid` did not run; a live `pid` did. An empty log and a `pid` path that cannot be read as a file caused lead-2. A directory in place of `exit` blocked saving the failure on that broken state path.
- Failure in the middle of a change: checked by a probe. Forced worker spawn failure with writable state gave a clean failed stop. Blocking the stop rename let the next driver skip that failure (lead-3).
- Parallel work: checked by a probe. A live launcher raced with wait (lead-1); an issue lock held by a peer blocked work wait (lead-4). Three queued issues shared one cruise; a new commit on the probe's main did not block handling the info-only issue. The two damaged sessions stayed falsely active (lead-2).
- Repository: checked by a probe for a linked worktree (actual launch on a new worktree). Submodules, nested checkouts, branch renames and long histories are not used here because the changed checks read per-issue state after the root and worktree are found.
- System: checked by a probe on Linux with Git 2.43.0 and a path with spaces. Other Git versions, long paths and case-folding file systems are not used here because the changed checks use fixed session file names and no new Git commands or path matching. No other OS was available for a runtime probe.
- Restart or stop: checked by a probe. A second manual wait did not repeat a reported failure; work and cruise could stop. A new driver skipped a failure after the stop write was cut short (lead-3).
- Mutant, real start failure: skipping persistence after `info` survived all three new tests (lead-5). Mutant, manual wait recovery: clearing its failure flag killed the manual wait test at the `Next:` assertion. Mutant, cruise no-live row: using old progress as a live row survived all three tests (lead-6). The old missing-PID check was also tested separately as handoff proof. The lock timeout, broken file, and interrupted-stop variants were checked by direct probes. No mutant was needed for text or snapshot normalization.
- The issue lists no contract note IDs. No other audit report was listed for this round.

## Not verified

- What caused the first EntropyFX launch to fail. The issue has no trace or system error from that run. Its state is reproduced, and a forced spawn error produces that state, but this does not prove an update or another cruise caused it.

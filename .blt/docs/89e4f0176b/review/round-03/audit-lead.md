# Audit: B236, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff e13fb2a376b6 untracked e69de29bb2d1`. Reviewed the diff from that base. `git diff --check` passed. Probes and mutants ran in scratch and left the worktree unchanged.

## Findings

### lead-1 (P1) A second fresh start refuses a shared issue instead of joining

- Kind: normal use
- Where: `src/loop/cruise.rs:1407-1437,1487-1507,1644-1657`.
- Problem: A command can see no live cruise, then see an issue busy after another command has started its developer. It exits before it reaches the live-run check under the end lock. The same request made as an add finds the issue already in the queue and can add the rest of the IDs.
- Reproduce: Hold the first `blt show ID --json` of a would-be fresh start. Start a cruise for the same ID in another process and wait for its developer to start. Release `show`. In separate probes the waiting command took either `B1` or `B1 B2`. Both exited `2` with `B1 has a running run or session; cruise starts no second one.` Running the same commands again while the developer was still running exited `0` and printed `Already in the run: B1`. The second case also printed `Added:   B2`. The run ID stayed the same. The gate set the order; it did not change issue data or fail a command.
- Expected: The waiting fresh start follows the same add rules. It reports the shared issue as already in the run, adds any new IDs, and keeps the live run ID.

### lead-2 (P2) The tests miss an early unlock after the claim write

- Kind: forced failure
- Where: `src/loop/review_role.rs:776-814,838-910`, `tests/cli.rs:24017,24169`.
- Problem: The guard in the real code spans the claim, worktree and handoff writes. The tests check it during `blt claim`, or when preparation starts after the old run is gone. They do not check that the guard stays held after a successful claim.
- Reproduce: In a copy, drop `_prepare_guard` just before `let round`, after the claim branches. Run both `loop_cruise_old_driver_prepare_*` tests by exact name. Both pass. Moving the drop before the claim fails the lock check at `tests/cli.rs:24204`.
- Expected: A test fails if the guard is dropped before the worktree and handoff writes are done. This is a test gap, not a fault in the current lock scope.

## Verified claims

- Round 01 D1: The end read test checks exit `2` on a late failed read, the path, no bell, a kept end, and one end on retry (`tests/cli.rs:24363-24402`). The first wait does not save the end offset (`src/loop/engine.rs:158-174`); the final read is strict (`src/loop/engine.rs:1389-1398`).
- Round 01 D2: `loop_cruise_old_answer_starts_no_new_driver` passed. It checks the original `Next:` when a cruise or work run replaces the old run, no new driver, and restart of the same live run. The answer reads its kind and run ID before dropping the issue lock (`src/loop/answer.rs:306-329`).
- Round 01 D3 and round 02 D1 and D2: Both named preparation tests passed, as did the old-driver test and the tests that moved to the preparation gate. The driver passes its own ID (`src/loop/engine/driver.rs:1843-1868`, `src/loop/session.rs:1166-1199`). The guard covers claim or transfer, worktree, and handoff (`src/loop/review_role.rs:776-910`); the code has no claim rollback by role name. The tests check the later claim ID, no claim or unclaim call after replacement, no worktree, handoff or session, and a stop blocked during the claim. See `lead-2` for the gap after the claim.
- Two fresh starts with distinct IDs share one queue and run ID (`loop_cruise_two_fresh_starts_join_one_run`). The live check and publish use the same lock (`src/loop/cruise.rs:1651-1724`). The test also passed with the base start code: that check was already there. The shared-ID path fails as shown in `lead-1`. The diff adds no lock or state file.
- Files: checked by a probe. The end test covers missing and unreadable `events`. A scratch CLI probe used a directory in place of `events`: exit `2`, path, no bell, end kept; after restore the reader printed the end and rang once. A live start did not need an `events` file yet. An empty readable `events` file did not cause a read error.
- Command fails during a change: checked by a probe. `loop_cruise_failed_new_start_keeps_old_run_and_events` and `loop_cruise_live_add_failed_cleanup_keeps_all_state` check failed publication and kept state. A failed end read did not remove or replace the run. The pre-existing claim transfer failure rules are not changed here.
- Parallel work: checked by a probe. Apart from `lead-1`, two runs in separate roots kept separate IDs. In scratch, the outer run stayed bound to its root after `main` moved; stopping and reading it did not change the other run.
- Repository: checked by a probe for a nested checkout in a local submodule and a file rename on `main`. Long history is not used here, because these paths take no action based on history.
- System: checked by a probe with spaces and a long path on Linux and Git `2.43.0`. No other OS, Git version or case-folding file system was available for runtime probes.
- Run stopped or started again: checked by a probe. The answer, driver, and preparation tests stop or finish the first run before the second one starts and check that resuming the old command does not touch it. The end test retries a read after a failed attempt without losing the end.
- Mutants caught: take the answer ID again after unlock (`tests/cli.rs:23828`); skip the live check when starting (`24308`); take the current run ID in the old driver (`23999`); allow a missing file at the final end read (`24419`); take the current issue run ID for preparation (`24136`); drop the guard before the claim (`24204`). The drop after the claim was not caught (`lead-2`). Output checks are part of the start, answer and end tests and the normal cruise tests. Text and the choice to reuse locks do not need separate mutants.
- `cargo test --locked --offline --quiet --test cli loop_cruise`: 92 passed. This includes checks of normal start, add, answer, stop and end output. No contract notes and no other auditor reports.
- `cargo fmt --all -- --check` and `cargo clippy --locked --offline --all-targets --quiet -- -D warnings` passed. The same Clippy check passed for `x86_64-pc-windows-msvc`. The first full test run failed at `tests/cli.rs:51436` (`loop_navigator_brainstorm_chapters_and_paused_edges`, broken pipe) and `tests/cli.rs:8795,69450` (`loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`, missing file). Both passed alone. After the other worktree's test run ended, `RUST_TEST_THREADS=8 cargo test --locked --offline --quiet` passed: 1,000 passed, 1 ignored.

## Not verified

- Runtime on macOS or Windows, another Git version, and a case-folding file system.
- Why the two tests failed in the first full run. Neither failure repeated.

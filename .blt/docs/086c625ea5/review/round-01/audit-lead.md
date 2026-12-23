# Audit: B279, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD bc258f14a83310be5ad328c28b3d4812f7a8e2e3, diff 437b1695bf5c, untracked e69de29bb2d1. The worktree has only `tests/cli.rs` changed. I changed no code or test in the worktree.

## Findings

### lead-1 (P2) The broken-pipe cruise test from the scope note is still racy

- Kind: rare system
- Where: `tests/cli.rs:85411-85431`, `loop_navigator_channel_broken_pipe_preserves_marks`
- Problem: each child is spawned with a piped stdout and the parent drops the read end only after `spawn` returns. A fast child can write and exit successfully before the read end is closed, so the assertion that the child must fail is timing dependent. The navigator note in B279 requires this test to close the read end before the child starts, but the handoff leaves it unchanged.
- Case group: all four commands in this test (`inbox`, `inbox-wait`, `start`, and `load`) when the child runs before the parent closes the pipe.
- Reproduce: an isolated Rust probe with the same spawn and pipe order, plus a 1 ms scheduler pause between `spawn` and `drop`, let a fast writer exit successfully in 1000 of 1000 runs. This is the outcome the test assumes cannot happen.
- Expected: the test closes the pipe read end before starting the child, then keeps the strict non-zero exit and mark-preservation assertions.

## Verified claims

- Test 1 uses `cruise_wait_until`: checked by reading `tests/cli.rs` and by running `loop_engine_session_limit_applies_to_an_added_cruise_issue` with the launch pause. It passed.
- Test 2: checked by a probe. `loop_cruise_retries_other_roles_over_own_in_progress_reports` passed 30 of 30 runs with 44 busy CPU loops. It also passed with the launch pause. The test uses the default long wait, so no short-wait replacement is needed.
- All changed cruise tests: checked by a probe. `cargo test --locked -q --test cli` with `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE` passed 1050 tests and ignored 1. The pause is 2.5 seconds before every engine launch and covers the required forced-delay case.
- README gates: `cargo fmt --check`, host clippy, Windows-target clippy, and `cargo test --locked -q` passed. The first full test run had one unrelated flaky failure in `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`; the immediate rerun passed 1050 CLI tests and the other suites.
- Product code: checked by `git status` and the diff. Only `tests/cli.rs` changed.
- Files: not used here, because B279 changes test waiting and creates no product files or file-writing paths.
- A tool or command failing in the middle: not used here, because no product command or write operation changed.
- Parallel work: checked by a probe. The two named tests passed 30 of 30 under 44 busy CPU loops.
- Repository submodules, nested checkouts, renames, and long histories: not used here, because the change does not inspect or transform repository history.
- Other OS, Git versions, long paths, and case-insensitive file systems: not used here, because the changed tests are Unix-only and contain no path or Git-version behavior. The Windows clippy gate passed.
- A run started again or stopped in the middle: checked by the repeated named-test runs and by the existing restart and stop assertions in the changed cruise tests.
- Mutant M1, reverting test 1 to one `s.ok` call with `BLT_LOOP_WAIT=1`: caught. With the launch pause, the test failed while both issues still showed `waits for a free place`.
- No product mutants apply, because the product code is unchanged. Text, scope notes, and the unchanged test 2 need no mutant.

## Not verified

- The broken-pipe test itself did not fail during 30 stressed executions. The isolated probe confirms the ordering race. Running this exact test until it fails would confirm the same outcome in the test harness.
- Runtime behavior of the Unix-only changed tests on Windows or macOS was not run. The Windows target clippy check covers compilation only.

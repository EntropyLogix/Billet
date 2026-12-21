# Audit: B244, round 01 (lead)

## Verdict

no findings

## Code state

The worktree matches the handoff: HEAD `02b80c93c9668917311b8f42aedd6e9e3932d262`, diff `95780ba19342`, untracked `e69de29bb2d1`. The diff from the branch base changes only `tests/cli.rs`.

## Findings

None.

## Verified claims

- Wrong row: on the base, the exact test with `CRUISE_SLEEP=dev:2` and real UTC after 04:00 fails at the row check in 6.18s. It shows `B1  waits for a free place` and still reports that B2 closed. `src/clock.rs:75` uses wall time when the test clock is absent. `src/loop/engine.rs:579-596` treats an expired wait as pending but not active; `src/loop/cruise.rs:246-274` then prints the free-place row. At the event-before-marker gap in `src/loop/engine/driver.rs:1637-1638`, there is no pending marker yet, so that gap does not explain the free-place row.
- Fixed clock: `tests/cli.rs:14273-14293` copies only the last `BLT_LOOP_TEST_NOW` value to later polls. `tests/cli.rs:15303-15336` uses the same clock for the first wait, add, and later wait. The exact test passes in 2.06s as-is and in 6.09s with `CRUISE_SLEEP=dev:2`. The delayed run with trace output shows three tables in the first wait and finds the close event in the later wait.
- Extra wait: on the base, the exact test without the delay sees the close event in `added` but still takes 123.63s. `src/loop/cruise.rs:338-356` consumes the event batch, so the next wait cannot see that event again. In the fixed test's fast path, the trace shows the event in `added` and an empty `rest` in 2.07s. In the delayed path `added` has no close event and `rest` sees it. `tests/cli.rs:15338-15353` still checks the combined output and closed status. The other `let added = s.ok(&["navigate", "cruise"` sites do not wait for this close event again.
- Close lock mutant: removed the lock release after a closer usage limit in `src/loop/engine/driver.rs:935-937` in the scratch copy only. The exact test fails with `B2  waits for the close of B1` and no B2 close event. The test still checks that B2 can close while B1 waits.
- Wait row mutant: filtered out the active Codex marker in `src/loop/engine.rs:579-590` in the scratch copy only. The exact delayed test fails at the row check while B2 still closes. The test still checks the timed row, not only the step event. The test clock and extra poll were checked by the base and fixed probes, not by separate product mutants.
- Files (missing, unreadable, not made by the tool, empty): not used here, because the change adds no file handling and runs on fixtures it creates. An empty `rest` is checked by the fast probe.
- Tool failure in the middle of a change: not used here, because the edit changes no product write or rollback. The closer usage limit path is checked by the exact test and the lock mutant.
- Parallel work: checked by a probe. Two issues share one cruise run with `--parallel 2`; B2 closes while B1 waits. Other loops and changes to `main` cannot change the fixture repository and its own state path.
- Repository (submodules, nested checkouts, renames, long histories): not used here, because the test makes a new Git repository; neither edited path depends on Git history or repository layout.
- System (other OS, Git version, long paths, case-insensitive file systems): not used here, because the change passes a process environment value and checks existing output in a Unix-only test. Windows target Clippy passes, but does not run that test.
- Run again or stop in the middle: checked by a probe. The delayed exact test makes later polls and stops with B1 still waiting. The full suite also passes `loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak`, which kills and restarts the driver.
- Gates pass: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --locked --all-targets -- -D warnings`, the same Clippy check for `x86_64-pc-windows-msvc`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet`. The full suite includes the related close wait and peak end tests. After the probes, the worktree still has only the handoff diff.

## Not verified

No native macOS run. The timing probes ran on Linux.

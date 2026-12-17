# Audit: B190, round 10 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff a79a5ea007c1 untracked e69de29bb2d1). `blt-loop status B190` after my work gave the same line. Later round: I checked D1 and D2 of round 09 and the rejected point, and made mutants for D1 and D2 (new tests, behavior). Probes and mutants ran in a copy without `.git` (`/config/workspace/Billet/tmp/b190-r10-lead/copy`, own target dir, deleted at the end).

## Findings

### lead-1 (P2) The "last close" rule of the wait paths reads the run state, which is written after the close line; no test catches its mutant

- Kind: rare system (timing between two writes of the driver)
- Where: `src/loop/engine/driver.rs:679-680` (`process_completed`: the `Step: closer ID, ..., closed` line is appended, then `state=closed` is written); `src/loop/cruise.rs:282` (`wait_cruise` passes the IDs of close lines as the done list); `src/loop/engine.rs:1262-1270` (`wait_cruise_issue` passes only its own ID as the done list); `src/loop/engine.rs:985-1005` (`cruise_issues_remain`). Tests `tests/cli.rs:13436`, `:13463`, `:57330`.
- Problem: one kind, two cases.
  1. `wait_cruise`: the done list is the fix of round 09 D1, but no test fails without it. Mutant M4 (done list `&[]` at `src/loop/cruise.rs:282`): `loop_cruise_wait_that_sees_the_last_close_prints_the_end` and `loop_cruise_wait_stops_at_a_close_while_another_issue_runs` pass (the handoff says the same: 60 of 60). The window is too short for the test to hit.
  2. `wait_cruise_issue` (`session wait ID` on a cruise issue): when ID is already closed and another issue closes last, the other issue's close line is not in the done list, so it counts as remaining until its run state is written. The call prints that last close and the report with no `Run ended:` line and ends with `Next: run blt-loop navigate cruise again`, not `Next: none` (design T8, decision 20, round 09 D1 "the call that sees the last close of the run waits for the end"). The end comes only with one more call. Also mutant M5 (drop the `cruise_issues_remain` check in `wait_cruise_issue`) is caught only at random: `loop_engine_session_wait_restarts_cruise_driver` failed 24 of 180 runs (60 at the same time), and passed 1 of 1 plain run.
- Reproduce: in a copy, add a 1500 ms sleep between `engine::append_events(events, &bytes)?;` and `set_value(&state.run_file, "state", "closed")?;` in `src/loop/engine/driver.rs:679-680` (probe only, it widens the window).
  - Case 1: with the sleep, the handed-over code passes `:13436`, `:13463`, `:57330`; with the sleep and M4, `loop_cruise_wait_that_sees_the_last_close_prints_the_end` fails.
  - Case 2: with the sleep and the handed-over code, probe test `probe_r10_session_wait_other_issue_last_close`: cruise of B1 and B2 (`--parallel` 1), call `session wait B1 --timeout 1` again and again after B1 closed; the call that has `Step: closer B2, agent claude, round 01, closed` has the B2 report and `Commit: ...`, then `Next: run blt-loop navigate cruise again`, and no `Run ended:` line.
- Expected: in both wait paths, an issue whose close line is in the events of this call counts as done (one rule for both). The call that sees the last close of the run prints the end lines (T8) and `Next: none`, also in `session wait ID` when ID closed earlier. A test makes the window between the close line and `state=closed` certain (for example a test pause, as `BLT_LOOP_TEST_PAUSE_FILE` does), so M4 fails its test and the case-2 test fails without the fix, in each run, not only under stress.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --check` pass; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (`cli` 728 passed, 0 failed, 1 ignored; other binaries 14, 62, 23 passed). No `_engine` process left (`pgrep -af _engine`: none), also after the stress runs and mutants.
- Round 09 D1, `loop_engine_session_wait_restarts_cruise_driver` 180 times, 60 at the same time: checked by a run of the test binary (3 batches of 60): 180 pass, 0 fail.
- Round 09 D1, one issue: `tests/cli.rs:13436` asserts the close line, `Run ended: 1 issue: 1 closed, 0 stopped` and `ends_with("Next: none\n")` in the call with the close line (read). 60 of 60 pass at the same time.
- Round 09 D1, second issue running: `tests/cli.rs:13463` asserts no `Run ended:`, no `Step: closer SECOND,`, no `Next: none` end in the call with the first close, then `Run ended: 2 issues: 2 closed, 0 stopped` (read). 40 of 40 pass at the same time.
- Round 09 D1, `wait_cruise_issue` change: code read (`src/loop/engine.rs:1241-1320`). A stop of this issue still ends the wait at once (`read_stop` check before the run state check); the driver restart check stays in the loop.
- Round 09 D2: helper `tests/cli.rs:60023` and tests `:60074` (`--finish --summary done`), `:60083` (`--rebase`), `:60089` (`--check-base`) assert `waits for the close of FIRST`, the stderr `blt-loop: B2 is claimed: the closer works on an issue in review whose last decision is accepted.\nNext: blt-loop dev B2\n`, and status `claimed` (read). Mutants:
  - M1 `Close::new(issue.clone(), ...)` at `src/loop/close.rs:1684` (`close_finish`): only the `--finish` test fails.
  - M2 the same at `:1752` (`close_rebase_entry`): only the `--rebase` test fails.
  - M3 the same at `:1816` (`close_gate_entry`): only the `--check-base` test fails.
- Round 09 D1 mutants: M4 (done list `&[]` in `wait_cruise`) not caught (lead-1); M5 (no `cruise_issues_remain` in `wait_cruise_issue`) caught 24 of 180 under stress only (lead-1). With the 1500 ms probe sleep, the handed-over code passes all three D1 tests.
- Rejected point of round 09 (`work ID` and `navigate cruise ID` at the same time): the handoff says the start paths call `busy_issue` without the issue lock. Code read: `src/loop/cruise.rs:105` (`busy_issue`), called at `:437` and `:510`; no `lock_issue` or `IssueLock` in `src/loop/work.rs` (grep). Not reproduced; it stays rejected, no change.
- `Contract notes:` in the handoff: the section is empty; the header of `blt-loop audit B190` names no contract note IDs, so no finding.
- Points without mutants: text, README and role texts (not changed this round per handoff; text points need none). Other contract points were checked with mutants in rounds 07 to 09; this round changed only `src/loop/cruise.rs`, `src/loop/engine.rs` and tests per handoff.

## Not verified

- Case 2 of lead-1 without the probe sleep: the window is between two file writes; I did not hit it with the plain build. A run of the probe test in a loop of many runs on the plain build would confirm how often it shows.
- I could not read this round's change as a diff against round 09: all work is uncommitted, and no copy of the round 09 tree exists. I read the places the handoff names and the functions around them.

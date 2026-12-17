# Audit: B190, round 12 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff f9de5945a591 untracked e69de29bb2d1). `blt-loop status B190` after the gates and mutants gave the same line. Later round: I checked D1 of round 11 and the code changed for it. Mutants ran only in a copy without `.git` in the worktree's ignored `tmp/` (AGENTS.md: not in `/tmp`), deleted at the end.

## Findings

None.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q` exit 0 (14, 62, 732 and 23 passed, 0 failed, 1 ignored in `cli`). `pgrep -fa _engine` after the suite, the mutants and the repeat run: no process.
- Round 11 D1, `session wait ID`: `tests/cli.rs:13626` asserts that the call opened the gate, has the close of the second issue, has `Run ended: 2 issues: 2 closed, 0 stopped` and ends with `Next: none` (read). Mutant ME (`continue` after the take removed, `src/loop/engine.rs:1328`): this test, and only this one, failed in 5 of 5 runs.
- Round 11 D1, `navigate cruise`: `tests/cli.rs:13597` asserts the same and both close lines (read). Mutant MC (`continue` after the take removed, `src/loop/cruise.rs:292`): this test, and only this one, failed in 5 of 5 runs.
- Filter for the mutants: `last_close wait_stops_at_a_close session_wait_restarts_cruise` (7 tests, with the four tests of round 11). Without a mutant: 7 passed in 3 of 3 runs. Mutants undone: `cmp` of `engine.rs` and `cruise.rs` with the worktree: same.
- The window is certain: `gate_close` (`src/loop/engine/driver.rs:1760`, called at `:679`) holds the driver before it writes the close line; only `pause_before_take` (`src/loop/engine.rs:826`, called at `:1314` and `src/loop/cruise.rs:281`), after the peek, opens the gate and waits until the events file gets bigger (read).
- Repeat run of the two new tests: 20 processes, 10 at the same time: 20 PASS.
- No product behavior change: both hooks return at once without `BLT_LOOP_TEST_CLOSE_GATE` (read). By change time, only `src/loop/engine.rs`, `src/loop/cruise.rs`, `src/loop/engine/driver.rs` and `tests/cli.rs` changed after the handoff of round 11.
- `Contract notes:` the header of `blt-loop audit B190` names no IDs, so no finding.
- Points without mutants: all other contract points. This round changed only test hooks and tests; those points were checked in rounds 07 to 11.

## Not verified

- The change of this round as a diff against round 11: all work is not committed. I read the places the handoff names and the functions around them, and used the change times of the files.

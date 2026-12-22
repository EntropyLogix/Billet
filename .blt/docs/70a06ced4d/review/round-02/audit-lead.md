# Audit: B262, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B262` and of `blt-loop status B262` after the audit: matches the handoff (HEAD 80a28fa, diff 845a39a8d025, untracked e69de29bb2d1). I read the diff in `/config/workspace/Billet-b262` against `main` (80a28fa, no commits on the branch, changes not committed). Mutants and probes ran in a copy in `/tmp/b262m` with its own `target`; the copy is deleted.

## Findings

None.

## Verified claims

- Gates (commands, in the worktree, default `TMPDIR`): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (14, 0, 91, cli 950 passed 1 ignored, loop_prompts 23, 0, 0). Handoff claim confirmed.
- Previous decision, D1 (rework in the closer session, no `failed` stop):
  - Code read: `src/loop/engine/driver.rs:928` (normal end, before the question and exit-code paths), `:883` (failed start), `:2038` (prepare failure), `:2088` (launch failure, with a reload before the check). Each one marks the session done, releases the close lock, and writes no stop.
  - The marker `closer-started-history` is now written before `launch_engine_role` (`:2071-2077`), so every launched closer has its own marker.
  - Tests read: `loop_cruise_rework_from_closer_session_starts_next_round` (`tests/cli.rs:17900`) asserts round 02 dev `handoff written`, no `: failed`, and `: round limit`. `loop_work_rework_from_closer_session_starts_next_round` (`:17928`) asserts the same in `session wait`, with `Count: 2 of 2`. Both pass in the gate run.
  - Mutant M6 (`if false && ...` at `:928`): both tests fail (`0 passed; 2 failed`, panics at `tests/cli.rs:17912` and `:17954`). Done.
- Previous decision, D2 (work test): `loop_work_rework_after_closer_stop_starts_next_round` (`tests/cli.rs:17963`) passes. Mutant M3 (the `self.clear_reworked_closer_stop(0)?;` line in `tick_work` deleted): the test fails (exit 101, panic at `tests/cli.rs:17988` after 120 s). Done.
- Previous decision, D3 (an older rework keeps `failed`): `loop_cruise_keeps_failed_closer_stop_for_older_rework` (`tests/cli.rs:17998`) passes. Mutant M2 (`skip(line_count)` changed to `skip(0 * line_count)` at `:2249`): the test does not end; I stopped it after 400 s (exit 124, "running for over 60 seconds"). This counts as caught: the test does not pass. Done.
- Same case group in a later round (`later round`): a closer rework in round 01, then the round 02 closer stops with no rework. Checked by a probe test in the copy (the fake closer reworks once, then stops without a close), `navigate cruise ID --rounds 3`: round 01 shows `Step: closer B1, ..., round 01, not done` and no stop; round 02 dev and lead run; then `Stop: B1 round 02: failed`. Running `navigate cruise` again keeps `B1  stop: failed`, and `status` shows `Stop: B1 round 02: failed`. The round 01 rework is not counted again, because the marker is written again at the round 02 closer launch.
- A closer with no close and no rework stays `failed`: `loop_cruise_stops_when_closer_ends_without_closing` (`:17815`) and `loop_cruise_closer_without_finish_is_not_done` (`:18046`) pass. The second test caught mutant M1 in round 01, and that code is the same now.
- The next dev does not start while the closer session runs: `process_completed` and the tick return while `issue_has_running` is true (code read, `driver.rs:676-678`).
- Text points (no mutants): `loop/roles/closer.md:33` has the new rework line, and the 4 `tests/snapshots/loop/close/*` snapshots change only by that line (diff read). The stop line `Rework: blt rework ID --reason TEXT ...` is asserted at `tests/cli.rs:17853`. Basic English: checked.
- Contract notes: the issue has no `Contract notes:` IDs, and the handoff section is empty. Nothing is missing.
- Mutant points: D1 normal end (M6, caught), work clear (M3, caught), older rework (M2, caught by a test that does not end). With no mutant: the failed-start, prepare-failure and launch-failure checks (no test can make a rework happen inside those windows; see Not verified), and the text points.

## Not verified

- Closer prepare failure after an older closer rework: that stop path (`driver.rs:2042-2054`) does not write a new `closer-started-history`. A stop written there would be checked against the marker of an earlier round's closer by `clear_reworked_closer_stop`, so an old rework could clear it. From code read, this path cannot be reached for the closer: `role_checks` refuses `close` only when the status is not `review` (`src/loop/session.rs:1096-1108`) or when no setting is found, and `start_named_role` checks both before. A probe that makes `prepare_engine_role` fail for the closer in round 02, after a round 01 closer rework, would confirm or refute it.
- Rework inside the failed-start and launch-failure windows (`driver.rs:883`, `:2088`): code read only. The test harness has no hook to make a rework happen there.
- Fallback with no `closer-started-history` key: as in round 01, only for runs started before this change. Not in the contract.

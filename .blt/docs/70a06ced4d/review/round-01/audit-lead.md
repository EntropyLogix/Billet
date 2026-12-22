# Audit: B262, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B262`: matches the handoff (HEAD 80a28fa, diff 05f65d90906b, untracked e69de29bb2d1). I read the diff in `/config/workspace/Billet-b262` against `main` (80a28fa). Probes and mutants ran in a copy in `/tmp/b262audit`, not in the worktree.

## Findings

### lead-1 (P1) A rework made during the closer session still gives a `failed` stop

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1104-1117` (closer "not done" path in `process_completed`; also the failed-start paths at `:880-893`, `:2016-2031`, `:2050-2063`). The rework is seen only later, by `clear_reworked_closer_stop` at the start of the next tick (`:186`, `:258-260`).
- Problem: the contract case is "a closer session ends and the issue was sent back with `blt rework` after that closer started". This is the B260 case (note of 09:36:41: the closer sent B260 back by the navigator's answer, so the rework was made in the closer session). When the closer session ends, the engine does not check for that rework: it writes `Stop: ... failed` with `Answer: again / stop` and puts it in the events. The next tick clears it, so the run goes on, but the navigator or supervisor already got a `failed` stop that asks for an answer:
  - cruise: `blt-loop navigate cruise ID` prints `Stop: B1 round 01: failed`, `Issues: B1 stop: failed` and `Next: answer each stop above, then run blt-loop navigate cruise again`. Then `blt-loop answer B1 again` is refused (`B1 has no stop to answer.`, or later `the stop of B1 (round limit) takes one-more-round or stop, not again.`).
  - work: `blt-loop session wait B1` ends at `Stop: B1 round 01: failed` with `Next: blt-loop answer B1 again ...` (the supervisor role says: show it to the person and pass their answer). In my probe, later `session wait` calls printed the same round 01 `failed` block again and again for about 9 minutes, and never the round 02 steps, while the engine went on to round 03 in the background.
  - The events file has one `Stop: ... failed` block for every round that ends with such a rework.
- Reproduce: in a copy, add to the `closer)` branch of `CRUISE_AGENT` (`tests/cli.rs`) an env switch that runs `blt rework "$id" --reason "closer: gates failed"` and exits 0. Then:
  - `cruise_setup` + `cruise_prepare`, `s.ok(&["navigate", "cruise", &id], &[("CRUISE_CLOSER_REWORK", "1")])`: output has `Step: closer B1, agent claude, round 01, not done` and `Stop: B1 round 01: failed`.
  - `s.ok(&["work", &id], &[("CRUISE_CLOSER_REWORK", "1")])`, then `work_wait_until(... "round 02, handoff written")`: the wait output is only the round 01 `failed` block, repeated; the state dir `events` shows rounds 02 and 03 ran.
- Expected: when the closer session ends and a `rework requested:` history line is after the closer start, the engine writes no `failed` stop and no `not done` stop block; it starts the dev of the next round at once, as after a lead's `changes needed` and a `rework` answer (in cruise: no stop for this; in work: `session wait` shows the next round's steps). The round limit still applies (it does today: probe below). A test runs a closer that calls `blt rework` in its session and checks that cruise and work show no `failed` stop and start the round 02 dev.

### lead-2 (P2) No test for the work run

- Kind: normal use
- Where: `src/loop/engine/driver.rs:186` (`tick_work`); tests: only `tests/cli.rs:17860` (cruise).
- Problem: the contract says "In `work` and `cruise`". No test runs `blt-loop work` with a closer stop and a rework. Mutant M3 (remove the `clear_reworked_closer_stop(0)` call in `tick_work`) passes all 117 `closer` tests and all 83 `work` tests.
- Reproduce: in a copy, delete `self.clear_reworked_closer_stop(0)?;` at `driver.rs:186`; `cargo test --locked --test cli closer` and `cargo test --locked --test cli work`: all pass.
- Expected: a test with `blt-loop work ID` where the closer stops, then `blt rework`, then the work run starts the round 02 dev (`session wait` shows `Step: dev ID, ..., round 02`). This test fails with mutant M3. With lead-1 fixed, it also covers the rework made in the closer session.

### lead-3 (P2) No test that a rework from before the closer start keeps `failed`

- Kind: normal use
- Where: `src/loop/engine/driver.rs:2181-2210` (`rework_requested_after_closer_started`, the `skip(line_count)` part).
- Problem: the contract counts only a rework "after that closer started". No test has an older rework. Mutant M2 (`skip(line_count)` changed to `skip(0)`, so any rework in the history counts) passes all 117 `closer` tests. With M2, an issue that had a `changes needed` rework in round 01 and a closer that stops in round 02 would lose its `failed` stop and start round 03. The real code keeps the stop (probe C2 below).
- Reproduce: in a copy, change `skip(line_count)` to `skip(0 * line_count)` at `driver.rs:2185`; `cargo test --locked --test cli closer`: 117 passed.
- Expected: a test where round 01 ends with `changes needed` and a `rework` answer, round 02 is accepted, the closer stops with no rework, and `navigate cruise` run again keeps `Stop: ID round 02: failed` and starts no round 03 dev. It fails with mutant M2.

## Verified claims

- Gates (command, in the worktree, default `TMPDIR`): `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -q -- -D warnings` ok; `cargo test --locked -q` exit 0 (cli: 946 passed, 1 ignored; prompts: 23 passed; others pass). Handoff claim confirmed.
- `loop_cruise_rework_after_closer_stop_starts_next_round` (`tests/cli.rs:17860`): read; it asserts `Step: dev ID, agent claude, round 02, handoff written` and no `Stop: ID round 01: failed` in the second run. Passes in the gate run. It covers only a rework made after the closer stop, not in the closer session (lead-1).
- `loop_cruise_closer_without_finish_is_not_done` (`tests/cli.rs:17892`): asserts the `failed` stop stays with no rework. Passes.
- Stop text: `loop_cruise_stops_when_closer_ends_without_closing` asserts the new `Rework: blt rework ID --reason TEXT ...` line (`tests/cli.rs:17845`). Role text: `loop/roles/closer.md:33` has the new line; the 4 `tests/snapshots/loop/close/*` snapshots changed only by that line (diff read). Text points, no mutants.
- "Regression before fix" claim: not run as written; mutant M5 (remove the cruise call at `driver.rs:259`) makes the new test fail, so the test does check the fix.
- Mutants (copy in `/tmp/b262audit`, filter `closer` = 117 tests, `work` = 83 tests):
  - M1, rework condition dropped (`|| !rework_requested_after_closer_started(...)` replaced by `|| stop.round.is_empty()`): caught by `loop_cruise_closer_without_finish_is_not_done` and `loop_cruise_runs_closer_again_for_finish_left_on_a_closed_issue`.
  - M2, any rework counts (`skip(0)`): not caught (lead-3).
  - M3, no clear in `tick_work`: not caught (lead-2).
  - M5, no clear in `tick_cruise`: caught by `loop_cruise_rework_after_closer_stop_starts_next_round`.
  - Text points (closer role text, stop line): no mutants, checked by test assertions above.
- Probes (extra tests in the copy, with an env switch in `CRUISE_AGENT` for a closer that runs `blt rework`):
  - Rework after the stop, work run (probe D): `session wait` shows `Step: dev B1, agent claude, round 02, started` and the run goes on. Works.
  - Rework after the stop, cruise with `--rounds 1` (probe B): the second run prints `Stop: B1 round 01: round limit`, `Count: 1 of 1`. Round limit kept.
  - Rework in the closer session, work run with limit 3 (probe 4W): rounds 02 and 03 start, then `round limit` stop `Count: 3 of 3`; but a `failed` stop block for every round (lead-1).
  - Rework in the closer session, cruise (probes A, A2, 4C): `failed` stop in the output (lead-1); after the background driver or a new `navigate cruise`, round 02 starts.
  - Older rework (round 01 `changes needed`, then closer stop in round 02, probe C2): `failed` stays after `navigate cruise` again. Code correct; test missing (lead-3).
  - `blt rework` after the stop, then `blt-loop answer ID again` (probe F): refused with `B1 has no stop to answer.`, `Next: blt-loop status B1`; a new `navigate cruise` starts round 02. Clear refusal, no harm.
- Case list (first round):
  - files missing, unreadable, empty: the `closer-started-history` key missing sends the check to the fallback by session `started` times; not checked by a probe (see Not verified).
  - a tool failing in the middle: a failing `blt rework` makes no history line, so nothing is cleared (code read); a kill between `clear_stop` and `progress_set answered` not checked by a probe (see Not verified).
  - parallel work: cruise clears every queued issue in a loop (`driver.rs:258-260`); not checked with two issues by a probe (see Not verified).
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the change reads only the issue history and the engine state files, no git.
  - the system (OS, git version, long paths, letter case): not used here, because the change compares history lines and `YYYY-MM-DD HH:MM:SS` stamps only; no paths or git.
  - a run started again or stopped in the middle: checked by probes (cruise run again after the stop: A2, B, C2, F; work driver going on: D, 4W).

## Not verified

- Fallback path with no `closer-started-history` key (runs started before this change): would be confirmed by a probe that removes that line from the state `engine` file after the closer start, then reworks and runs again. Second-level stamps (`stamp > started`) can miss a rework in the same second as the closer start.
- Kill between `engine::clear_stop` and `progress_set(answered=1)` in `clear_reworked_closer_stop`: would be confirmed by a probe that stops the driver there and runs `navigate cruise` again.
- Two queued issues in cruise, one with a closer stop and rework: would be confirmed by a cruise probe with two issues.

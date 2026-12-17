# Audit: B190, round 11 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 1983e0afe4f6 untracked e69de29bb2d1). `blt-loop status B190` after my work gave the same line. Later round: I checked D1 of round 10, the rejected point, and the repaired `wait_work`. Mutants and probes ran in a copy without `.git` (`/tmp/b190-r11-lead/copy`, own target dir, deleted at the end).

## Findings

### lead-1 (P3) The check again after the take of events, in both cruise wait paths, has no test

- Kind: rare system (timing between the peek and the take of events)
- Where: `src/loop/engine.rs:1302-1309` (`wait_cruise_issue`, the `continue` after `consume_events`); `src/loop/cruise.rs:285-290` (`wait_cruise`, the same). Tests `tests/cli.rs:13436`, `:13463`, `:13507`, `:13529`.
- Problem: the handoff says this second check makes sure that "a close line that comes between the peek and the take cannot give a call with the last close and no end". The code does that (probe below), but no test fails when the check is removed:
  - mutant MF: remove the `if ... { continue; }` after the take in `wait_cruise_issue`: `cargo test --test cli -- last_close wait_stops_at_a_close session_wait_restarts_cruise`: 5 passed.
  - mutant MG: remove the same check in `wait_cruise`: the same 5 passed.
  The handoff names M4b and M5 (only the first check) as not caught and says the second check covers them; it gives no test for the second check.
- Reproduce: in a copy, add a 5000 ms sleep in `wait_cruise_issue` between `if stopped || other_runs || timed_out {` and the `consume_events` under it (probe only; it widens the window). Run `loop_cruise_session_wait_that_sees_the_last_close_of_another_issue_prints_the_end` with `--nocapture` and print each `session wait` output.
  - Handed-over code: the first call takes both close lines and ends with `Run ended: 2 issues: 2 closed, 0 stopped` and `Next: none` (right; the test fails only at its own first assert, because the sleep puts both closes in one call).
  - Handed-over code with MF: the call has `Step: closer B2, agent claude, round 01, closed` and ends with `Next: run blt-loop navigate cruise again`, with no `Run ended:` line (wrong: design T8, decision 20, round 10 D1).
- Expected: a test that fails in each run when the check after the take is removed, in `wait_cruise_issue` and in `wait_cruise`. For example a test pause between the peek and the take (as `BLT_LOOP_TEST_CLOSE_PAUSE`), so the last close line comes in that window; the call that takes it prints the end lines and `Next: none`.

## Verified claims

- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --check` pass; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (`cli` 730 passed, 0 failed, 1 ignored; other binaries 14, 62, 23 passed). No `_engine` process left (`pgrep -af _engine`: 0), also after mutants, probes and the stress run.
- Round 10 D1, test pause: `src/loop/engine/driver.rs:680` and `:682` call `pause_after_close_write` (`:1759`, 1500 ms when `BLT_LOOP_TEST_CLOSE_PAUSE` is set) after the close line and after `state=closed` (read).
- Round 10 D1, one issue in `navigate cruise`: `tests/cli.rs:13436` sets the pause and asserts the close line, `Run ended: 1 issue: 1 closed, 0 stopped` and `ends_with("Next: none\n")` (read). Mutant MH (done list without close lines, `src/loop/engine.rs:1024`, the round-10 rule): this test and `:13529` fail.
- Round 10 D1, B1 and B2 with `--parallel 1`, `session wait B1`: `tests/cli.rs:13529` asserts the first call has the B1 close and no B2 close, and the call with the B2 close has `Run ended: 2 issues: 2 closed, 0 stopped` and ends with `Next: none` (read). It fails with MH (above), which is the round-10 rule.
- Round 10 D1, `wait_cruise_issue` stops at its final state with no other issue: mutant MI (`end_due` always false in `wait_cruise_issue`): `:13507` and `:13529` fail.
- Mutant MA (`closed_ids` gives nothing): `:13463` and `:13529` fail.
- Round 10 D1, `:13463` still passes; full suite passes (above).
- Stress: the cli test binary with filter `last_close wait_stops_at_a_close session_wait_restarts_cruise`, 2 batches of 20 processes at the same time: 40 PASS, 0 FAIL.
- Every mutant undone: `cmp` of `engine.rs`, `cruise.rs`, `tests/cli.rs` with the saved files: same.
- Repaired `wait_work` (`src/loop/engine.rs:1159-1260`): I took the full read of `src/loop/engine.rs` at 2026-12-17 16:27:00 UTC from a session transcript (`196f4130-...jsonl`, lines 1060-1161 of that read) and compared it with the current lines 1159-1260 by `diff`: byte-equal, 102 lines. A round-08 transcript (`5543a3ba-...jsonl`, 17:23:45 UTC, `grep -n` output) gives `wait_work` at 1115 and `wait_cruise_issue` at 1217: 102 lines, the same length. No handoff or decision of rounds 08 to 10 names `wait_work` (grep). Work wait tests pass in the full suite.
- Rejected point of round 10 (`work ID` and `navigate cruise ID` at the same time): not changed this round per handoff; not reproduced; it stays rejected.
- `Contract notes:` in the handoff: the section is empty; the header of `blt-loop audit B190` names no contract note IDs, so no finding.
- Points without mutants: text, README and role texts (not changed this round per handoff). Other contract points were checked with mutants in rounds 07 to 10; this round changed only the two wait paths, the driver test pause and tests.

## Not verified

- Time out while the end is due: in both wait paths, `timed_out` stops the wait before the end file comes (`src/loop/cruise.rs:285`, `src/loop/engine.rs:1302`, `!timed_out`). Then the call prints the last close with no end lines, and the next call prints them with `Next: none`. With the default wait of about 9 minutes and an end that comes in milliseconds, I did not hit it; a run with a very short `--timeout` and the close pause would show how it looks. Not a finding: design decision 20 lets an ended run print its events in one more call.
- I could not read this round's change as a diff against round 10: all work is uncommitted (intent-to-add). I read the places the handoff names and the functions around them.

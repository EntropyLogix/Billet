# Audit: B285, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B285` and `blt-loop status B285`: `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 775200ffe311 untracked e69de29bb2d1)`. Read as `git diff` in `/config/workspace/Billet-b285` (changes not committed: `src/loop/engine/driver.rs`, `tests/cli.rs`; no new files).

## Findings

### lead-1 (P1) The extra auditor starts after the gate report has a verdict but before the gate session has ended; the new test fails often

- Kind: normal use
- Where: `src/loop/engine/driver.rs:584` (`gate_ended`) and `src/loop/engine/driver.rs:609` (`start_due_extras`); called from `src/loop/engine/driver.rs:293-295` only when the issue has a running session. Test `tests/cli.rs:69019` (`loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings`).
- Problem: `start_due_extras` runs while sessions of the issue run, the gate session too. `gate_ended` reads only the file `audit-gate.md`. The gate writes its report and then still runs for some time (the fake gate: `printf ... >"$rounddir/audit-gate.md"`, then exit; a real agent: report, then `blt-loop status`). In that time the verdict is `no findings`, so `start_due_extras` starts `audit-2` before the engine has seen the gate end. The output then has `Step: audit-2 B1, agent claude, round 01, started` before `Step: gate B1, agent codex, round 01, no findings`, and the test fails at its order assertion. The lead step (`driver.rs:1589`) does not have this gap: it runs only when no session of the issue runs. The handoff says the one failure was a stale build; that is not the cause: the failure comes back on a clean build with no source change.
- Reproduce: in `/config/workspace/Billet-b285`, with the built test binary, run `cli-948c36e7f224212d --exact loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings` 30 times. Result: 13 of 30 failed with no load; 9 of 30 failed with 22 busy CPU loops; 3 of 5 failed in `cargo test --test cli -- loop_cruise_extra_auditor loop_work_extra_auditor_starts`. Every failure: `panicked at tests/cli.rs:69019:5`, event order `gate started | audit-2 started | gate no findings`.
- Expected: `start_due_extras` starts nothing while the gate session of this round still runs (the gate auditor "has ended", as the title says), also when its report already has a verdict. The test passes 30 of 30 runs, also under load. Probe: in a copy, with only one more condition in `start_due_extras` (the gate role of this round is busy, `issue_role_busy(&state, "gate", round)`), the test passed 30 of 30.

### lead-2 (P2) After the gate's `changes needed` with no decision, the lead step still starts the extra auditor in that round

- Kind: normal use
- Where: `src/loop/engine/driver.rs:584-590` (`gate_ended` counts `changes needed` as ended) and the lead step `src/loop/engine/driver.rs:1589-1611` (with `auditors extra` it starts the pending extras when `gate_ended` is true).
- Problem: the contract says that after `changes needed` the extra auditors do not start in that round, with one check used by both places. The `changes needed` rule is only in `start_due_extras` (`driver.rs:610`), not in the shared check. When the gate report says `changes needed` and there is no `decision.md` (gate step `changes needed, no decision`), the issue goes to the lead, and the lead step starts `audit-2` in round 01.
- Reproduce: probe test in a copy of the worktree: `gate_extra_setup`, then `work ID --rounds 2` with `CRUISE_GATE_VERDICT_R01=changes needed` and `CRUISE_GATE_NO_DECISION=1`. Events: `Step: gate B1, agent codex, round 01, changes needed, no decision`, then `Step: audit-2 B1, agent claude, round 01, started`.
- Expected: the one shared check also holds the extra auditors back after a gate `changes needed` in this round, in both places; in that case the lead works with no extra auditors in the round. A test shows it and fails without the fix.

### lead-3 (P2) No test fails when the `changes needed` condition in `start_due_extras` is removed

- Kind: normal use
- Where: `src/loop/engine/driver.rs:610`; test `tests/cli.rs` `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed`.
- Problem: the fake gate writes `decision.md` right after `audit-gate.md` and ends at once, so the time in which `start_due_extras` sees `changes needed` with the gate session still running is too short for the test to see. The test passes with or without this condition.
- Reproduce: mutant M2 (below): `if !Self::gate_ended(&issue, &state) {` in place of the two-part condition. `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed`: 3 of 3 runs passed.
- Expected: a test in which the gate report says `changes needed` while other sessions of the issue run, and which fails with mutant M2. (If the fix of lead-1 and lead-2 makes this condition part of the one shared check, the test for lead-2 may cover it; it must fail with the condition removed.)

### lead-4 (P3) The `changes needed` cruise test always waits 120 s

- Kind: normal use
- Where: `tests/cli.rs` `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` (uses `cruise_finish`, `tests/cli.rs:14394`).
- Problem: `cruise_finish` waits for `Next: none`. In this test the run stops at `changes needed` for an answer, so `Next: none` never comes and the helper polls `navigate cruise` until `LONG_LIMIT` (120 s, `tests/cli.rs:14208`). The test takes 120 s in every run and adds 2 minutes to the suite.
- Reproduce: `cargo test -q --test cli -- --exact loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed`: `finished in 121.73s`; all 36 runs took 121-123 s.
- Expected: the test waits until the `changes needed` stop is shown, then checks and ends the run, and takes a few seconds.

## Verified claims

- Handoff "`start_due_extras` starts nothing while the gate has not ended": true for the gate report (read `driver.rs:584-614`); not true for the gate session, see lead-1.
- Handoff "one function, used by `start_due_extras` and the lead step": read `driver.rs:609` and `driver.rs:1589`. The `changes needed` rule is only in one place, see lead-2.
- Handoff "`work` does not use `start_due_extras`": true; `tick_work` (`driver.rs:182-212`) calls only `drive_issue`; `start_due_extras` is called only from `tick_cruise` (`driver.rs:294`).
- Handoff "tests fail without the fix": mutant M1 (below) confirms the two cruise tests fail. The `work` test passes without the fix, as the handoff says; mutant M4 shows it does catch extras started with the gate in `work`.
- Handoff "one failure, stale build": not confirmed; the cause is lead-1.
- Navigator's question 1 (30 runs each, also under CPU load): `no findings` cruise test: 13/30 failed with no load, 9/30 failed under load (22 busy loops on 22 CPUs); `work` test: 0/30 failed with no load, 0/30 under load; `changes needed` cruise test: 0/30 failed under load, 10 runs at a time, plus 6 more runs, all passed. Cause found: lead-1.
- Navigator's question 2 (gate waits for a limit or peak hours): checked by a probe. Gate with `peak_hours` at `BLT_LOOP_TEST_NOW=2026-12-21T01:30:00Z`, extra with none: events show `Step: gate B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC` and no `audit-2` line after 6 more `navigate cruise` calls. A waiting gate has no session and no report, so `gate_verdict_of` is `None` and `gate_ended` is false. A limit wait goes through the same `pick_role` wait result (code read, `driver.rs:2073` onward); not run.
- Gates: `cargo fmt --check`: exit 0. `cargo clippy --all-targets -- -D warnings`: exit 0. Full `cargo test`: exit 0, all passed (cli 1021 passed, 1 ignored) in this one run; lead-1 makes the suite fail at random.

Cases:
- files, missing: checked by a probe (waiting gate, no report: extra held back).
- files, unreadable, not made by the tool, empty: not used here, because the check reads the gate report with the old, unchanged `gate_verdict_of`; every verdict other than `no findings` and `changes needed` (empty, `missing Verdict section`, `accepted`) counts as not ended (code read `driver.rs:584-590`), the same as before in the lead step.
- tool failing in the middle of a change: not used here, because the change only reads files; it writes nothing.
- parallel work: checked by a probe (10 test runs at a time under CPU load). Other issues changing main: not used here, because the check is per issue and reads only that issue's round files.
- repository (submodules, nested checkouts, renames, long histories): not used here, because the change has no git operation.
- system (other OS, git version, long paths, letter case): not used here, because the change adds no path, OS or git call.
- run started again or stopped in the middle: not used here, because the check keeps no state; each tick reads the report again.

Mutants (in a copy at `/tmp/b285-audit/mut`, own target dir):
- M1, extra waits for the gate in cruise: the gate check in `start_due_extras` removed. Both new cruise tests failed (`tests/cli.rs:69019`, `tests/cli.rs:69041`). Caught.
- M2, no extra after `changes needed` in cruise: only the `changes needed` part removed. `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` passed 3 of 3. Not caught: lead-3.
- M3, no gate works as before: `gate_ended` made false when the table has no gate. 5 tests failed (`loop_engine_extra_auditors_run_at_the_same_time`, the two peak-hours extra tests, `loop_cruise_audit_option_takes_one_extra_auditor`, `loop_cruise_change_at_stop_while_extra_auditor_runs`). Caught.
- M4, same in `work`: the lead step in `work` also starts the pending extras when it starts the gate. `loop_work_extra_auditor_starts_only_after_the_gate_has_no_findings` failed at `tests/cli.rs:69060`. Caught.
- Points with no mutant: the README gates (not behavior).

## Not verified

- A gate that waits for a usage limit (not peak hours): only read in code; a probe with a limit wait for the gate would confirm.

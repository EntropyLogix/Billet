# Audit: B285, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B285` and `blt-loop status B285`: `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff b1904d0fbcac untracked e69de29bb2d1)`. Read as `git diff` in `/config/workspace/Billet-b285` (changes not committed: `src/loop/engine/driver.rs`, `tests/cli.rs`; no new files).

## Findings

### lead-1 (P2) The cruise `changes needed` test does not check the `changes needed` rule; no test catches it removed from `start_due_extras`

- Kind: normal use
- Where: `src/loop/engine/driver.rs:622` (`start_due_extras` calls `extras_may_start`); test `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` (`tests/cli.rs`, about line 69024).
- Problem: the contract wants a cruise test that shows the extra auditor never starts after `changes needed`, and that fails without the fix. In that test the gate writes `decision.md`, so cruise stops when the gate session ends; while it runs, `gate_busy` holds the extras. So the test checks only the "gate session still runs" part, not the `changes needed` part. The cruise path where the `changes needed` part matters is the gate step `changes needed, no decision`: the lead runs, and `start_due_extras` is called on each tick while it runs. No test covers it. The product code is right on this path today (probe P1 below); only the guard is missing.
- Reproduce: in a copy of the worktree (own target dir):
  - mutant M2 (`extras_may_start` returns `gate_ended` only): `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` passed 3 of 3 (only the `work` test caught it, see "Verified claims").
  - mutant M5 (`start_due_extras` calls `gate_ended` in place of `extras_may_start`; the lead step unchanged): full `cli` suite `1018 passed; 0 failed` (plus the 4 `loop_probe_runs_*` tests, passed). Probe P1 with M5: `Step: lead B1, agent claude, round 01, started`, then `Step: audit-2 B1, agent claude, round 01, started` while the lead runs.
- Expected: a cruise test with a gate `changes needed` and no decision (`CRUISE_GATE_NO_DECISION=1`) and a lead that runs some seconds (for example `CRUISE_SLEEP=lead:4`) shows no `audit-2` line in round 01. It fails with mutant M5 and with mutant M2.

## Verified claims

Previous decision (round 01):

- D1 (extras wait for the gate session): done. `gate_busy` (`driver.rs:584`) is true while a not-foreign gate session of this round has no `engine_done`; `gate_ended` needs it false; `start_due_extras` checks `extras_may_start` (`driver.rs:622`). The handoff no longer says "stale build"; it names the cause. Runs with the built test binary, `--exact`, every log `1 passed`:
  - `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings`: 30 of 30 with no load; 30 of 30 under 22 busy CPU loops on 22 CPUs, 6 runs at a time.
  - Mutant M1 (`!self.gate_busy(...)` in `gate_ended` made `true`): this test failed 5 of 5 at `tests/cli.rs:69019` (`assert!(gate < extra)`). The handoff names another message (`sessions failed or started again: 0`); the claim "the cruise test fails" holds.
- D2 (`changes needed` in the shared check, with a test): done for the shared check. `extras_may_start` (`driver.rs:600`) holds the extras after `changes needed`; the lead step uses it (`driver.rs:1616`). `loop_work_extra_auditor_never_starts_after_the_gate_changes_needed_with_no_decision`: 30 of 30 with no load, 30 of 30 under load. Mutant M2: this test failed 3 of 3 at `tests/cli.rs:69064`. The cruise side of the same rule has no guard: lead-1.
- D3 (the `changes needed` cruise test ends in seconds): done. 30 runs took 3.6 to 4.6 s each (`finished in` lines); 30 of 30 with no load, 30 of 30 under load.
- `loop_work_extra_auditor_starts_only_after_the_gate_has_no_findings`: 30 of 30 with no load, 30 of 30 under load (7.3 to 8.2 s each).
- Navigator note, question 1 (30 runs each, also under CPU load): all four new or changed tests, 120 of 120 with no load and 120 of 120 under load (counts above).
- Navigator note, question 2 (gate waits for a limit or peak hours): peak hours checked by a probe in round 01, code path not changed. Usage limit, checked by probe P2 now: `CRUISE_LIMIT=gate:codex`, events `Step: gate B1, agent codex, round 01, usage limit`, `Stop: B1 round 01: no agent left`, and no `audit-2` line after 5 more `navigate cruise` calls.
- Handoff "the lead step waits (starts nothing) while the gate is busy" (`driver.rs:1600`): true, but this return is never reached: `decide_and_act` has one caller (`driver.rs:794`), and it runs only when no session of the issue runs and every ended not-foreign session has `engine_done`; then `gate_busy` is false. No harm, no finding.
- Gates: `cargo fmt --check`: exit 0. `cargo clippy --all-targets -- -D warnings`: exit 0. `cargo test`: exit 0 (cli `1022 passed; 0 failed; 1 ignored`).

Same case groups on the paths of the fixes (later round):

- D1 group, "gate report has a verdict, gate not yet ended": engine gate session (test, 60 runs); gate retry after an exit code (code read, `driver.rs:1235-1250`: the old session gets `engine_done`, the new one is busy again); gate question (code read: the question stop makes `issue_at_stop` true, and `tick_cruise` skips the issue before `start_due_extras`, `driver.rs:290`); gate started outside the run (code read: foreign sessions do not count in `issue_has_running`, so `start_due_extras` is not called, and the run waits with `waiting-external`); gate waiting for peak hours or a usage limit (probes, round 01 and P2).
- D2 group, "gate said `changes needed`": `work`, no decision (test); cruise, with decision (test, stops); cruise, no decision, lead running (probe P1 on the real code: `Step: gate B1, agent codex, round 01, changes needed, no decision`, `Step: lead B1, agent claude, round 01, started`, no `audit-2` line during the 4 s lead, then `accepted` and `closed`). No test for this case: lead-1.
- No gate in the table: `gate_busy` and `gate_ended` return early (`driver.rs:585`, `driver.rs:590`); the 9 `extra_auditor` tests and the full suite pass.

Mutants (in a copy at `/tmp/b285-r2/mut`, own target dir, deleted after the audit):

- M1, extras wait for the gate session: caught (above).
- M2, `changes needed` part of the shared check removed: caught by the `work` no-decision test; not by the cruise `changes needed` test (lead-1).
- M5, `start_due_extras` uses `gate_ended`: not caught by any test (lead-1).
- Points with no mutant: no-gate behavior (no change on this path in round 02; caught by mutant M3 in round 01); README gates (not behavior).

## Not verified

- A gate started outside the run (by hand) while cruise runs other sessions of the issue: only read in code; a probe with an external gate session and a running engine session would confirm.

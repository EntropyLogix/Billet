# Audit: B285, round 03 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B285` and `blt-loop status B285`: `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 76b325a87095 untracked e69de29bb2d1)`. Read as `git diff` in `/config/workspace/Billet-b285` (changes not committed: `src/loop/engine/driver.rs` 33+/13-, `tests/cli.rs`; no new files).

## Findings

none

## Verified claims

Previous decision (round 02):

- D1 (cruise test for `changes needed` while the lead runs): done. `loop_cruise_extra_auditor_never_starts_while_the_lead_runs_after_the_gate_changes_needed` (`tests/cli.rs:69048`) uses `CRUISE_GATE_VERDICT_R01=changes needed`, `CRUISE_GATE_NO_DECISION=1`, `CRUISE_SLEEP=lead:4`, waits for the gate line `changes needed, no decision` and the lead line, and asserts no `audit-2` line in round 01 (`tests/cli.rs:69066`) and no `already has the audit report`. Runs of the built test binary with `--exact`:
  - 30 of 30 passed with no load (1.40 to 2.00 s each);
  - 30 of 30 passed under 22 busy CPU loops on 22 CPUs, 6 runs at a time.
- Handoff "fails with M5": confirmed. Mutant M5 (`driver.rs:622` calls `gate_ended` in place of `extras_may_start`): the new test failed 3 of 3, then 10 of 10 with no load and 12 of 12 under load; all 25 at `tests/cli.rs:69066`, each log has `Step: audit-2 B1, agent claude, round 01, started`.
- Handoff "fails with M2": confirmed. Mutant M2 (`extras_may_start` returns `gate_ended` only): the new test failed 3 of 3 at `tests/cli.rs:69066`; `loop_work_extra_auditor_never_starts_after_the_gate_changes_needed_with_no_decision` failed 3 of 3 at `tests/cli.rs:69091`.
- Handoff "no product code change": `git diff --stat -- src` is 33 insertions, 13 deletions, as in round 02; the diff of `driver.rs` is the round 02 code read again (`gate_busy`, `gate_ended`, `extras_may_start`, the check at `driver.rs:622`, the lead step at `driver.rs:1600-1616`).
- Handoff checks: `cargo fmt --check`: exit 0. `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output. `cargo test -q`: exit 0 (cli `1023 passed; 0 failed; 1 ignored`, others all ok).
- Navigator note (30 runs each, also under load; gate waiting for a limit or peak hours): the four other new tests had 30 of 30 with and without load in round 02, and the product code did not change; the new test, 30 of 30 both ways (above). Peak hours and usage limit: probes in round 01 and round 02, code path not changed.

Contract points:

- `start_due_extras` starts nothing while the gate report of this round is not ended: `driver.rs:622` (`extras_may_start`). One check used by both places: `extras_may_start` in `start_due_extras` and in the lead step (`driver.rs:1616`).
- After `no findings` the extras start as today: `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings`, `loop_work_extra_auditor_starts_only_after_the_gate_has_no_findings` (full suite passed).
- After `changes needed` no extras in that round: cruise with decision, cruise with no decision while the lead runs, `work` with no decision (three tests).
- A run with no gate works as before: mutant M3, caught.
- The test fails without the fix: mutants M1, M2, M5, M6, caught.

Full round cases:

- files missing: not used here, because a missing gate report gives `gate_verdict_of` `None`, so `gate_ended` is false (code read `driver.rs:589-598`); checked by a probe in round 01 (waiting gate with no report, extra held back), code path not changed.
- files unreadable, not made by the tool, empty: not used here, because the report is read by the old, unchanged `gate_verdict_of`; every verdict other than `no findings` and `changes needed` counts as not ended (code read).
- a tool failing in the middle of a change: not used here, because the change only reads files and session state; it writes nothing.
- parallel work: checked by a probe (6 test runs at a time under CPU load, each with its own repository). Other issues changing main: not used here, because the check is per issue and reads only that issue's round files and sessions.
- the repository (submodules, nested checkouts, renames, long histories): not used here, because the change has no git operation.
- the system (other OS, git version, long paths, letter case): not used here, because the change adds no path, OS or git call.
- a run started again or stopped in the middle: checked by a probe (a test added only in a copy of the worktree, run 3 times): gate and extra in the profile, `CRUISE_GATE_SLEEP_AFTER=3`, `navigate cruise stop` right after `Step: gate B1, agent codex, round 01, started`. The stop printed `Stopped: B1 (gate, round 01, session ended)`; the new `navigate cruise B1` started `audit-2` only then, with the gate report `no findings`; then lead `accepted`, closer `closed`; no `already has the audit report` in any run.

Mutants (in a copy at `/config/workspace/Billet/tmp/b285-r3/mut`, own target dir; not deleted: the removal was refused by a safety check, `tmp/` is ignored by git):

- M1, extras wait for the gate session (`!self.gate_busy(...)` in `gate_ended` made `true`): `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings` failed 3 of 3 at `tests/cli.rs:69019`. Caught.
- M2, `changes needed` part of the shared check removed: caught (above).
- M3, no gate works as before (`gate_ended` returns false with no gate in the table): `loop_engine_extra_auditors_run_at_the_same_time` failed 3 of 3 at `tests/cli.rs:69171`; `loop_cruise_audit_option_takes_one_extra_auditor` failed 3 of 3 at `tests/cli.rs:14219`. Caught.
- M5, `start_due_extras` uses `gate_ended`: caught by the new test (above).
- M6, the lead step drops `extras_may_start` (`driver.rs:1616`): `loop_work_extra_auditor_never_starts_after_the_gate_changes_needed_with_no_decision` failed 3 of 3 at `tests/cli.rs:69091`; the new cruise test failed 3 of 3 at `tests/cli.rs:69066`. Caught.
- Points with no mutant: the README gates (not behavior).

## Not verified

- A gate started outside the run (by hand) while cruise runs other sessions of the issue: only read in code (round 02); a probe with an external gate session and a running engine session would confirm.

# Handoff: B285, round 02

## Summary

Extra auditors wait while the gate session of the round still runs, also when the gate report has a verdict. After a gate `changes needed` they do not start, also with no decision.md. One shared check serves `start_due_extras` and the lead step.

## Changes

- `src/loop/engine/driver.rs`: `gate_busy` (gate session of this round not ended), `gate_ended` (no gate, or verdict and not busy), `extras_may_start` (`gate_ended` and verdict not `changes needed`). `start_due_extras` and the lead step use `extras_may_start`. The lead step waits (starts nothing) while the gate is busy; with `changes needed` and no decision it starts the lead with no extra auditor.
- `tests/cli.rs`: fake gate has `CRUISE_GATE_SLEEP_AFTER` (sleep after the report is written, so the session outlives its verdict). New test `loop_work_extra_auditor_never_starts_after_the_gate_changes_needed_with_no_decision`. The `changes needed` cruise test waits for the gate step and the stop, then `cruise_stop_or_ended`.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 | `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings`: 30 of 30 runs alone; 30 of 30 runs of all 6 `extra_auditor_` tests under 8 busy-loop processes. Cause of the earlier failure: not a stale build. The report had a verdict while the gate session still ran, and the old check read only the report. |
| D1 mutant | Remove `!self.gate_busy` from `gate_ended`: the cruise test fails (`sessions failed or started again: 0`). With the earlier fake (sleep before the report) it did not fail, so the sleep moved after the report. |
| D2 | `loop_work_extra_auditor_never_starts_after_the_gate_changes_needed_with_no_decision`: gate `changes needed, no decision`, no `audit-2` line in round 01, lead started. Mutant: remove the `changes needed` part of `extras_may_start`: this test fails. |
| D3 | `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` ends at the stop; the group of 6 tests takes about 8 s. |
| Navigator question | Gate waiting for a limit or peak hours has no report and no session: `gate_ended` is false, so extras are held (same check). |

## Contract notes

none

## Checks run

- `cargo fmt`; `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test`: all pass (cli 1022 passed, 1 ignored).

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b285
Branch: b285-start-the-extra-auditors-only-after-the-gate-auditor-has-ended
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff b1904d0fbcac untracked e69de29bb2d1

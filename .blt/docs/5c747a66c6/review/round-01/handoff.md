# Handoff: B285, round 01

## Summary

`start_due_extras` starts nothing while the gate has not ended, and nothing after the gate says `changes needed`. The gate check is one function, used by `start_due_extras` and by the lead step.

## Changes

- `src/loop/engine/driver.rs`: new `Driver::gate_ended` (no gate in the table, or a gate verdict `no findings` or `changes needed`). The lead step uses it instead of its own check. `start_due_extras` returns when the gate has not ended or the verdict is `changes needed`.
- `tests/cli.rs`: fake gate sleeps `CRUISE_GATE_SLEEP` seconds; helper `gate_extra_setup`; three new tests.

## Evidence

| Item | Evidence |
| --- | --- |
| Extra starts only after gate `no findings` (cruise) | `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings`: the line `audit-2 ... started` comes after `gate ... no findings`. |
| Extra never starts after `changes needed` (cruise) | `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed`: no `audit-2 ... round 01` line, no `already has the audit report`. |
| Same in `work` | `loop_work_extra_auditor_starts_only_after_the_gate_has_no_findings`: round 01 has no audit-2; round 02 audit-2 starts after gate. |
| Tests fail without the fix | Fix reverted with `git apply -R`; `cargo test --test cli -- loop_cruise_extra_auditor loop_work_extra_auditor_starts`: the two cruise tests FAILED (panics at the order and the no-audit-2 assertions), with the fix 3 passed. The `work` test passes without the fix too: `work` does not use `start_due_extras`; it stays as a guard. |
| No gate works as before | `loop_engine_extra_auditors_run_at_the_same_time` and the extra auditor peak-hours tests pass (full suite). |

## Contract notes

None.

## Checks run

`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass (cli 1021 passed, 1 ignored).
One run of the new cruise test failed after I had changed the fix back and forth with `git apply -R`; it passed in the next runs and in the full suite. I think the cause was a stale build (see `blt recall stale-build`), not proved.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b285
Branch: b285-start-the-extra-auditors-only-after-the-gate-auditor-has-ended
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 775200ffe311 untracked e69de29bb2d1

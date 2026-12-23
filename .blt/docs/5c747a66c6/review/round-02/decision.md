# Decision: B285, round 02

## Verdict

changes needed

## Changes

### D1 (P2) A cruise test guards the `changes needed` rule while the lead runs

- Change: add a cruise test with a gate `changes needed` and no decision (`CRUISE_GATE_NO_DECISION=1`) and a lead that runs some seconds (for example `CRUISE_SLEEP=lead:4`). It shows `Step: gate ..., round 01, changes needed, no decision`, the lead started, and no `audit-2` line in round 01. No product code change is needed: a probe shows the code is right today. From lead-1.
- Where: `tests/cli.rs`, next to `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed`.
- Done when: the new test passes 30 of 30 runs; it fails with mutant M5 (`start_due_extras` calls `gate_ended` in place of `extras_may_start`, `src/loop/engine/driver.rs:622`) and with mutant M2 (`extras_may_start` returns `gate_ended` only); the handoff shows both mutant runs. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract point changed. D1 is within the description: "Done when" asks for a cruise test that shows the extra auditor never starts after `changes needed` and fails without the fix.

## Sources

- `.blt/docs/5c747a66c6/review/round-02/audit-lead.md` (lead-1). No other auditor reports in this round (`blt-loop status B285`).
- Round 01 decision D1-D3: all done (checked in the audit, under "Verified claims").
- Navigator note of 2026-12-23 08:21:15 UTC: both questions answered in the audit, under "Verified claims".

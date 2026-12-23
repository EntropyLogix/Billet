# Decision: B285, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Extra auditors wait until the gate session has ended

- Change: `start_due_extras` starts nothing while the gate session of this round still runs, also when the gate report already has a verdict. From lead-1.
- Where: `src/loop/engine/driver.rs` (`gate_ended`, `start_due_extras`, about lines 584-614).
- Done when: `loop_cruise_extra_auditor_starts_only_after_the_gate_has_no_findings` passes 30 of 30 runs alone and 30 of 30 under CPU load (it fails 13 of 30 now); the handoff gives the counts. The handoff no longer says the failure was a stale build.

### D2 (P2) The `changes needed` rule is in the one shared check and has a test

- Change: the one check used by `start_due_extras` and by the lead step also holds the extra auditors back after a gate `changes needed` in this round, also when there is no `decision.md` (gate step `changes needed, no decision`); the lead then works with no extra auditor in that round. From lead-2 and lead-3.
- Where: `src/loop/engine/driver.rs` (`gate_ended` or its replacement, `start_due_extras`, lead step about lines 1589-1611); `tests/cli.rs`.
- Done when: a test with a gate `changes needed` and an extra auditor (for example with `CRUISE_GATE_NO_DECISION=1` in `work`) shows no `audit-2` line in round 01; the test fails when the `changes needed` part of the shared check is removed (the handoff shows this mutant run).

### D3 (P3) The `changes needed` cruise test ends in seconds

- Change: `loop_cruise_extra_auditor_never_starts_after_the_gate_changes_needed` waits for the `changes needed` stop, not for `Next: none`, then checks and ends the run. From lead-4.
- Where: `tests/cli.rs`, that test.
- Done when: the test takes a few seconds, not 120 s, and keeps its assertions.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract point changed. D1-D3 are within the description: the title and "Done when" say the extra auditor starts only after the gate has ended, and never after `changes needed`.

## Sources

- `.blt/docs/5c747a66c6/review/round-01/audit-lead.md` (lead-1 to lead-4). No other auditor reports in this round (`blt-loop status B285`).
- Navigator note of 2026-12-23 08:21:15 UTC: both questions answered in the audit, under "Verified claims".

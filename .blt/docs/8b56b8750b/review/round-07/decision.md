# Decision: B186, round 07

## Verdict

accepted

## Changes

### D1 (P2) Keep no place and show the peak wait for a preparation role

- Change: preparation peak markers for designer, architect and contract-audit remain needed while the role is next under `NextStep::Dev`. The waiting issue shows `waits until <time> (<agent>)`, takes no parallel place, and lets another issue start.
- Where: `src/loop/engine.rs:217-260`, `src/loop/engine/driver.rs:1849`, and the three preparation-wait tests in `tests/cli.rs`.
- Proof: all three tests pass in the peak-hours test run. Reverting the preparation arms makes the table and second-issue assertions fail, as recorded in the handoff.

### D2 (P2) Start the waiting issue after the holder closes

- Change: the peak-wait test checks that the holder close event precedes the waiting issue lead start.
- Where: `tests/cli.rs:14647` in `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`.
- Proof: the test passes. The round-05 behavior mutant fails this close-before-start assertion.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No findings remain. |

## Decided by the person

No contract or scope point needs a decision. Advice is to keep D1 and D2 and leave the contract unchanged. No answer was collected in this session.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-07/handoff.md`
- `.blt/docs/8b56b8750b/review/round-07/audit-2.md`
- `.blt/docs/8b56b8750b/review/round-06/decision.md`

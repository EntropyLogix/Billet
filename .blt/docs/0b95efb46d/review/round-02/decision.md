# Decision: B228, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Finish a cruise once (lead-1)

- Change: make the final read, end signal and cleanup belong to the same cruise and handle that end once. A reader of an old run must not delete the state of a new run.
- Where: `src/loop/cruise.rs:386-414,445-450`; check the issue wait cleanup at `src/loop/engine.rs:1742-1754`.
- Done when: in probes with two readers of one ended cruise, only one reader signals for that end. If a new cruise starts while a reader of the old run is still active, its state remains in place.

### D2 (P1) Give one stop signal when the same call starts a new cruise (lead-2)

- Change: count new stops across all output from one `navigate cruise` call, including an old run's end read and the first wait of the new run. Keep the end signal separate.
- Where: `src/loop/cruise.rs:386-388,409-414,445-450,708-716`.
- Done when: a call that prints an unread stop from the old run, the old end, and a new stop from the new run gives two bells, one for stops and one for the end.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings need changes. |

## Decided by the person

Nothing. No answer is needed. Keep all four contract points and the limits on scope. The fixes for round 01 D1 to D5 pass their stated checks; the two findings are other cases of contract point 1.

## Sources

- `.blt/docs/0b95efb46d/review/round-02/audit-lead.md` was the only audit report. Both findings are taken.
- `.blt/docs/0b95efb46d/review/round-02/handoff.md`
- `.blt/docs/0b95efb46d/review/round-01/decision.md`

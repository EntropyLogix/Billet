# Decision: B228, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep live event reads with the issue's own cruise (lead-1)

- Change: Check the issue wait's run ID under the shared end lock when it takes live events, not just at the start of a wait loop. Hold that lock through the event read and offset write on both live paths. Do not hold it over a wait or a test pause. If the old run is gone or has changed, do not take or signal events from the new run. Keep the check when taking the end and keep the fallback for an older issue state with no saved ID.
- Where: `src/loop/engine.rs:1830-1859,1892-1898`; keep `take_cruise_end` at `src/loop/engine.rs:1126-1133`.
- Done when: Pause `session wait B1` just before it takes live events, finish and read its cruise in another call, then start a new cruise with a B3 stop. Resume the old wait. It prints `Next: none`, gives no bell and does not advance its offset using the new events. The new cruise stays available to its own reader. The tests for an already replaced run and both old end readers still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2 | Proposal only. The added issue saves the right ID in the probe. The mutant shows a test gap, not a fault in the real add path. The navigator asked for rework only if D1 is not fixed or the fix breaks something that worked. |

## Decided by the person

No new decision is needed. Keep all four contract points as written. This is the rest of round 04 D1: an old issue wait must not take output from another cruise. No contract text or scope changes.

## Sources

- `.blt/docs/0b95efb46d/review/round-05/audit-lead.md` is the only audit report. Lead-1 needs a change; lead-2 is a proposal.
- `.blt/docs/0b95efb46d/review/round-05/handoff.md`
- `.blt/docs/0b95efb46d/review/round-04/decision.md`
- `.blt/docs/0b95efb46d/feedback-4.md`

# Decision: B228, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep an issue wait with its own cruise (lead-1)

- Change: Use the ID of the cruise that the issue joined in `session wait`, not the ID of any cruise in the project. Keep the run ID check under the shared end lock. If the issue's cruise is gone or has changed, do not take output or the end from another run.
- Where: `src/loop/engine.rs:1796-1824,1858-1870`; set the issue's run ID when its cruise state is made in `src/loop/cruise.rs:188-195`, for both starting and adding to a run.
- Done when: Start and stop a cruise for B1 and read its end. Start and stop a new cruise for B2. Assert that `session wait B1` prints no B2 stop or end, gives no bell and leaves the new end in place. Assert that `navigate cruise` then prints the B2 end, rings once and removes that run. Keep both reader kinds passing the test that pauses an old reader before the end lock.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2 | Proposal only. The lost report needs a missing or unreadable events file; it does not block this round under the navigator's rule for round 04. |
| lead-3 | Proposal only. The code flushes output before it writes the offset. The test gap is on a forced write failure, not a fault in normal use. |

## Decided by the person

No new decision is needed. Keep point 1 and fix the normal-use case in lead-1. Keep the setting and default in point 2, wrong-value handling in point 3, and the configurator and README in point 4. No contract text or scope changes. The navigator asked for changes only for a contract fault in normal use; the other findings stay as proposals in this report.

## Sources

- `.blt/docs/0b95efb46d/review/round-04/audit-lead.md` is the only audit report. Lead-1 needs a change; lead-2 and lead-3 are not required in this round.
- `.blt/docs/0b95efb46d/review/round-04/handoff.md`
- `.blt/docs/0b95efb46d/review/round-03/decision.md`
- `.blt/docs/0b95efb46d/feedback-3.md`

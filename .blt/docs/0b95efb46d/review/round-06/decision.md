# Decision: B228, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep driver start with the caller's cruise (lead-1)

- Change: Pass the caller's run ID to the driver start on the cruise attach, start, stop and issue wait paths. Use the shared end lock and ID check for driver file access; the driver lock alone can outlive its run. Do not hold the end lock during a wait. If the caller's run has gone or changed, leave the driver files alone and use the `Next: none` path without a signal.
- Where: `src/loop/cruise.rs:609,793,993-999`; `src/loop/engine.rs:1450-1475,1503-1509,1953-1955`.
- Done when: Pause an old call before it starts the driver, read that run's end and start another run without a driver. The old call must not start the new driver or create or change its files. It prints `Next: none` and gives no signal. A wait for the right run still starts a missing driver. Keep the tests for old live and end reads.

### D2 (P1) Keep both stop removals in the queue (lead-2)

- Change: Within the run ID check, hold the shared queue lock from the read through the write of the final stop queue update. Do not drop and take it again between the two.
- Where: `src/loop/cruise.rs:969-977`; the other stop uses the same queue lock at `src/loop/engine.rs:1671-1684`.
- Done when: When `navigate cruise stop B1` overlaps `session stop B2` in a run with B1, B2 and B3, both stops succeed and the queue has only B3. The overlap test covers a second stop reaching the queue after the first starts its final queue update.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 | Proposal only. This is the same forced read failure as round 04 lead-2, not a fault made by round 06. |

## Decided by the person

No new decision is needed. Keep all four contract points as written. D1 closes the rest of the old run file fault in `feedback-5.md`. D2 keeps a queue update that worked before this round. No change to the setting, the texts or the configurator.

## Sources

- `.blt/docs/0b95efb46d/review/round-06/audit-lead.md` is the only audit report. Lead-1 and lead-2 need changes; lead-3 is a proposal.
- `.blt/docs/0b95efb46d/review/round-06/handoff.md`
- `.blt/docs/0b95efb46d/review/round-05/decision.md`
- `.blt/docs/0b95efb46d/feedback-5.md`

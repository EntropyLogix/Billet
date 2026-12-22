# Decision: B251, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep rework as the winning answer after cruise takes it

- Change: For a `changes needed` stop in an active cruise, refuse accept for that round both while `rework` is queued and after cruise takes that answer. Keep the refusal in effect until the next review round is submitted or that cruise ends. Leave the decision, claim and run state unchanged on refusal. Do not block direct accept outside an active run based on an old cruise answer.
- Where: `src/loop/accept.rs:826-875`, `src/loop/engine/driver.rs:660-681,718-728`
- Done when: In a test cruise, answer `rework` and pause the next dev before it edits code or submits, with no queued answer left. Accept on the old round exits 2 without changing its decision or the issue. On release, rework submits round 02 and cruise uses that round. Keep round-02 D1 coverage for queued `rework` and `stop`, both callers, old answers after accept, and answers for other stops.

### D2 (P1) Refuse acceptance before the first new review after reopen

- Change: Treat a round from before the latest reopen as history, not a round that accept can take. If the reopened issue has no new review round, give the no-review-round refusal and make no writes.
- Where: `src/loop/accept.rs:826-838`, `src/loop/issue.rs:329-340`
- Done when: A test closes an issue with a `changes needed` round, reopens it, and claims it without submitting a new round. Accept exits 2 with the no-review-round refusal and leaves the old decision and current claim unchanged. Keep the never-reviewed refusal and direct acceptance of a current round.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings are faults in normal use within the contract. |

## Decided by the person

No new contract text or scope change. The navigator's round-03 note says to request changes only for faults in normal use that break the contract. Keep the existing authority for the person or navigator, the three choices on fresh and old stops, and the reason and changes not done in the same decision. Keep direct accept for the last current `changes needed` round, the no-round refusal, the move from the dev claim to the closer, and the full test gates.

## Sources

Only `audit-lead.md` was used; no other reports were present or in progress. `lead-1` goes to D1; `lead-2` goes to D2. The old stop format from round-02 D2 passes. All test gates pass, but they do not cover these two cases.

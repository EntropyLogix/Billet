# Decision: B228, round 07

## Verdict

accepted

## Changes

None. Round 06 D1 and D2 are done.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 | Proposal only. This is the same forced read fault as round 06 lead-3, not a fault made by round 07. |
| lead-2 | Proposal only. This needs two starts that both find no run, not an old caller trying to start a driver after its run ends. The fresh start race is already in the merge base. |

## Decided by the person

No new decision was needed. Keep all four contract points as written. `feedback-6.md` limits rework to D1, D2 or a fault made by this round. Start `blt-loop close B228`.

## Sources

- `.blt/docs/0b95efb46d/review/round-07/audit-lead.md` is the only audit report.
- `.blt/docs/0b95efb46d/review/round-07/handoff.md`
- `.blt/docs/0b95efb46d/review/round-06/decision.md`
- `.blt/docs/0b95efb46d/feedback-6.md`

# Decision: B164, round 06

## Verdict

accepted

## Changes

None. Round 05 D1 and D2 are done. The lead report records the non-root `PATH` run and the probe with a directory named `git`. All four `Done when` points passed.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 04 D1 and D2 | The person left a hanging `ps` and a child that leaves its group and clears its tag out of scope. |
| Round 04 D3, limit on the direct `git --version` check | The person kept only the change to Git lookup. |

## Decided by the person

The navigator note sets the scope. No new decision or change to the contract is needed.

## Sources

- `blt show B164` (contract and navigator note, hash `b0c2c427e07b888d`).
- Round 05 `decision.md` and round 06 `handoff.md`.
- Round 06 `audit-lead.md`. `blt-loop status B164` showed no other reports for this round.

# Decision: B115, round 04

## Verdict

accepted

## Changes

None. Round 03 D1, D2 and D3 are done (see `audit-lead.md`, round 04, "Verified claims"). The person's decision of round 03 (no D4) holds.

## Rejected points

None.

## Decided by the person

- Earlier in this session: no extra auditor in round 04. Cases of the same kind that need a shim (a tool failing right after a read or write) are not findings for this round; they go to B129 as notes. Three notes were added to B129: a failed `sort`/`tail` in the thread count, files left when `rm` fails and the name message when `grep` fails, and no test for the `topic` drop when the index write fails.

## Sources

- `blt show B115`
- `handoff.md`, round 04
- `decision.md`, round 03
- `audit-lead.md`, round 04

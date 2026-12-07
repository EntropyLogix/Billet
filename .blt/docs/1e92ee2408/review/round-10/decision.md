# Decision: B112, round 10

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 09 D1 (hidden submodule changes) | Replaced by the person's decision of today: submodules are out of scope. With a gitlink the closer refuses as before (main checkout) or runs the gates again (branch mode). The code does this, and the tests and mutants M1 and M2 show it. |
| Probe C: with a submodule, the older path ("accepted change, not yet committed") goes on after main moved | Not the new path. Before B112 it went on in the same way with no gate check; now it also runs the gate check. The closer runs the gates again when files outside `.blt` changed. |

## Decided by the person

The person changed the contract before this round (navigator note,
2026-12-07 13:08:21 UTC): the point "Submodules are out of scope ..."
in `## Change` and the submodule test point in `## Done when`. This
replaces D1 of round 09. The person also said: judge round 10 against
the contract only; a doubtful case where the closer refuses or runs the
gates again is not a finding; with no such finding, the verdict is
accepted. No other contract point changed in this session.

## Sources

`blt show B112` (Version `d4d95a0aca4d179e`), round 10 `handoff.md`,
round 09 `decision.md`, round 10 `audit-lead.md`. No other auditor
reports.

# Decision: B260, round 01

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant "journal kept after rollback" not caught by the two new tests (audit-lead.md, Verified claims) | Not a finding: 18 existing `loop_navigator` tests catch it, so the contract point "removes the journal" is tested. |
| Foreign file put into DIR itself after a kill: next `shared DIR` exits 2 (audit-lead.md, files case) | Not a finding: the undo works (dir and file kept, journal removed); exit 2 is the old refusal for a dir with a file not made by blt-loop, the same with no kill. Done when names a file in a dir the run made above DIR, and both named cases pass. |

## Decided by the person

None. Contract points, with advice (no change advised):
- Undo keeps a non-empty dir and removes the journal: done (`batch.rs:2047-2058`, test `tests/cli.rs:79237`, mutants caught).
- A run that holds the loop file lock and writes the loop file removes old `.loop.json.tmp.<pid>` files: done (`navigate.rs:48-65`, `1694`, `1905-1907`, test `tests/cli.rs:79346`, mutants caught).
- Done when, test 1 (config tree with `talk` from another project, new dir outside it): done.
- Done when, test 2 (`talk` killed before the rename): done.
- All README gates pass: done (run by the lead, exit 0).

No contract point changed.

## Sources

- `.blt/docs/85e5fc351b/review/round-01/handoff.md`
- `.blt/docs/85e5fc351b/review/round-01/audit-lead.md` (the only report; no other auditors in this round)

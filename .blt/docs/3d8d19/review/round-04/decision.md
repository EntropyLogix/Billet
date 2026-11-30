# Decision: B29, round 04

## Verdict

accepted

## Changes

None. Round-03 D1 is done: the branch `b29-readme-structure` in
`/config/workspace/Billet-b29` sits on current `main` (`4dc2171`), main's
shell completion, `status ID ROUND` and verdict rules and B28's language
sentence are in the new structure as decided, and all four gates pass.
The work is still uncommitted; committing and integrating it (`git rebase
main`, `git merge --ff-only`) is for the person to ask for.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M7 (the `status ID ROUND` sentence deleted from "The loop" passes) | The person's round-02 decision on lead-3: the `flow` test stays as it is. |
| Mutant M9 (`## Quick start` moved after the reference sections passes) | The person's round-01 decision: no tests for README structure; the order was checked by reading. |

## Decided by the person

No new decisions in this round.

## Sources

- `.blt/docs/3d8d19/review/round-04/audit-lead.md` (no findings; mutants
  M1-M10).
- `.blt/docs/3d8d19/review/round-03/decision.md` (D1, checked item by item).
- No other auditor reports existed in round 04.

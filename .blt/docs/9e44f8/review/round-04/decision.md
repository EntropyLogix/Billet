# Decision: B87, round 04

## Verdict

changes needed

## Changes

### D1 (P2) The tall figure of the site gives the contract audit limit as 3 by default (2-1)

- Change: the label of the contract audit loop in the tall figure (`<svg class="loop-tall">`) says that the contract audit limit is 3 by default, with the same meaning as the wide figure (`3 audits by default`) and the review round label next to it (`another round,` / `3 by default`). Write it in Basic English (contract 5).
- Where: `site/index.html:162-164` (`up to 3` / `contract` / `audits`).
- Done when: `grep -n -i -E "up to 3|>contract<" site/index.html` in the worktree gives no lines; `git ls-files | grep -v '^.blt/' | xargs grep -n -i -E "up to 3|3 contract" | grep -v tests/cli.rs` gives no lines; the gates of AGENTS.md pass. Text point; no mutant.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2 "Not verified": look of the labels in a browser | Not a finding; nothing reproduced. No change. |

## Decided by the person

No contract point changed in this round. D1 follows contract 4 as written.

## Sources

- `.blt/docs/9e44f8/review/round-04/handoff.md`
- `.blt/docs/9e44f8/review/round-04/audit-2.md`: 2-1 accepted (D1)
- `.blt/docs/9e44f8/review/round-04/audit-lead.md`: no new findings; 2-1 reproduced; gates pass

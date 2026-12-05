# Decision: B87, round 03

## Verdict

changes needed

## Changes

### D1 (P3) The site gives the contract audit limit as 3 by default (2-1)

- Change: `site/index.html` says that the contract audit limit is 3 by default, the same as the review round limit, not a fixed "up to 3 contract audits". Change the figcaption and the label in the figure. Write it in Basic English (contract 5).
- Where: `site/index.html:63` (figcaption: "Contract audit returns to Designer or Architect for up to 3 contract audits. Lead returns to Developer for another round, 3 by default.") and `site/index.html:114` (`up to 3 contract audits`).
- Done when: `git ls-files | grep -v '^.blt/' | xargs grep -n -i "3 contract"` in the worktree gives only lines in `tests/cli.rs`; the two site texts say "3 by default" (or the same meaning) for contract audits; the gates of AGENTS.md pass. Text point; no mutant.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2 "Not verified": a new `work ID` without `--rounds` after a run with `--rounds 5` shows `contract audits: 4 of 3` | Follows contract 1 (the limit is the run's) and 2. No change. |

## Decided by the person

Contract point 4 changed (answer `1` in `.blt/docs/9e44f8/questions/09-lead.md`). New text:

"4. Update `loop/README.md`, `loop/roles/supervisor.md`, the configurator role, the `work` help and `site/index.html`: the text "Contract audits do not count toward `--rounds`" changes to say that `--rounds` limits each loop on its own, and the site gives the contract audit limit as 3 by default, the same as the review round limit."

Registry updated with `blt update B87 --body -`; note by `lead` added.

## Sources

- `.blt/docs/9e44f8/review/round-03/handoff.md`
- `.blt/docs/9e44f8/review/round-03/audit-2.md`: 2-1 accepted (D1, after the person's answer); "Not verified" second point rejected (see above)
- `.blt/docs/9e44f8/review/round-03/audit-lead.md`: no new findings; D1–D3 of round 02 done, 4 of 4 mutants killed
- `.blt/docs/9e44f8/questions/09-lead.md`: the person's answer `1`

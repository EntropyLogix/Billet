# Archive: B190

## Work

One Rust loop engine now drives both `blt-loop work ID` and `blt-loop navigate cruise ID...` as a background process. Both modes share the same step code, `Stop:` blocks, `blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`, usage-limit fallback, fingerprint checks, round limits, restart from issue state, and close step. Cruise runs up to N issues at once (`--parallel` and profile key). Closes take one project close lock, including close by hand. A stop is matched by its own mark, and the engine and stop commands re-read issue state under one issue lock before acting. Both cruise wait paths (`navigate cruise` and `session wait`) wait for the run end when they see the last close. README and role docs describe the one engine and two modes.

## Decisions

- In `work`, `changes needed` is not a stop; rework starts at once, and only the round limit stops and asks the person. Reason: today `work` does not ask here (2026-12-17).
- `auditors` stop runs at every step except close, including at the preparation step for a full note with no auditors (design decision 10). Reason: the engine must know which auditors to run in every round.
- In round 01, finding 2-16 is text only in design T5 for the designer; no code change and dev starts at once for the other points. Reason: the contract and code did not need to change.

## Rejected points

- Round 07 report 2 verdict `accepted`: it did not run the full round; the lead found lead-1 to lead-6.
- Round 08 mutant M6 (queue text as issue ID): not reachable because every queue writer stores `issue.id`.
- `work ID` and `navigate cruise ID` at the same time (rounds 09 to 11): not reproduced; no change without proof.
- Time out while the run end is due (round 11): not reproduced; the next call prints the end lines and `Next: none`.

## Commits

b27555102fc8c0a8620c92c67083302137a5c5cc Use one loop engine for work and cruise

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/architecture.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/contract-audit-prev.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/contract-audit.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/design.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-01/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-04/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-05/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-05/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-05/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-06/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-06/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-06/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-07/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-07/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-07/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-07/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-08/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-08/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-08/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-09/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-09/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-09/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-10/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-10/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-10/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-11/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-11/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-11/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-12/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-12/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4d57c11e32/review/round-12/handoff.md'

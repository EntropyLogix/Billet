# Archive: B197

## Work

Added the pre-audit gate auditor (`blt-loop audit ID --gate`) and `loop/roles/gate.md`:
- The gate runs as the first audit of a round with common, auditing, and gate role texts (no lead text).
- Gate verdicts are `changes needed` or `no findings`. On `changes needed` with a decision, it sends the issue to rework with no lead audit. On `no findings` or `changes needed` with no decision, `Next:` names the lead, which reads the gate report.
- `accepted` and `accepted with notes` gate reports are refused across status, lead/extra audits, accept, close, and work/cruise engine runs (with a repair `Next:` naming `audit ID --gate`). Status checks an accepted gate report only for the current round while the issue is in `review`.
- Added the optional `gate` profile role key for work and cruise; when set, each round starts with the gate (including after lead `changes needed`). Added `session one/start ID audit --gate` and `gate` role forms, stats records under role `gate`, and `gate` in role lists, usage, invoke texts, config docs, and READMEs.

## Decisions

None.

## Rejected points

- Round 01 `lead-3` (P3): read-only or directory report path. Rejected because it is existing shared behavior of the `create` helper used by lead and extra auditors, not introduced by B197 and out of scope.

## Commits

d8f46b03856c3207bad6b2859d68e95e38918f78 Add the pre-audit gate auditor

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-04/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-04/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/11a9f1496a/review/round-04/handoff.md'

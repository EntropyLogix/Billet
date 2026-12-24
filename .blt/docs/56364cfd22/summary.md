# Archive: B272

## Work

`navigate cruise --wait` waits with no 9 minute limit and returns only for a reason: stop, closed issue, end, usage limit change, wait for reset or peak hours, or a channel message. Line 1 is `Reason: ...`. `--wake MINUTES|off` (default 50) returns with one line. Steps print once, in order.

## Decisions

- Approved the conflict fix in two snapshots: keep both sides.
- Run the full gate again after a flaky test (B278); close only on a full green run.

## Rejected points

- Test for `--wake N` minutes, and repeat print at a new run: P4, proposals.

## Commits

85d39a5 Let cruise wait in the background until there is a reason to return
(closing commit e5f6f50)

## Full documents

git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/questions/01-closer.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-01/audit-gate.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-03/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-03/conflict-fix.diff'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-03/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/review/round-03/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/56364cfd22/sessions.jsonl'

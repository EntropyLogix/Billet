# Archive: B278

## Work

Four loop tests that failed under load were fixed in tests only. Test 1 waits for every expected `Stop:` line. Test 2 accepts a run that ended by itself. Test 3 waits for the full `Step: closer` line. `engine_start_saved` is true only when the last write of the start is in the file. The helper `cruise_stop_or_ended` is used only where the run can end by itself; elsewhere the strict stop stays.

## Decisions

None. No contract point changed.

## Rejected points

None.

## Commits

0a558de Fix four loop tests that fail under load

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/9f681c4fc4/sessions.jsonl'

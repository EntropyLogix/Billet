# Archive: B279

## Work

Cruise tests no longer depend on a fast machine. Ten cruise tests and `held_run` wait for the step with `cruise_wait_until` and not for a short `BLT_LOOP_WAIT`. The session-limit test uses a gate. Round 02: the broken-pipe test closes the reader before spawn. Product code is not changed.

## Decisions

Navigator (for the person): test 2 stays as it is, since no cause was found and it passed 30 of 30 under load. The broken-pipe test is fixed in this issue, since it is the same fault.

## Rejected points

- Test 2 (`loop_cruise_retries_other_roles_over_own_in_progress_reports`) not changed: stressed and forced-delay runs pass.
- Product code change: not needed.

## Commits

208ffc4 Do not let cruise tests depend on a fast machine

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/086c625ea5/sessions.jsonl'

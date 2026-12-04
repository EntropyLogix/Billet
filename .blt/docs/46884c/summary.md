# Archive: B73

## Work

The contract audit has three verdicts: `changes needed` (at least one P1 or P2), `accepted with notes` (only P3; work goes on to the developer), and `no findings`. P3 findings are not lost: the `dev` header lists them as `Contract notes:`, the handoff answers each with `done` or `not done` and a reason, and the lead makes a finding for each one missing or not done with no good reason. After `changes needed`, the next audit checks only the fixes and the changed text; a new finding in text that did not change must be P1. In `work`, at most 3 contract audits; after the third `changes needed` the supervisor asks the person, and `session start` refuses a fourth audit without that answer. `audit ID` and `session one` are not limited. The architect writes what people and other code see, and leaves the how to the developer.

## Decisions

- The limit is only for `work`: when the person starts an audit, the person decides.
- P3 findings go to the developer as contract notes, so they are checked, not dropped.

## Rejected points

None.

## Commits

2fa0cad Let the contract audit end

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/46884c/review/round-02/handoff.md'

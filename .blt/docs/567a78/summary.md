# Archive: B62

## Work

blt-loop appends session lines to `sessions.jsonl` with no lock, in place of a lock that was broken after 100 tries and a rewrite of the whole file. `status` uses the last line of a session for its agent, model and effort. A test checks the last-line rule.

## Decisions

- Lines longer than one atomic write under parallel appends, and `session stop` during a write: no change and no new issue, because real lines are about 300 bytes and the old code had the same last-writer result.

## Rejected points

None.

## Commits

6c381b3 Record blt-loop sessions without a lock that can break

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-01/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/567a78/sessions.jsonl'

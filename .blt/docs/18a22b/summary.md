# Archive: B63

## Work

`blt claim` and `blt dep` read the registry once, from one `check::scan` snapshot, in place of two reads. Output does not change, with one small exception below.

## Decisions

- `dep add` with two or more broken issue files names the broken file with the lowest path, not the first in `read_dir` order. The person accepted this change on the error path; the exit code and message stay.

## Rejected points

None.

## Commits

e29c25b Read the registry once in blt claim

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/18a22b/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/18a22b/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/18a22b/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/18a22b/sessions.jsonl'

# Archive: B67

## Work

`blt-loop work` can run role sessions in Antigravity (`agy`). The loop file accepts `"agent": "agy"`; for `agy` only, `"effort": ""` means no `--effort`. `launch` runs `agy --output-format stream-json --dangerously-skip-permissions [--model M] [--effort E] --add-dir DIR... -p TEXT`. blt-loop saves the `conversation_id` from the log, and `session answer` resumes with `--conversation ID`. `work` checks that `agy` is on PATH and that the skill is in one of the two `agy` skill directories. Without a loop file, `ANTIGRAVITY_AGENT=1` makes `agy` the agent of every role. `session probe agy MODEL ""` works. A real run on a test project showed the question, answer and resume loop works.

## Decisions

- Permissions: `--dangerously-skip-permissions`, because `--mode auto` is not on every account and its fallback does nothing. README says that `agy` writes are not limited to the given directories.
- An empty effort is allowed for `agy` only, for Orchestrator models and model names with a level.
- Devin is not part of this issue.

## Rejected points

None.

## Commits

006c099 Run blt-loop role sessions in Antigravity (agy)

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/2fbff2/architecture.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/2fbff2/contract-audit.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/2fbff2/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/2fbff2/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/2fbff2/review/round-01/handoff.md'

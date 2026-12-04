# Archive: B72

## Work

The closer steps after the merge moved into code: `blt-loop close ID --finish --summary TEXT` removes the worktree and the branch, runs `blt close`, and commits the files of the issue with `Close TITLE`; it does only the steps not done. Inside a closer session of `work` or `session one`, the commit comes after the end of the session, so one commit also has the end line of `sessions.jsonl`. `status` shows `Uncommitted:` and `Next: blt-loop close ID --finish` for a closed issue with files left. The supervisor got no new step. The closer roles end with this one command.

## Decisions

- The commit is made by code, not by a model, because a closer once skipped it.
- One registry commit for each close, so the closer session end line goes in the same commit.
- `close ID` on a closed issue stays the archive form; the fallback is `--finish`.

## Rejected points

None.

## Commits

d2a407b Let the supervisor commit the issue files that the closer left

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/architecture.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/contract-audit.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/questions/01-architect.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/questions/07-architect.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/743b65/sessions.jsonl'

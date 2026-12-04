# Archive: B70

## Work

The closer in worktree mode rebases and merges again when `main` moves during the merge, up to 3 times. It runs the gates again only when `main` changed files outside `.blt`, found with the pathspec `':(glob,exclude)**/.blt/**'`, which also leaves out a registry in a subdirectory. README and tests were updated.

## Decisions

- The pathspec in the contract was changed to `':(glob,exclude)**/.blt/**'`, with the person's approval.
- The gate base starts again at the audited base in a new closer session: the gates only run more, which is safe.

## Rejected points

- A count of 3 failed merges by the agent: agent behavior with no script state; the role text is tested.

## Commits

b788f94 Let the closer rebase again when main moves during the merge

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-01/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/892f59/sessions.jsonl'

# Archive: B55

## Work

The MCP `initialize` instructions now carry the full `blt start` text, project memory included, in the same form and order. They also carry the `Registry:` line when `blt start` prints it (with `BLT_DIR` or in a linked worktree). SPEC.md and README.md say this.

## Decisions

- Keep the `Registry:` line in the MCP instructions and document it, because the instructions follow the form and order of `blt start`.
- Accept SPEC.md lines over 80 characters: the repository has no line width rule.

## Rejected points

- `initialize` takes the registry lock and can recover `.blt/.move`: the same as `blt start`.

## Commits

d095f16 Give the project memory in the MCP initialize instructions

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/05900c/review/round-02/handoff.md'

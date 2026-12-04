# Archive: B65

## Work

An agent can start a blt-loop role when the person asks in words. The person's loop file gets an optional `"invoke"`: `off` (default, also when the file has a problem): the agent only gives the command; `here`: the agent takes the role in its own session; `session`: it starts the role in a new session. The person's words ("here", "in a new session") come before the value. `"supervisor"` became optional. New internal forms: `blt-loop invoke` prints the value and the rules (`roles/invoke.md`, `roles/invoke-off.md`); `blt-loop session one ID ROLE [--extra N]` runs one role with the machinery of `work`. `SKILL.md` sends a self-loaded agent to `blt-loop invoke`. A new session never takes a question file number that exists. `blt-loop config`, README files and tests were updated.

## Decisions

- `session one` clears old sessions like `work`, but only when no run of the issue is running.
- `session one ... audit --extra` with no N takes the next free number, as `audit ID --extra`.
- All checks of `session one` run before it makes the run, so a refusal changes nothing.
- `audit` and `close` of a closed issue (the archive forms) always run in the current session.
- A restart after a failed session uses the rule of B57, so B65 waited for B57.
- The reason paragraph in `roles/invoke.md` was removed: the agent does not use it, and README keeps it.

## Rejected points

None.

## Commits

52068ab Let an agent start a blt-loop role when the person asks in words

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/architecture.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/contract-audit.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/4afeb5/review/round-02/handoff.md'

# Archive: B57

## Work

`blt-loop session start ID ROLE` starts a role again in the same round when the last session of that role is not running and ended with a non-zero exit code, for example after a network or API limit error. A running session, a successful one, or one whose process is gone still blocks a new start. An extra auditor's report file stays and the new session works on it. `sessions.jsonl` keeps a line for each session. `roles/supervisor.md` says when to restart and when to ask the person. `loop/README.md` and tests were updated.

## Decisions

None.

## Rejected points

- A test for a `stopped` last session: not reachable, because `session start` needs a running run.
- A session with an open question that ended with an error: the supervisor answers questions before it looks at exit codes.

## Commits

4a918b3 Let blt-loop restart a role session that failed

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/83d66f/sessions.jsonl'

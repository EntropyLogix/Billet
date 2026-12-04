# Archive: B76

## Work

New form `blt-loop config --show` prints the settings that `work` uses and exits 0: loop mode, loop file, `Invoke:` (`off (not set)` when missing), the role rows of each profile in the form of the `work` header, and `Problems:`, also the agent problems that `work` checks. It starts no role and writes nothing. The `config` header shows the same block. Other arguments, also `config ""`, are refused with the usage.

## Decisions

- The output is for people to read; its format is not stable for scripts.
- With no loop file or no profile, one line says that `work` runs every role in the agent of its own session.
- A file with problems shows no profile rows, because `work` refuses it.
- Profiles are shown in file order; the exit code is 0 also when there are problems.

## Rejected points

None.

## Commits

c5c4003 Show the loop settings with config --show

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/design.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/questions/01-designer.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/9baacd/sessions.jsonl'

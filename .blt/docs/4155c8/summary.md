# Archive: B89

## Work

Words start `work` only when the person asks for the whole loop. The rule is in `loop/roles/invoke.md` and in `loop/README.md` ("Roles from words"). `work` starts only for the command `work` (`work B89`) or words such as "run the whole loop" or "run the supervisor". Words such as "take over", "continue" or "do" an issue are not clear, also with the word "work" in them ("take over the work on B89"). Then the agent asks which role or `work`, and recommends the next step from `blt-loop status ID`. Two tests in `tests/cli.rs` assert the new sentences.

## Decisions

- Contract item 1 changed in round 01: the rule names the command `work`, not the word. Reason: "take over the work on B89" has the word "work", and the rule gave two answers.

## Rejected points

None.

## Commits

8b04bb7 Start work from words only when asked for the whole loop
(closing commit: 6e5a6e7 Close Start work from words only when the person asks for the whole loop)

## Full documents

Full documents commit: 6e5a6e7ff4434666bf07b07a629d30c819317e74
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-01/audit-lead.md'
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-01/decision.md'
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-01/handoff.md'
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-02/audit-lead.md'
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-02/decision.md'
git show '6e5a6e7ff4434666bf07b07a629d30c819317e74:.blt/docs/4155c8/review/round-02/handoff.md'

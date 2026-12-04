# Archive: B66

## Work

`blt recall` with no topic prints every fact with its text, in the order of `memory.md`; an empty memory gives one line and exit code 0. `blt recall --json` with no topic gives an array of `{topic,value}` objects (`[]` when empty), and the MCP `recall` tool gives the same. `blt recall TOPIC` did not change. Help, SPEC.md and README.md were updated.

## Decisions

- The JSON and MCP output change goes in a minor release: it shipped in 1.4.0, with a note in the release notes.

## Rejected points

None.

## Commits

5daf3f8 Show all project facts in blt recall without a topic

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/3bf667/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/3bf667/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/3bf667/review/round-01/handoff.md'

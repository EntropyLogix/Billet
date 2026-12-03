# Archive: B52

## Work

The `AGENTS.md` line now says to run `blt start` only when the `blt` workflow is not already in the context, so an agent with the SessionStart hook does not get the same text twice. `blt check` accepts the old and the new line. `blt init` replaces the old line with the new one and changes no other bytes; when both lines are there, it removes each old line with its own line ending. `check`, replacement and removal use one exact rule for what the old and new lines are. README and SPEC now say that the hook outputs `memory.md` too.

## Decisions

- When a file has both lines, `init` removes the old line instead of keeping both.
- The mismatch in how `check` and `init` read a line was fixed in this issue.
- Tests for exact line matching were added in this issue, so each mutant of the matching rule fails.

## Rejected points

None.

## Commits

eb10381 Run blt start only when the workflow is not in context

## Full documents

Full documents commit: 0bcef13bae29e70a3f4623d110d9d805542014c4
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-01/audit-lead.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-01/decision.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-01/handoff.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-02/audit-lead.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-02/decision.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-02/handoff.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-03/audit-lead.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-03/decision.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-03/handoff.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-04/audit-lead.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-04/decision.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/8e6ffc/review/round-04/handoff.md'

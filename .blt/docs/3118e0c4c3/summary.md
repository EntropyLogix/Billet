# Archive: B192

## Work

Added a `sessions` profile key (range 1 to 99, default no limit) that sets the most sessions of one agent that run at the same time in a project. The limit counts `work`, cruise and `blt-loop session start` sessions, including `session one` and resumed answers.

- When an agent is at its limit, the engine picks the next free agent in the role's list. If none is free, the issue waits, prints a `waits for agent` step line, and does not take one of the `--parallel` places.
- Missing or unreadable session `info` or `pid` state does not drop the count below real sessions; `session_active` and `session_running` agree on a missing `pid`.
- An agent skipped only because it was busy stays available in that role and round. After a usage limit, the engine takes another free agent without a usage limit in that round, or waits if it is only busy. `no agent left` happens only when each entry had a usage limit; `answer again` clears the used marks.
- A cruise closer waiting for an agent does not hold the project close lock, and a failed closer start (`Ok(false)`) releases it.
- Updated `blt-loop config --show`, `loop/README.md`, and `tests/cli.rs` (including limit above 1, missing `pid`, round-scoped usage marks, `again` clearing marks, and close lock release).

## Decisions

None. No contract or scope decision was made by the person.

## Rejected points

- Round 02 and round 03 `audit-2.md` verdict `accepted`: confirmed prior fixes, but had no findings and missed busy-agent usage limits, close lock release, and missing tests (lead-1, lead-2).

## Commits

6242e6a Limit sessions of one agent at the same time in a loop run

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-02/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-03/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-04/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3118e0c4c3/review/round-04/handoff.md'

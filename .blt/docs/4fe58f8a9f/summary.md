# Archive: B137

## Work

Added notifications and a waiting list for loops that wait for an answer from the person.

- When `blt-loop session wait` returns a question, it writes a terminal bell (`\x07`) to stderr and sends a desktop notification where the system has one (`src/loop/signal.rs`).
- `blt-loop status` with no ID lists the issues of the current root whose loop is not running and has an unanswered question, sorted by issue number, with the question file path.
- Tests cover the signal on `session wait`, the waiting list, number sort order (`B2` before `B10`), root scope, and a running session with an unanswered question not being listed.

## Decisions

None.

## Rejected points

None.

## Commits

3c204d32acf6972fbcb9c50113d0220b52850dab Tell the person when a loop waits for them

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fe58f8a9f/review/round-02/handoff.md'

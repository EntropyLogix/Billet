# Archive: B189

## Work

Added a work contract interview before the first cruise.
`src/loop/navigate.rs` hints to run the interview when `navigate start` finds no `cruise` chapter, and prints no hint when the chapter exists.
`loop/roles/navigator.md` and `loop/README.md` (`## Navigator`) list the eight questions word for word, name `navigate topic cruise.TOPIC TEXT` before `navigate decide cruise.TOPIC TEXT`, and align the old answer, commit and cruise rules so a `cruise` decision counts as the person's permission for what it covers.
Updated `tests/cli.rs` and the navigator snapshots.

## Decisions

- Round 01 (Adam, via navigator): a `cruise` decision counts as the person's agreement, also for commits.
- Round 01 (Adam, via navigator): keep the contract as it is when an interview stopped in the middle (no hint once chapter `cruise` exists).
- Round 01 (Adam, via navigator): a one-time failure of `loop_engine_repeated_stop_block_appended_and_printed_once` is outside B189 (tracked as B199).

## Rejected points

- Hint to go on with an interview stopped in the middle: the contract asks for the hint only with no chapter `cruise`; the role text says to ask at a stop no decision covers.

## Commits

0c68839f1e076a52dee8d7d84c5576d6526dd04d Agree a work contract before the first cruise

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-01/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-03/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/027a195ef7/review/round-03/handoff.md'

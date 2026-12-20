# Archive: B187

## Work

Made `hold::acquire` create `.blt/.hold.tmp-hold` atomically by writing to a new temporary file (`create_new`, synced) and publishing it with `fs::hard_link`.

- When two acquires start together, only one succeeds and the other gets the active or left-behind hold error.
- Temporary files are removed on all paths.
- A left-behind hold now stops `acquire` with `a number hold is left behind: <command> since <started> (process <pid>)` instead of being replaced.
- Added a concurrent acquire test (16 rounds, two threads) and a left-behind hold test in `tests/cli.rs`, and documented the left-behind hold stop in `loop/README.md`.

## Decisions

- Round 01 (lead-1): the person chose to keep the stop on a left-behind hold, cover it with a test, and document it in `loop/README.md`. No contract point changed.

## Rejected points

- lead-2 (P3): `fs::hard_link` fails on file systems without hard links; accepted with no code change because the registry file system is expected to support hard links (noted on the issue).

## Commits

fc2df8f812fceebbf282dcd314b2cf689a98fa63 Make the number hold atomic at acquire

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1ef9bcad72/review/round-02/handoff.md'

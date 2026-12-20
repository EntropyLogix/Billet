# Archive: B188

## Work

Split report rendering in `src/loop/report.rs` into `render`, `Report`, and `Stats` with `Stats::line`. Updated `src/loop/cruise.rs` to print `blt-loop report ID` output after each close line, then take the next issue. When a run closes more than one issue, it prints one `Closed ID: ...` summary line per closed issue at the end with review rounds, sessions, and wall time. Updated `loop/README.md` (`## Navigator`) and added tests in `tests/cli.rs`.

## Decisions

None.

## Rejected points

None.

## Commits

c26772e Print the run report after cruise closes an issue

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5dcf2b5517/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5dcf2b5517/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5dcf2b5517/review/round-01/handoff.md'

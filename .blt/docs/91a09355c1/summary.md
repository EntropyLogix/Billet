# Archive: B165

## Work

Removed `jq` from the `receive` changes command and from the site install text.

- `site/index.html` now says blt-loop needs `git`, not `jq`.
- `src/loop/receive/take.rs` prints a command that checks the issue status with `blt show KEY --json` and a POSIX shell `case` pattern only. It still reopens only a closed issue.
- `tests/cli.rs` removes the fake `jq` helper and asserts that the printed commands do not contain `jq`, that a closed issue is reopened, and that an open issue stays open.

## Decisions

None.

## Rejected points

None.

## Commits

00ba7d2437d3e995e80d15b7f5fd95f5df1d4b57 Remove jq from the site and the receive command

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/91a09355c1/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/91a09355c1/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/91a09355c1/review/round-01/handoff.md'

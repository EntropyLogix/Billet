# Archive: B118

## Work

- `src/loop/receive/list.rs`: `blt-loop receive` with no pull request number lists open pull requests from forks to the base branch, showing number, author, title, and issue keys from `.blt/` paths (including `previous_filename` for renames) or `no issue`. It reviews and takes nothing.
- `loop/SKILL.md`, `loop/README.md`, `README.md`: document the list form.
- `tests/cli.rs` and `tests/snapshots/usage.json`: test open fork list, empty list, no-issue line, usage line, renamed `.blt/` file (`previous_filename`), and pull request with two issues (added in round 02).

## Decisions

- Round 01: the person chose to rework lead-1 (renamed file test) and lead-2 (many issues test) with no contract change.

## Rejected points

- Mutants `full_name != repo` and base repo check set to true: equivalent because the fork flag and the repository pulls endpoint already decide it.

## Commits

070dd2077cd407b6e603150e40c2562d477205fa List open fork pull requests with blt-loop receive

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3aa2d2f45f/review/round-02/handoff.md'

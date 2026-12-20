# Archive: B140

## Work

Cleaned up `receive` worktrees after merge and archived pull request reports under `<state>/blt-loop/receive/pr-N/`.

- After a confirmed merge, `receive` copies marker-listed report files to `pr-N/`, removes the worktree with `git worktree remove`, removes the work directory, and prints `Reports: <state>/blt-loop/receive/pr-N` after `Merged:` (`src/loop/receive.rs`, `src/loop/receive/audit.rs`).
- A stopped run keeps its worktree so `Reports:` still points to it.
- A new run of the same pull request archives older runs' reports into `pr-N/` (using the next free `round-XX` directory) and removes their worktrees.
- Saved old renumber commits in the common Git directory so `import_old_renumbers` still works after old worktrees are removed (`src/loop/receive/candidate.rs`).
- Updated `loop/README.md`, `tests/cli.rs`, and receive snapshots.

## Decisions

None.

## Rejected points

None.

## Commits

022a066dddf5b22bce8f0b2a18f52f8c4f988839 Clean up receive worktrees after the merge

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6bd8793f5a/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6bd8793f5a/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6bd8793f5a/review/round-01/handoff.md'

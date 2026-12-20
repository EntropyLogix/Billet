# Archive: B217

## Work

Added `write_script` and `copy_executable` helpers in `tests/cli.rs` that write and copy executable test fixtures from `sh` child processes (`cat` or `cp` plus `chmod 755`), preventing `ETXTBSY` when other test threads fork. Replaced in-process writes and copies of executable scripts, hooks, shims, and binaries with those helpers, and updated `copy_tree` to use `copy_executable` for executable files. Remaining `fs::copy` calls copy non-executable files only.

## Decisions

None.

## Rejected points

None.

## Commits

45b74f9 Avoid ETXTBSY from executable test fixtures

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0701b4aa3e/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0701b4aa3e/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0701b4aa3e/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0701b4aa3e/sessions.jsonl'

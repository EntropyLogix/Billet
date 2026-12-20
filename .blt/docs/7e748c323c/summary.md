# Archive: B167

## Work

Changed the archive commit to read worktree config with Git commands instead of copying `config.worktree` from the Git directory.

- `src/loop/archive.rs`: `worktree_config_args` checks `extensions.worktreeConfig` with `git config --bool --get`, lists worktree entries with `git config --worktree --includes -z --get-regexp '^'`, skips include directives, and builds `-c` arguments for values and valueless keys.
- `src/loop/archive.rs`: `candidate` passes these `-c` arguments to temporary Git commands and `git commit`. `commit_apply` no longer copies `config.worktree`.
- `tests/cli.rs`: added `loop_archive_commit_uses_linked_worktree_config` to test an archive commit from a linked worktree with its own author, email, and hooks path.

## Decisions

None.

## Rejected points

None.

## Commits

ce8f7e9fd2482d3a5d21c6a461e76f7bd2d0ae2f Use Git commands for archive worktree config

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7e748c323c/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7e748c323c/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7e748c323c/review/round-01/handoff.md'

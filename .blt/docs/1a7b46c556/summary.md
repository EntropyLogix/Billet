# Archive: B117

## Work

- `tests/test_paths.rs`: add helpers that map colon paths to temporary colon-free symlink aliases under the nearest colon-free ancestor and join `PATH` entries.
- `tests/cli.rs`, `tests/loop_prompts.rs`, `tests/loop_prompts/sandbox.rs`: use colon-free aliases for `PATH`, `LD_PRELOAD`, shims, release tools, and prompt sandboxes; compare `RECEIVE_GIT` directory with `-ef`; isolate sandbox projects with an empty `.git` directory and a broken `.git` file above it.
- `src/loop/proposals.rs`: require `HEAD` before treating a `.git` directory as a repository.
- `install.sh` and `loop/install.sh`: pass the installed `blt` path as `BLT_INSTALLED` so release install works when `--dir` contains `:`.

## Decisions

- Conflict-fix approval: the person said yes in the session to resolve the merge conflict in `install.sh` and `loop/install.sh` and run gates. No contract point changed.

## Rejected points

None.

## Commits

c645eda487656e962d9572137b620a34bb52ed6a Run tests when TMPDIR contains a colon

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1a7b46c556/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1a7b46c556/review/round-01/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1a7b46c556/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1a7b46c556/review/round-01/handoff.md'

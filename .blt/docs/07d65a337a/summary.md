# Archive: B214

## Work

Changed `packaging/release.sh` to run `cargo package --locked` and `cargo publish --locked` with `--target-dir target/package-check`, and updated the fallback messages. Updated the release guide in `README.md` to use the same target directory, and updated the `release_script` tests in `tests/cli.rs` to assert the target directory for both commands.

Left `.github/workflows/release.yml` unchanged because `cargo package --locked` is the last step of its `test` job and the `build` job uses its own runner and `target`.

## Decisions

None. Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

c3add94 Build the cargo package check in its own target directory

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/07d65a337a/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/07d65a337a/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/07d65a337a/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/07d65a337a/sessions.jsonl'

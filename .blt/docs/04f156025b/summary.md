# Archive: B213

## Work

Added `cargo clean -p blt` in `packaging/release.sh` under `step "Gates"` before `cargo fmt --check`, and updated `release_script_refuses_before_network` in `tests/cli.rs` to check that the clean step runs before the gates and that a failed clean stops the script.

Found the cause in Cargo: `cargo package --locked` builds into the same `target` directory and replaces the fingerprint paths with `target/package/blt-1.5.3/...`. After a workspace source change, `cargo test` checks the unchanged package copy and runs the old `blt-loop` binary.

## Decisions

None. Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

1c72ccf Make release.sh build blt again before its tests

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/04f156025b/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/04f156025b/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/04f156025b/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/04f156025b/sessions.jsonl'

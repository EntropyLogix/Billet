# Archive: B220

## Work

Updated the Gates step of `packaging/release.sh` to run `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` before pushing `main` when `rustc --print target-libdir --target x86_64-pc-windows-msvc` returns an existing directory. When the target is not installed, it prints `release: Rust target x86_64-pc-windows-msvc is not installed; skip its clippy check` and continues. Updated `README.md` release step 2 to match. Added three `release_script` tests in `tests/cli.rs` covering target installed, target missing, and a clippy failure stopping before the push.

## Decisions

None.

## Rejected points

None.

## Commits

8e2dd6f Run clippy for Windows before release.sh pushes main

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/347959125e/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/347959125e/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/347959125e/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/347959125e/sessions.jsonl'

# Handoff: B213, round 01

## Summary

`packaging/release.sh` now runs `cargo clean -p blt` before the gates. A failed clean stops the script.

Cargo did not rebuild the binary because `cargo package --locked` verifies the package in the same `target` directory. That build writes the package copy binary to `target/debug/blt-loop` and replaces the workspace fingerprint with paths into `target/package/blt-1.5.3`. When a workspace source file changes, `cargo test` checks the unchanged package copy, considers the binary fresh, and runs the old binary. The cause is in Cargo, not in a Billet source file.

## Changes

- `packaging/release.sh:111`: runs `cargo clean -p blt` under `step "Gates"` before `cargo fmt --check`.
- `tests/cli.rs`: `release_script_refuses_before_network` checks clean before the gates and that a failed clean stops the script.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Clean step before the gates | `tests/cli.rs:31086` `release_script_refuses_before_network` asserts calls `gh auth status`, `cargo clean -p blt`, `cargo fmt --check`. Source: `packaging/release.sh:111` before line 112. |
| Failed clean stops the script | `tests/cli.rs:31093` with the `clean-fails` marker: exit code 1 and calls `gh auth status`, `cargo clean -p blt`; `cargo fmt --check` does not run. |
| Cause found | In `/config/workspace/Billet/target`: `target/debug/blt-loop.d` names `target/package/blt-1.5.3/src/...`; `target/debug/build/blt/778b060ed5a51afb/fingerprint/dep-bin-blt-loop` names `package/blt-1.5.3/src/loop/sync/contribute.rs`. A minimal crate in `tmp/` showed the same: after `cargo package --allow-dirty` and a source change to `v2`, `cargo test` passed with the old `v1` binary and `target/debug/p-loop.d` named `target/package/probe-0.1.0/src/loop_main.rs`. `Cargo.toml` has no build script; `.cargo/config.toml` does not exist. |
| Gates | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` all exit 0. `cargo test --locked`: cli 801 passed, loop_prompts 23 passed, test_paths 0 passed, doc-tests 0 passed. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `blt-loop fingerprint`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b213
Branch: b213-make-release-sh-build-blt-again-before-its-tests
Fingerprint: HEAD e51b2fc5bf6ed48a0009ef0545469663976da598 diff 1768d8cbc8ea untracked e69de29bb2d1
Change: b6114e25b594f7380955bab84e4367e2778f9a01
Change base: e51b2fc5bf6ed48a0009ef0545469663976da598
Change tree: 2ec5d9dcc5b9657fc8bc399c411754f4b38cf65e

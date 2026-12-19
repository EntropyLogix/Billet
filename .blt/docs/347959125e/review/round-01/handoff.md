# Handoff: B220, round 01

## Summary

`packaging/release.sh` now runs clippy for `x86_64-pc-windows-msvc` in the Gates step when that Rust target is installed. When it is not installed, the script prints one line and goes on. The README release steps now say this. Three tests cover the target installed, the target not installed, and a clippy failure before the push.

## Changes

- `packaging/release.sh`: detect the target with `rustc --print target-libdir --target x86_64-pc-windows-msvc`; run `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` when the directory exists; otherwise print `release: Rust target x86_64-pc-windows-msvc is not installed; skip its clippy check`.
- `README.md`: release step 2 names the Windows clippy gate and the skip line.
- `tests/cli.rs`: add `rustc` and `cargo` stub behavior to `release_run`, and three script tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Windows clippy runs before push when target is installed | `tests/cli.rs:31780` `release_script_runs_windows_clippy_when_the_target_is_installed`: asserts the host clippy call, then `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, then `cargo test --locked`; asserts the release reaches `== Push main`; test passes. `packaging/release.sh:115-123`. |
| One line and continue when target is not installed | `tests/cli.rs:31801` `release_script_skips_windows_clippy_when_the_target_is_not_installed`: asserts the exact line appears once, no Windows `cargo clippy` call, and the script reaches `== Push main`; test passes. |
| Clippy failure stops before push | `tests/cli.rs:31821` `release_script_stops_when_windows_clippy_fails`: asserts exit code 1, `== Gates` printed, no `== Push main`, Windows clippy call logged, no `cargo test` and no `gh run` call; test passes. |
| README release steps agree | `README.md:595-601` lists the Windows clippy command, the target-installed condition, and the one-line skip. |
| Host and Windows clippy gates pass | `cargo clippy --locked --all-targets -- -D warnings`: exit 0. `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: 930 tests, 929 passed, 1 ignored, 0 failed (14 unit, 83 loop unit, 810 cli, 23 loop_prompts). Added 3 tests.
- `tests/cli.rs` release script filter: 15 passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b220
Branch: b220-run-clippy-for-windows-before-release-sh-pushes-main
Fingerprint: HEAD 53fdc313d6f78a93f6011060cd1c05e2886ab983 diff 570664be1711 untracked e69de29bb2d1
Change: 807ed702e56a21ab148cffd71cad63a1127a1d8c
Change base: 53fdc313d6f78a93f6011060cd1c05e2886ab983
Change tree: 3429949d3b4a3b36ec8c261185a728c57745a7ba

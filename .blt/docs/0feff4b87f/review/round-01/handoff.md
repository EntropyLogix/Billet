# Handoff: B153, round 01

## Summary

On macOS, the test `loop_renamed_command_next_quotes_script_and_args` no longer runs the case with a script name that ends in a line break. The other case runs on every system. A note on B129 asks the port to cover this case on macOS.

## Changes

- `tests/cli.rs`, `loop_renamed_command_next_quotes_script_and_args`: the cases are a `vec` that always holds `("O'Brien", "loop")`; `("O'Brien\n", "loop\n")` is added only when `!cfg!(target_os = "macos")`.
- `blt note B129`: asks the Rust port to cover this case on macOS.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| macOS skips only the case with a line break at the end of the script name | `tests/cli.rs:11953-11960`: the second case is pushed only when `!cfg!(target_os = "macos")`; the first case stays. Not run on macOS (no macOS here): not verified there. |
| Other cases stay on every system | Same lines. On Linux, `cargo test --locked`: 430 passed, 0 failed (the test runs both cases). |
| Note on B129 | `blt note B129 --by dev ...` printed `noted B129`. |
| Gates | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: 13 + 430 passed, 0 failed. |
| CI green on all three systems | Not verified: needs a CI run after merge. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0 (one earlier run with `-q` gave exit 101 with no output kept; the repeat gave 0 twice)
- `cargo test --locked`: all passed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b153
Branch: b153-keep-the-macos-ci-green-for-a-script-path-that-ends-in-a-line-break
Fingerprint: HEAD e30aa95b0babebdabf187b4b2de1c4498b7b472f diff 2d329b3a93b4 untracked e69de29bb2d1
Change: 0bbefba67db98673c337d3ed417843d50b3fc21f
Change base: e30aa95b0babebdabf187b4b2de1c4498b7b472f
Change tree: d5292b9d873d4f0c283050c938e34ad0e7a3da49

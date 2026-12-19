# Handoff: B217, round 01

## Summary

Executable fixtures in `tests/cli.rs` are now written through child processes. The full suite passes under load.

## Changes

- Added shared `write_script` and `copy_executable` helpers in `tests/cli.rs`; both write files from a `sh` child process.
- Replaced in-process `fs::write` plus executable mode changes for agents, hooks, shims, notifiers, editors, and other script fixtures with `write_script`.
- Replaced in-process `fs::copy` of executables (`loop_binary`, `CARGO_BIN_EXE_blt`, packaging scripts) with `copy_executable`.
- Updated `copy_tree` to copy executable source files through `copy_executable`; the remaining `fs::copy` calls copy non-executable files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Executable test fixtures are written outside the test process | `tests/cli.rs:7006` `write_script` uses `sh -c 'cat > "$1" && chmod 755 "$1"'`; `tests/cli.rs:7026` `copy_executable` uses `sh -c 'cp "$1" "$2" && chmod 755 "$2"'`; `tests/cli.rs:4441` `copy_tree` routes executable entries to `copy_executable`; `rg -n 'write_script\|copy_executable' tests/cli.rs` lists every fixture site, and `rg -n 'fs::copy\(' tests/cli.rs` lists only non-executable copies and helper bodies. |
| Full suite passes under load | `for i in $(seq 1 16); do yes > /dev/null & done; cargo test --locked --quiet`: 14 + 83 + 804 + 23 = 924 passed, 1 ignored, 0 failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: 924 passed, 1 ignored, 0 failed.
- `cargo +1.89 test --locked --quiet`: 924 passed, 1 ignored, 0 failed.
- Load run with 16 background `yes` processes: `cargo test --locked --quiet`: 924 passed, 1 ignored, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b217
Branch: b217-avoid-etxtbsy-from-executable-test-fixtures
Fingerprint: HEAD d4b4547c21b9d9c7666aa7493d950cf4a0d8ebf3 diff 39e6e3d6fa6e untracked e69de29bb2d1
Change: 8586cced30771872d3e6408a2af7d6500388b760
Change base: d4b4547c21b9d9c7666aa7493d950cf4a0d8ebf3
Change tree: 469d98bb2e4ccd1f20d618f399142ae58e017f21

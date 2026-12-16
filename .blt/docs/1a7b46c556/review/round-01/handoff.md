# Handoff: B117, round 01

## Summary

The full CLI and prompt snapshot test suites pass with `TMPDIR` set to a new directory under project `tmp/` whose name contains `:`. Test projects stay under `TMPDIR`. Directories put on `PATH`, `LD_PRELOAD`, and installer paths use temporary colon-free symlink aliases where needed.

## Changes

- Add `tests/test_paths.rs`: `path_entry` maps a colon path to a temporary colon-free symlink under the nearest colon-free ancestor and removes it at exit; `join` and `prepend_to` build PATH values with `env::split_paths` and `env::join_paths`.
- `tests/cli.rs`: use the PATH helpers for `loop_command_at`, loop shims, shims, release tools, install scripts, and agent PATH filters; use colon-free aliases for `LD_PRELOAD`; pass the installed `blt` path explicitly through `BLT_INSTALLED` in release install tests.
- `tests/cli.rs:34811`: the `RECEIVE_GIT` fixture compares its own directory with `-ef`, so it works when its PATH entry is an alias.
- `tests/loop_prompts.rs` and `tests/loop_prompts/sandbox.rs`: use colon-free PATH entries for sandbox commands and recipe PATH values; isolate sandbox projects with an empty `.git` directory and a broken `.git` file above it, matching the CLI test boundary, and keep `GIT_CEILING_DIRECTORIES` only for non-Unix.
- `src/loop/proposals.rs:21`: an empty `.git` directory is not a repository; require `HEAD` before treating a `.git` directory as a repo. This keeps the test boundary from adding git calls.
- `install.sh:276,278` and `loop/install.sh:272`: pass the installed `blt` path as `BLT_INSTALLED` so release install works when `--dir` contains `:` and cannot be represented in `PATH`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Test projects stay under `TMPDIR` | `tests/cli.rs:56` creates projects under `temp_dir()/billet-tests`; `tests/loop_prompts/sandbox.rs:14,100` creates sandboxes under `temp_dir()/billet-loop-golden`; `tests/test_paths.rs:66,121` only aliases directories used in PATH-like variables. |
| Commands used by tests are found | `tests/test_paths.rs:66,110,121` builds colon-free PATH aliases and joins entries; `tests/cli.rs:8196,35011` and `tests/loop_prompts.rs:82,94` use them. The full CLI and snapshot suites pass with colon `TMPDIR` below. |
| Full suite with colon `TMPDIR` | `CARGO_NET_OFFLINE=true TMPDIR=/config/workspace/Billet-b117/tmp/b117:colon-final cargo test --locked --quiet`: exit 0; 14, 0, 48, 577 passed (1 ignored), 23 passed. |
| Preload fault tests with colon `TMPDIR` | `tests/cli.rs:42690` and `tests/cli.rs:45466` use `test_paths::path_entry`; navigator and accept fault tests pass in the colon run. |
| Release install with colon `--dir` | `install.sh:276,278`, `loop/install.sh:272`; `release_scripts_trust_only_published_checksums` and `release_install_alias_late_refusal_keeps_old_state` pass in the colon run. |
| Receive wrapper with aliased PATH | `tests/cli.rs:34811`; `loop_receive_audit_only_timeouts_for_git_and_blt` and `loop_receive_take_timeouts` pass in the colon run. |
| Prompt sandbox boundary | `tests/loop_prompts/sandbox.rs:124,126`, `src/loop/proposals.rs:21`; `cargo test --locked --test loop_prompts` passes with colon and default `TMPDIR`. |
| Default `TMPDIR` full suite | `CARGO_NET_OFFLINE=true env -u TMPDIR cargo test --locked --quiet`: exit 0; 14, 0, 48, 577 passed (1 ignored), 23 passed. |
| Rust 1.89 full suite | `CARGO_NET_OFFLINE=true env -u TMPDIR cargo +1.89 test --locked --quiet`: exit 0; 14, 0, 48, 577 passed (1 ignored), 23 passed. |

## Contract notes

None.

## Checks run

- `CARGO_NET_OFFLINE=true TMPDIR=/config/workspace/Billet-b117/tmp/b117:colon-final cargo test --locked --quiet`: pass (14, 0, 48, 577 passed and 1 ignored, 23 passed).
- `CARGO_NET_OFFLINE=true env -u TMPDIR cargo test --locked --quiet`: pass (same counts).
- `CARGO_NET_OFFLINE=true env -u TMPDIR cargo +1.89 test --locked --quiet`: pass (same counts).
- `CARGO_NET_OFFLINE=true cargo fmt --all -- --check`: pass.
- `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `sh -n install.sh` and `sh -n loop/install.sh`: pass.
- `git diff --check`: pass.
- Scratch `tmp/` probes, logs, and test directories were removed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b117
Branch: b117-run-tests-when-tmpdir-contains-a-colon
Fingerprint: HEAD 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e diff 9bd69bf56d4a untracked 6030da200a88
Change: 0b651e76edba9eba1957a679eaa80f4d91eeae5d
Change base: 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e
Change tree: c044953a5d850bccf856e9c3b9cae784d22dceb5

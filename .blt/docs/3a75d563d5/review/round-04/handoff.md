# Handoff: B204, round 04

## Summary

Round 04 fixes round 03 D1 and D2. The `root_hash` cache now adds the
`GIT_COMMON_DIR` store to its key. A new test changes `.git/config` in place
after a cached hash and checks the new hash. Both full macOS runs pass in a row
and all four Linux gates pass. Other work from round 03 is unchanged.

## Changes

- `src/loop/session_state.rs:192-258`: add the store at the `GIT_COMMON_DIR`
  environment path to the cache key, with its identity and config contents, as
  the common dir. Use `env_dir` for `GIT_DIR` and `GIT_COMMON_DIR`. Add
  `GIT_CONFIG_PARAMETERS` and the numbered `GIT_CONFIG_KEY_*` and
  `GIT_CONFIG_VALUE_*` values to the key.
- `src/loop/session_state.rs:1012-1032`: add
  `root_hash_follows_an_in_place_config_change`.
- `src/loop/session_state.rs:1034-1084`: add
  `root_hash_follows_a_common_dir_config_change`. It runs a child copy of the
  test binary with `GIT_DIR` and `GIT_COMMON_DIR` set, so it does not change
  the environment of other tests.
- `src/hold.rs` and `tests/cli.rs`: unchanged from round 03.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: with `GIT_DIR` and `GIT_COMMON_DIR` set, the cache follows a config change in the common store | `src/loop/session_state.rs:235-245` appends the store from `GIT_COMMON_DIR` with `append_store`. Test `root_hash_follows_a_common_dir_config_change` at `src/loop/session_state.rs:1034-1084`: starts with a SHA-1 common config, calls `root_hash` and checks it equals a fresh `git hash-object --stdin`; rewrites the common `.git/config` to SHA-256 at the same path; calls `root_hash` again and checks it equals fresh `git hash-object --stdin` and differs from the first value. Passes on Linux (loop 77 passed) and macOS (loop 78 passed, both full logs). |
| D2: test config-only cache invalidation | Test `root_hash_follows_an_in_place_config_change` at `src/loop/session_state.rs:1012-1032` writes `.git/config` in place to SHA-256 in the same `.git` directory after a cached `root_hash`, then checks the second value equals fresh `git hash-object --stdin` and differs from the first. With the `config`/`config.worktree` block removed from `append_store`, `cargo test --locked --bin blt-loop root_hash_follows_an_in_place_config_change` failed: left `138957598445617f`, right `6652423c3af976c7`, 1 failed. Restored code passes; both full logs show the test `ok`. |
| Done when: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` passes twice in a row | Logs `tmp/remote/billet-mac-20261219-005512.log` and `tmp/remote/billet-mac-20261219-010316.log`. Both headers: `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both printed `exit: 0`. Both suite summaries are `ok` with 0 failed: unit 14, loop 78, cli 765 passed / 1 ignored, prompts 23. Both logs show the new `root_hash_*` tests, `mac_pid_running_ignores_zombie_child`, and all 16 `loop_engine_session_limit_*` tests `ok`. |
| Done when: all four README gates pass on Linux | `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 77, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 with the same counts; log `tmp/b204-r04-test-189.log`. |
| Do: Linux and Windows results unchanged | `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. The macOS zombie check and test from round 02 and the round 03 polling changes are unchanged. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 77,
  cli 801 passed / 1 ignored, prompts 23.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts; log
  `/config/workspace/Billet/tmp/b204-r04-test-189.log`.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`:
  exit 0.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 1: exit 0; log `tmp/remote/billet-mac-20261219-005512.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 2: exit 0; log `tmp/remote/billet-mac-20261219-010316.log`.
- Mutant probe for D2: remove the `config`/`config.worktree` block in
  `append_store`; `cargo test --locked --bin blt-loop root_hash_follows_an_in_place_config_change`
  failed with 1 failed; restored the file.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 0df9c4120040 untracked e69de29bb2d1

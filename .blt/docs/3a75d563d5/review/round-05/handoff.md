# Handoff: B204, round 05

## Summary

Round 05 fixes round 04 D1. When `GIT_DIR` is set to a Git file, the `root_hash`
cache key now follows the `gitdir:` link and records the target store and its
config. The new test rewrites the Git file in place to a SHA-256 store, checks
`root_hash` equals fresh `git hash-object --stdin` both times and changes; it
fails when the link is not followed. Both full macOS runs pass in a row and all
four Linux gates pass. Other work from round 04 is unchanged.

## Changes

- `src/loop/session_state.rs:260-263`: `git_dir` passes the `GIT_DIR`
  environment path through `resolve_git_file`.
- `src/loop/session_state.rs:281-287`: add `resolve_git_file`. If the path is a
  file, it returns `git_link(&path)`; otherwise it returns the path.
- `src/loop/session_state.rs:1093-1143`: add
  `root_hash_follows_a_git_file_in_git_dir`. It runs a child copy of the test
  binary with `GIT_DIR` set to a Git file, rewrites the file in place to a
  SHA-256 store, and checks both values against fresh `git hash-object --stdin`.
- `src/hold.rs`, `tests/cli.rs` and the `src/loop/session_state.rs` work from
  round 04: unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `GIT_DIR` as a Git file follows its target and target config in the cache key | `src/loop/session_state.rs:260-263` and `281-287` resolve the file with `git_link`, then `append_store` records the target store path, identity and `config`/`config.worktree` contents, and `common_dir` for its common dir. Test `root_hash_follows_a_git_file_in_git_dir` at `src/loop/session_state.rs:1093-1143`: with `GIT_DIR` set to the Git file it checks `root_hash` equals fresh `git hash-object --stdin`; rewrites the same file in place to a SHA-256 store; checks `root_hash` equals fresh `git hash-object --stdin` and differs from the first value. Passes on Linux and in both macOS logs. |
| D1: unit test fails when the Git file is not followed | Mutant: replace `return Some(resolve_git_file(dir));` with `return Some(dir);` in a saved copy, run `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_in_git_dir`: failed at `src/loop/session_state.rs:1104`, `left: "ad36cc00c76edf70"`, `right: "229bb24b5b59324f"`, exit 101. Restored the file; the test passes. |
| Done when: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` passes twice in a row | Logs `tmp/remote/billet-mac-20261219-012550.log` and `tmp/remote/billet-mac-20261219-013352.log`. Both headers: `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both printed `exit: 0`. Both suite summaries are `ok` with 0 failed: unit 14, loop 79, cli 765 passed / 1 ignored, prompts 23. Both logs show `root_hash_follows_a_git_file_in_git_dir ... ok`, `mac_pid_running_ignores_zombie_child ... ok` and all 16 `loop_engine_session_limit_*` tests `ok`. |
| Done when: all four README gates pass on Linux | `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0 (log `tmp/b204-r05-clippy.log`). `cargo test --locked --quiet` exit 0 (log `tmp/b204-r05-test.log`): unit 14, loop 78, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 (log `tmp/b204-r05-test-189.log`) with the same counts. |
| Do: Linux and Windows results unchanged | The Linux suite counts match round 04 plus the one new loop test. The macOS zombie check and test from round 02 and the round 03 polling changes are unchanged. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 78,
  cli 801 passed / 1 ignored, prompts 23; log `tmp/b204-r05-test.log`.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts; log
  `tmp/b204-r05-test-189.log`.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`:
  exit 0.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 1: exit 0; log `tmp/remote/billet-mac-20261219-012550.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 2: exit 0; log `tmp/remote/billet-mac-20261219-013352.log`.
- Mutant probe for D1: replace `Some(resolve_git_file(dir))` with `Some(dir)`;
  `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_in_git_dir`
  failed with 1 failed; restored the file.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff e554ec360db5 untracked e69de29bb2d1

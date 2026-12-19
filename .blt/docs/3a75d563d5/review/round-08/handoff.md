# Handoff: B204, round 08

## Summary

Round 08 fixes round 07 D1. When a directory has no `.git` entry, `git_dir`
now checks that directory as a bare store before it checks a parent `.git`
store. A bare store at the root inside a worktree is the cache store, not the
outer worktree store. If the bare store is not valid, the walk goes to the
parent, where Git falls back. The round-07 validity checks stay. A new test
makes a bare SHA-256 store inside a SHA-1 worktree, reads the hash, moves the
bare `HEAD` aside, and reads the hash again in the same process. Both reads
match fresh `git hash-object --stdin` and the hashes differ. The test fails on
round-07 code. Two full macOS runs in a row and all four README gates pass.

## Changes

- `src/loop/session_state.rs:293-304`: in the ancestor walk, when `.git` is
  not found in `dir`, call `valid_git_dir(root, dir)` and return `Known(dir)`
  if it is true. A valid bare store at the root, or at a parent, is found
  before a parent `.git` store. An invalid `.git` entry still returns
  `Unknown`, so no cached hash is used.
- `src/loop/session_state.rs:1167-1193`: add the test
  `root_hash_follows_a_bare_store_inside_a_worktree`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: a bare store at the root is the cache store | `src/loop/session_state.rs:293-304`: with no `dir/.git`, `git_dir` checks `valid_git_dir(root, dir)` and returns `Known(dir)`. For a bare root, `git_store` keys the cache on that store and its config. The new test `root_hash_follows_a_bare_store_inside_a_worktree` (`:1167-1193`) makes a bare SHA-256 store inside a SHA-1 worktree, checks the first hash against fresh `git hash-object --stdin`, moves bare `HEAD` to `HEAD.saved`, and checks the second hash against fresh `git hash-object --stdin` and that it differs. `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 8 tests on Linux; the new test passed in both macOS logs. |
| D1: the new test fails on round-07 code | Ran `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_bare_store_inside_a_worktree` before the `git_dir` change: exit 101, assertion failed, left `f1b01a40d00b3b86`, right `cd81c485bb21f90c`. |
| D1: keep the round-07 store validity checks and the 7 existing root hash tests | `src/loop/session_state.rs:277-325` keeps the `GIT_DIR` path checks, the `.git` file and directory checks, and `valid_git_dir` (`:354-371`). `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 8 tests: the 7 existing tests and the new test. |
| Do: macOS liveness fix and earlier cache work unchanged | `src/hold.rs`, `tests/cli.rs`, and the round 03-07 code in `src/loop/session_state.rs` are not changed this round except the lines in Changes. Both macOS logs show `mac_pid_running_ignores_zombie_child`, the 8 root hash tests, and the tests named in the issue as `ok`. |
| Done when: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` passes twice in a row | Logs `tmp/remote/billet-mac-20261219-040024.log` and `tmp/remote/billet-mac-20261219-040826.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both runs printed `exit: 0`. Suite results: unit 14, loop 83, cli 765 passed / 1 ignored, prompts 23, all 0 failed in both logs. Both logs show `root_hash_follows_a_bare_store_inside_a_worktree ... ok` and all 7 other root hash tests as `ok`. |
| Done when: all four README gates pass on Linux | `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 82, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo package --locked --allow-dirty --quiet` exit 0; plain `cargo package --locked` would refuse uncommitted files. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` (Linux):
  exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 82,
  cli 801 passed / 1 ignored, prompts 23.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts.
- `cargo package --locked --allow-dirty --quiet` (Linux): exit 0.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`:
  exit 0.
- `cargo test --locked --quiet --bin blt-loop root_hash_follows`: 8 passed.
- New test before the fix:
  `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_bare_store_inside_a_worktree`
  exit 101.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 1: exit 0; log `tmp/remote/billet-mac-20261219-040024.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 2: exit 0; log `tmp/remote/billet-mac-20261219-040826.log`.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff bd0c745d8b0c untracked e69de29bb2d1

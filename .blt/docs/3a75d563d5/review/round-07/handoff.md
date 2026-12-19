# Handoff: B204, round 07

## Summary

Round 07 fixes round 06 D1. The `root_hash` cache now checks that the store
it found is a valid Git directory before it uses a cached hash. If the active
`.git` directory, `GIT_DIR` value, or Git file target is not a valid store,
`git_store` returns no store and `root_hash` uses a fresh `git hash-object`.
A new test puts a SHA-256 store inside a SHA-1 store, reads the hash, moves the
inner `.git/HEAD` aside, and reads the hash again in the same process. Both
values match fresh `git hash-object --stdin` and they differ. The test fails on
round 06 code. Both final full macOS runs pass in a row and all four README
gates pass on Linux. Round 05 and round 06 work is unchanged.

## Changes

- `src/loop/session_state.rs:277-324`: `git_dir` checks the `GIT_DIR` path and
  each discovered `.git` store with `valid_git_dir`. It returns `Unknown` when
  the store is not valid or cannot be checked. `git_store` then returns `None`
  and `root_hash` skips the cache and computes a fresh hash.
- `src/loop/session_state.rs:326-371`: add `valid_head` and `valid_git_dir`.
  They check `HEAD`, the common dir, `objects` (or `GIT_OBJECT_DIRECTORY`), and
  `refs`, as Git does for a valid store.
- `src/loop/session_state.rs:1139-1164`: add the test
  `root_hash_follows_a_parent_store_after_inner_head_removed`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: a store that loses `HEAD` does not use the old cached hash | `src/loop/session_state.rs:277-371`: `git_dir` returns `Unknown` when `valid_git_dir` is false, and `git_store` returns `None` at `:262` for `Unknown`. `root_hash` then skips the cache and calls `root_hash_uncached` (`:164-195`). The new test `root_hash_follows_a_parent_store_after_inner_head_removed` (`:1139-1164`) makes an outer SHA-1 store and an inner SHA-256 store, checks the inner hash against fresh `git hash-object --stdin`, moves inner `.git/HEAD` to `.git/HEAD.saved`, and checks the second hash against fresh `git hash-object --stdin` and that it differs. `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 7 tests on Linux; the new test passed in both macOS logs. |
| D1: the new test fails on round 06 code | Ran `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_parent_store_after_inner_head_removed` before the fix: exit 101, failed at the second `assert_eq!`, left `88d10d08a429888c`, right `ca1869c612107e8b`. |
| D1: keep the six existing root hash tests passing | `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 7 tests: the six existing tests and the new test. |
| Do: macOS liveness fix and earlier cache work unchanged | `src/hold.rs`, `tests/cli.rs`, and the round 03-06 code in `src/loop/session_state.rs` are not changed this round except the lines listed in Changes. The macOS logs show the zombie test and all earlier tests pass. |
| Done when: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` passes twice in a row | Logs `tmp/remote/billet-mac-20261219-032819.log` and `tmp/remote/billet-mac-20261219-033626.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both printed `exit: 0`. Suite results: unit 14, loop 82, cli 765 passed / 1 ignored, prompts 23, all 0 failed in both logs. Both logs show `root_hash_follows_a_parent_store_after_inner_head_removed ... ok`. |
| Done when: all four README gates pass on Linux | `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 81, cli 801 passed / 1 ignored, prompts 23. `cargo package --locked --allow-dirty --quiet` exit 0; plain `cargo package --locked` would refuse uncommitted files. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` (Linux):
  exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 81,
  cli 801 passed / 1 ignored, prompts 23.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts.
- `cargo package --locked --allow-dirty --quiet` (Linux): exit 0.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`:
  exit 0.
- `cargo test --locked --quiet --bin blt-loop root_hash_follows`: 7 passed.
- New test before the fix:
  `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_parent_store_after_inner_head_removed`
  exit 101.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  final run 1: exit 0; log `tmp/remote/billet-mac-20261219-032819.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  final run 2: exit 0; log `tmp/remote/billet-mac-20261219-033626.log`.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 77b3f6a95444 untracked e69de29bb2d1

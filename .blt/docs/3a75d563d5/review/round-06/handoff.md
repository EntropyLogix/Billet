# Handoff: B204, round 06

## Summary

Round 06 fixes round 05 D1. The `root_hash` cache now reads Git file target
paths as bytes, as Git does: it keeps trailing spaces and, on Unix, non-UTF-8
bytes, and removes only trailing CR and LF bytes. When the target cannot be
read as Git reads it, the cache is skipped. Two new tests retarget a `GIT_DIR`
Git file from a SHA-1 store to a SHA-256 store: one for paths that differ only
in trailing spaces, one for Unix non-UTF-8 bytes. Both failed on round 05
code. The four earlier root hash tests still pass. The two final full macOS
runs pass in a row and all four Linux gates pass.

## Changes

- `src/loop/session_state.rs:164-195`: `root_hash` does not read or fill the
  cache when `git_store` returns no store.
- `src/loop/session_state.rs:197-265`: add `GitPath`; `git_store` returns
  `Option<Vec<u8>>` and returns `None` for an unknown target path; it uses
  `common_dir` through `GitPath`.
- `src/loop/session_state.rs:302-358`: add `trim_line_end` and
  `path_from_bytes`; `git_link` and `common_dir` keep trailing spaces and raw
  Unix bytes, trim only CR/LF, and return `Unknown` when the path is not valid.
- `src/loop/session_state.rs:1195-1317`: add test helpers and the tests
  `root_hash_follows_a_git_file_with_trailing_spaces` and
  `root_hash_follows_a_git_file_with_non_utf8_target`.
- Round 05 macOS zombie fix and the other round 05 work: unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: valid Git file targets keep the spaces and path bytes Git uses | `src/loop/session_state.rs:302-358` keeps raw bytes, strips the `gitdir: ` prefix and only trailing CR/LF, and resolves relative targets as Git does. Test `root_hash_follows_a_git_file_with_trailing_spaces` (`src/loop/session_state.rs:1220-1264`) uses stores `store ` (SHA-1) and `store  ` (SHA-256), rewrites the same `GIT_DIR` file, and checks both `root_hash` values against fresh `git hash-object --stdin` and that they differ. The same pattern on Unix uses stores `store\xff` and `store\xfe` in `root_hash_follows_a_git_file_with_non_utf8_target` (`src/loop/session_state.rs:1268-1317`). `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 6 tests on Linux. Both tests pass in the two final macOS logs. |
| D1: the new tests fail on round 05 code | Ran `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_with` against the saved round 05 `session_state.rs` before the fix: exit 101, both tests failed at the after-retarget `assert_eq!(after, fresh_root_hash(&root))`. Left and right values: trailing spaces `adc3173b597dab8e` and `f556a7f630c90025`; non-UTF-8 `9f851015ceb5f434` and `b6449797786ad810`. |
| D1: skip the cache when the target cannot be read as Git reads it | `path_from_bytes` (`src/loop/session_state.rs:313-322`) returns `None` for empty bytes, NUL, and non-UTF-8 bytes on non-Unix. `git_link` and `common_dir` then return `GitPath::Unknown`; `git_store` returns `None` and `root_hash` uses `root_hash_uncached` without caching (`src/loop/session_state.rs:164-195`). |
| Four earlier root hash tests still pass | `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 6 tests: the four existing tests plus the two new tests (`src/loop/session_state.rs:1041`, `1068`, `1090`, `1143`). |
| macOS non-UTF-8 test on a file system that refuses such names | On billet-mac, `fs::create_dir` for `probe\xff` returns `Os { code: 92, kind: Uncategorized, message: "Illegal byte sequence" }`; the test returns before creating the stores there. It runs on Linux and failed on round 05 code. |
| Done when: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` passes twice in a row | Logs `tmp/remote/billet-mac-20261219-024117.log` and `tmp/remote/billet-mac-20261219-024919.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both printed `exit: 0`. Suite results: unit 14, loop 81, cli 765 passed / 1 ignored, prompts 23, all 0 failed in both logs. |
| Done when: all four README gates pass on Linux | `cargo fmt --check` exit 0. `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 80, cli 801 passed / 1 ignored, prompts 23. `cargo package --locked --allow-dirty --quiet` exit 0; plain `cargo package --locked` refused because the worktree changes are not committed. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. |
| Do: Linux and Windows results unchanged | Existing tests pass on Linux; `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. For valid Git file targets the parser now matches Git on all systems; on Windows a non-UTF-8 target skips the cache, so the fresh hash is used. |

## Contract notes

## Checks run

- `cargo fmt --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 80,
  cli 801 passed / 1 ignored, prompts 23.
- `cargo package --locked --allow-dirty --quiet` (Linux): exit 0; plain
  `cargo package --locked` refused because the worktree changes are not
  committed.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`:
  exit 0.
- `cargo test --locked --quiet --bin blt-loop root_hash_follows`: 6 passed.
- New tests against round 05 `session_state.rs`:
  `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_with`
  exit 101 with both new tests failed.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  final run 1: exit 0; log `tmp/remote/billet-mac-20261219-024117.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  final run 2: exit 0; log `tmp/remote/billet-mac-20261219-024919.log`.
- Earlier full macOS runs on this host also failed 1 or 2 timing tests under
  load: logs `tmp/remote/billet-mac-20261219-021047.log`,
  `tmp/remote/billet-mac-20261219-021809.log` and
  `tmp/remote/billet-mac-20261219-023354.log`. The affected tests passed in
  both final full runs and the session limit test passed 5 isolated runs in a
  row. Recorded as B207.

## Disputed

## Unrelated problems recorded

- B207 (proposed): Fix flaky loop engine timing tests under load on macOS.

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 3174edc344a5 untracked e69de29bb2d1

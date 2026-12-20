# Handoff: B221, round 01

## Summary

Cache `root_hash` for one process with the canonical root path as the only
key. Remove the `git_store` key code and its tests. Keep the macOS zombie
process fix.

## Changes

- `src/loop/session_state.rs`: replace the store-based cache key with a
  per-process `HashMap<PathBuf, String>` keyed by the canonical root path.
  Remove `git_store` and all helpers that build the old key. Replace the
  nine tests of the old key with
  `root_hash_matches_the_uncached_value_for_each_root`.
- `src/hold.rs` and `tests/cli.rs`: unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Do 1: cache with canonical root path as the only key | `src/loop/session_state.rs:159-177`: `root_hash` canonicalizes the root, looks up `HashMap<PathBuf, String>`, calls `root_hash_uncached`, and inserts by `root`. |
| Do 2: remove `git_store` and its helpers and old-key tests | `git diff --stat`: `src/loop/session_state.rs`, 26 insertions, 1015 deletions. `grep -n "git_store\|GitPath\|append_store\|root_hash_follows" src/loop/session_state.rs` has no match. |
| Do 3: keep the hash value | `root_hash_uncached` (`src/loop/session_state.rs:179-203`) still runs `git hash-object --stdin` on the canonical root path. Test `root_hash_matches_the_uncached_value_for_each_root` (`src/loop/session_state.rs:823-835`) asserts `root_hash` equals the uncached `git hash-object` value for two roots and that the values differ. |
| Keep macOS zombie process fix and test | `git diff --stat` lists only `src/loop/session_state.rs`; `src/hold.rs:33-65` keeps the macOS `sysctl` zombie check and `tests/cli.rs:66761` keeps `mac_pid_running_ignores_zombie_child`. |
| Done when: no code for root_hash reads Git files | `root_hash` (`src/loop/session_state.rs:159-177`) and `root_hash_uncached` (`src/loop/session_state.rs:179-203`) call only `paths::canonical` and `git hash-object --stdin`; no Git file reads remain. |
| Done when: test shows root_hash equals uncached value and two roots get two values | `src/loop/session_state.rs:823-835`: `root_hash_matches_the_uncached_value_for_each_root`; `cargo test --locked --quiet` passed. |
| Done when: README gates pass on Linux | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, and `git diff --check` passed on Linux. |
| Done when: full test suite passes on macOS | Not verified: this session runs on Linux. The macOS test and fix are unchanged. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (921 passed, 1 ignored).
- `cargo +1.89 test --locked --quiet`: passed (921 passed, 1 ignored).
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b221
Branch: b221-replace-the-root-hash-cache-key-with-a-plain-per-process-cache
Fingerprint: HEAD e7fa14d863dce0a02d647f1a49497c0aca868dda diff e701a61b99fb untracked e69de29bb2d1
Change: 4faba21ead061fcf5665ef0759c5290e86e45c3d
Change base: e7fa14d863dce0a02d647f1a49497c0aca868dda
Change tree: bc8cf531003bf4497499e3a54135f40275964081

# Handoff: B204, round 03

## Summary

Round 03 fixes round 02 D1. The `root_hash` cache now keeps the Git store
identity with each hash and recomputes when the store changes at the same
canonical path. A new unit test checks the SHA-1 to SHA-256 store replacement
in one process. The remaining macOS session-limit tests now poll for the
state they check instead of one fixed wait, so the full macOS suite is stable
under load. Both full macOS runs pass in a row and all four Linux gates pass.

## Changes

- `src/loop/session_state.rs:159-312`: store env `GIT_*` values, the Git
  directory and common directory paths, their unix `dev`/`ino` (non-unix
  creation time), and the contents of `config` and `config.worktree` with each
  cached hash. A cache hit needs the same store value; otherwise call
  `git hash-object --stdin` again. `root_hash_uncached` is unchanged.
- `src/loop/session_state.rs:937-982`: add `fresh_root_hash` and the unit test
  `root_hash_follows_a_replaced_git_store`.
- `tests/cli.rs:13945-13977`: add `cruise_wait_until_parts`; keep
  `cruise_wait_until` as a wrapper.
- `tests/cli.rs`: poll with `cruise_wait_until` in
  `loop_engine_session_limit_waits_then_starts` (60808),
  `takes_next_agent` (61067), `waiting_takes_no_parallel_place` (61141),
  `started_issue_waiting_frees_place` (61299) and
  `keeps_busy_agent_for_round` (61512). Use `work_wait_until` in
  `work_waits_then_starts` (61225) and `counts_manual_session_start` (61369).
  Negative "waits for a free place" checks use the last output of the poll.
- `src/hold.rs` and the rest of `tests/cli.rs`: unchanged from round 02.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Make the shared cache give the current Git hash when a different Git store takes the same canonical path | `src/loop/session_state.rs:164-312`: cache key includes `git_store(&root)` (env, git dir and common dir identity, config contents) and only returns the cached hash when the store value matches. `src/loop/session_state.rs:957-982` test does: `git init -q --object-format=sha1`, call `root_hash`, assert equals a fresh `git hash-object --stdin`; move `.git` out; `git init -q --object-format=sha256` at the same path; call `root_hash` again, assert equals a fresh `git hash-object --stdin` on the canonical path and differs from the first value. Passes on Linux and macOS; both full mac logs show `test session_state::tests::root_hash_follows_a_replaced_git_store ... ok`; Linux loop suite is 75 passed (was 74). |
| Done when: final worktree passes two macOS runs in a row | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` run twice in a row with no `CLEAN=1`: logs `tmp/remote/billet-mac-20261219-002200.log` and `tmp/remote/billet-mac-20261219-003006.log`. Both headers: `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both printed `exit: 0`. Both have 0 failed in all 7 suites: unit 14, loop 76, cli 765 passed / 1 ignored, prompts 23. Run 2 started 6 s after run 1 ended. |
| Done when: all four README gates on Linux | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0; `cargo +1.89 test --locked --quiet` exit 0. Logs: `tmp/b204-r03-final-test.log`, `tmp/b204-r03-final-test-189.log`. Both test logs: unit 14, loop 75, cli 801 passed / 1 ignored, prompts 23. |
| Do: macOS startup fix kept; Linux and Windows results unchanged | Round 02 cache and `src/hold.rs` mac zombie check are kept; `src/loop/session_state.rs:164-312` returns the same hash value and only invalidates on a changed store. Linux counts are the round 02 counts plus the new loop unit test (loop 75, cli 801/1 ignored, unit 14, prompts 23). `cargo check --locked --tests --target x86_64-pc-windows-msvc` exit 0; log `tmp/b204-r03-win-check.log`. |
| Do: macOS-only zombie test (round 02) | Unchanged; both full mac logs show `test mac_pid_running_ignores_zombie_child ... ok`. `src/hold.rs:33-65`; test at `tests/cli.rs:66112-66125`. |
| macOS session-limit tests stable under load | Under full-suite load the remaining single fixed-wait tests expired before the next state; the old path-only cache also failed one on mac during a diagnosis run. Polling follows the round 01 pattern. Targeted mac run `cargo test --locked --test cli loop_engine_session_limit`: 16 passed, 0 failed, 30.79 s, log `tmp/remote/billet-mac-20261219-002119.log`. Both full mac logs show all 16 `loop_engine_session_limit_*` tests ok. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 75,
  cli 801 passed / 1 ignored, prompts 23; log
  `/config/workspace/Billet/tmp/b204-r03-final-test.log`.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; same counts; log
  `/config/workspace/Billet/tmp/b204-r03-final-test-189.log`.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc`: exit 0;
  log `/config/workspace/Billet/tmp/b204-r03-win-check.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 1: exit 0; log `tmp/remote/billet-mac-20261219-002200.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 2: exit 0; log `tmp/remote/billet-mac-20261219-003006.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked --test cli loop_engine_session_limit'`:
  exit 0, 16 passed; log `tmp/remote/billet-mac-20261219-002119.log`.
- `cargo test --locked root_hash_follows_a_replaced_git_store` (Linux):
  pass; covered in the full suites above.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 7982d586fa5f untracked e69de29bb2d1

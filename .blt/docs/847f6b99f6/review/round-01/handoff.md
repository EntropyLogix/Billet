# Handoff: B259, round 01

## Summary

Fixed all three tests that failed on macOS (`billet-mac`) and one more test with the same `PATH` overwrite pattern. All three tests pass on `billet-mac`, test 3 passes 20 times in a row on `billet-mac`, and all README gates pass on Linux (`stable` and `1.89`).

## Changes

- [src/loop/usage.rs](file:///config/workspace/Billet-b259/src/loop/usage.rs#L1928-L1946): In `usage_limit_keeps_recorded_deadline_on_replay`, replaced `touch -d @1797753600` (and its `#[cfg(unix)]` guard) with `fs::File::options().write(true).open(&log_mtime).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(recorded).unwrap())).unwrap()`.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L22412-L22416): In `loop_work_engine_saves_a_real_failed_launch_after_info`, changed `wait_until` to wait for `state.join("sessions/02/info").is_file()`, then assert `sessions/01/engine_done` exists and `sessions` has 2 entries.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L80005-L80012): In `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`, prepended `fake_git_dir` to `fake_command`'s own `PATH` (from `get_envs()`) instead of overwriting `PATH` with `std::env::var_os("PATH")`.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L79090-L79097): In `loop_navigator_shared_refuses_when_git_fails` (same case group as test 2), removed the outer `std::env::var_os("PATH")` read and prepended `bin_dir` to `cmd`'s own `PATH` (from `get_envs()`).

### Cause of test 3

In commit `b9159faf`, `launch_session` (`src/loop/session.rs:1368-1425`) started calling `write_supervised_file` (`src/loop/session.rs:1398`) and `session_state::lock_session_live` (`src/loop/session.rs:1403`) before `launch_session_at` (`src/loop/session.rs:1410`), which creates `questions/`, `tmp`, and `sid` and then writes `info` (`src/loop/session.rs:1530`). Because `new_session_dir` creates `sessions/02` first (`src/loop/session.rs:1322`) to reserve the number atomically, `sessions/` already has 2 entries before `sessions/02/info` exists.

Engine readers handle a session directory without `info`:
- `session_state::session_dirs` (`src/loop/session_state.rs:896`) filters by `path.join("info").is_file()`.
- `session_state::waiting_sessions` (`src/loop/session_state.rs:1307`) filters by `dir.join("info").is_file()`.
- `src/loop/sync.rs:724` skips directories without `info`.
- `src/loop/receive/preflight.rs:869` skips directories without `info`.
- `active_agent_sessions` (`src/loop/session_state.rs:104-134`) treats a directory with files and no `info` as active so launch concurrency stays safe.
- No code deletes `info` while keeping the directory; `launch_session` only removes the directory on failure when `info` was not written (`src/loop/session.rs:1422-1424`).

The fault is in the test: `tests/cli.rs:22412` waited only for `fs::read_dir(state.join("sessions")).count() == 2` and then immediately asserted `state.join("sessions/02/info").is_file()`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Test 1 fails before fix on `billet-mac` | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b259 "cargo test --locked -- --nocapture usage::tests::usage_limit_keeps_recorded_deadline_on_replay ..."` -> exit 101, `touch: out of range or illegal time specification: YYYY-MM-DDThh:mm:SS[.frac][tz]`, panic at `src/loop/usage.rs:1931:13` (`tmp/remote/billet-mac-20261222-101325.log`). |
| Test 1 passes after fix on `billet-mac` | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b259 ...` -> `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 91 filtered out; finished in 0.00s` (`tmp/remote/billet-mac-20261222-102005.log`). |
| Test 2 fails before fix on `billet-mac` | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b259 'cargo test --locked --test cli -- --nocapture loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit loop_navigator_shared_refuses_when_git_fails; ...'` -> exit 101, `blt-loop: the blt on PATH at /opt/homebrew/bin/blt is 1.5.2, older than the skill 1.5.5` at `tests/cli.rs:80013:5` (`tmp/remote/billet-mac-20261222-101412.log`). |
| Test 2 case group audit | Scanned `tests/cli.rs` and `tests/loop_prompts.rs` for `std::env::var("PATH")`, `var_os("PATH")`, `env("PATH"`, and `Command::new(...)`. Only `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` (`tests/cli.rs:80005-80010`) and `loop_navigator_shared_refuses_when_git_fails` (`tests/cli.rs:79071,79094-79097`) overwrote a command's `PATH` with the outer `PATH`. |
| Test 2 and sibling pass after fix on `billet-mac` | `cargo test --locked --test cli -- loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit loop_navigator_shared_refuses_when_git_fails` -> `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 895 filtered out; finished in 3.33s` (`tmp/remote/billet-mac-20261222-102005.log`). |
| Test 3 before fix on `billet-mac` | Not reproduced in standalone runs: 10/10 solo (`billet-mac-20261222-101412.log`), 20/20 solo (`billet-mac-20261222-101558.log`), and 12/12 parallel (`billet-mac-20261222-101901.log`) passed before the fix; cause is proven by code inspection of `src/loop/session.rs:1322,1398,1403,1410,1530` and `tests/cli.rs:22412-22418` (window widened under full-suite load on macOS). |
| Test 3 passes 20x in a row on `billet-mac` | Loop of 20 `--exact loop_work_engine_saves_a_real_failed_launch_after_info` runs on `billet-mac` -> exit 0, `test3 ok 1/20` through `test3 ok 20/20` (`tmp/remote/billet-mac-20261222-102005.log`). |
| README gates pass on Linux | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked --quiet` ok; `cargo +1.89 test --locked --quiet` ok. |

## Contract notes

## Checks run

- `billet-mac`: `tmp/remote-test.sh billet-mac /config/workspace/Billet-b259` -> exit 0 (`tmp/remote/billet-mac-20261222-102005.log`):
  - `usage::tests::usage_limit_keeps_recorded_deadline_on_replay`: `1 passed; 0 failed`
  - `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` and `loop_navigator_shared_refuses_when_git_fails`: `2 passed; 0 failed`
  - `loop_work_engine_saves_a_real_failed_launch_after_info`: `20/20` passed in a row
- Linux (`/config/workspace/Billet-b259`):
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
  - `cargo test --locked --quiet` -> exit 0 (`14` lib/main, `0` blt, `91` blt-loop, `942` cli passed with `1` ignored, `23` loop_prompts, `0` test_paths, `0` doc)
  - `cargo +1.89 test --locked --quiet` -> exit 0 (`14` lib/main, `0` blt, `91` blt-loop, `942` cli passed with `1` ignored, `23` loop_prompts, `0` test_paths, `0` doc)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b259
Branch: b259-fix-tests-that-fail-on-macos
Fingerprint: HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff 91b1e9650b76 untracked e69de29bb2d1

# Handoff: B204, round 01

## Summary

On macOS, cruise starts no session within the 1 s test wait and prints
`waits for a free place`. The cause is slow process start on macOS, made
large by many redundant subprocesses: `root_hash` ran `git hash-object` on
every `SessionState::new` call, and one test did 768 `git hash-object`
spawns. Fix: cache `root_hash` per process. Also make `pid_running` on
macOS ignore zombie processes, and make the test helpers find processes on
macOS with `sysctl` instead of Linux `/proc` and `ps eww` env. Scale test
waits and sleeps on macOS only.

## Changes

- `src/loop/session_state.rs`: memoize `root_hash` per process. The hash
  value is the same as before on all systems; only the number of `git`
  spawns falls.
- `src/hold.rs`: on macOS, `pid_running` checks
  `proc_pidinfo(PROC_PIDT_SHORTBSDINFO)` and returns false for a zombie
  (`SZOMB`), as Linux does with `/proc/{pid}/stat`. Linux and Windows code
  paths are unchanged.
- `tests/cli.rs`:
  - `mac_proc_args_env` reads args and env with `sysctl(KERN_PROCARGS2)`
    on macOS.
  - `process_args`, `tagged_test_pids`, `engine_pids` use it on macOS;
    Linux still reads `/proc`. Test cleanup and engine kills now work on
    macOS.
  - `scaled_test_env` multiplies small loop waits and cruise sleeps by 4
    on macOS only; off macOS it returns the value unchanged.
  - `loop_engine_session_limit_above_one_runs_two_then_waits` and
    `loop_engine_session_limit_usage_mark_ends_with_round` poll with
    `cruise_wait_until` instead of one fixed wait call.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Do: find why cruise on macOS counts a place as busy | `strace -f -e trace=execve` on Linux `loop_engine_session_limit_waits_then_starts`: 768 successful `git hash-object` execs before the fix, 39 after the `root_hash` cache. On billet-mac, 50 `git hash-object` runs took 0.45 s and 20 `blt-loop --version` runs took 0.43 s; on Linux they took 0.054 s and 0.016 s. The driver tick therefore passed the 1 s `BLT_LOOP_WAIT` before any session started, and the table showed `waits for a free place`. |
| Do: mac process liveness sees zombies | `src/hold.rs` `pid_running` has a `#[cfg(target_os = "macos")]` check of `pbi_status` from `proc_pidinfo(PROC_PIDT_SHORTBSDINFO)` equal to `SZOMB` (5); on Linux the existing `/proc/{pid}/stat` check is unchanged. Not separately probed with a zombie on mac, but the full mac suite passed with it. |
| Do: no change on Linux and Windows | `root_hash` returns the same value (cache only); `pid_running` mac branch is cfg-gated; `scaled_test_env` returns its input unchanged when `target_os` is not macOS; Linux gates below pass. |
| Done when: mac full suite passes | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`: exit 0; cli `764 passed; 0 failed; 1 ignored`, prompts `23 passed`, unit `14`, loop `75`; log `/config/workspace/Billet/tmp/remote/billet-mac-20261218-212158.log`. Ran with worktree changes, not `CLEAN=1`; a `CLEAN=1` run needs a commit and the person did not ask to commit. |
| Done when: README gates on Linux | `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0; cli `801 passed; 0 failed; 1 ignored`, prompts `23 passed`; log `/config/workspace/Billet/tmp/b204-linux-full2.log`. |
| Tests made stable on macOS | `cargo test --locked --test cli loop_engine_session_limit` on billet-mac after the fix: `16 passed; 0 failed` in 30.64 s (log `/config/workspace/Billet/tmp/remote/billet-mac-20261218-210054.log` was with 4x scaling and before polling; the full mac log above includes the polling edits). `loop_engine_session_wait_takes_the_stop_block_that_is_being_written` passed alone on mac earlier (log `/config/workspace/Billet/tmp/remote/billet-mac-20261218-204836.log`). |

## Contract notes

## Checks run

- `cargo fmt --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; 801 passed, 1 ignored,
  prompts 23 passed.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  (macOS, worktree changes): exit 0; 764 passed, 1 ignored, prompts 23
  passed; log `tmp/remote/billet-mac-20261218-212158.log`.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 19d44658092e untracked e69de29bb2d1

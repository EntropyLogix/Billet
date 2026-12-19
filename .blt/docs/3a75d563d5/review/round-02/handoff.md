# Handoff: B204, round 02

## Summary

Round 02 fixes the three changes from round 01. `pid_running` on macOS now
uses `sysctl` with `KERN_PROC_PID` and checks `p_stat == SZOMB`; the earlier
`proc_pidinfo` check did not see zombies on macOS. A new macOS-only test
makes a zombie child and checks `pid_running` is false for it and true for a
live process. Both full mac runs pass in a row, and all four README gates
pass on Linux.

## Changes

- `src/hold.rs`: replace the macOS `proc_pidinfo(PROC_PIDT_SHORTBSDINFO)`
  check with `sysctl(CTL_KERN, KERN_PROC, KERN_PROC_PID)` and return false
  when `p_stat` (offset 36) is `SZOMB` (5). Linux and Windows code paths are
  unchanged.
- `tests/cli.rs`: add `#[cfg(target_os = "macos")]` test
  `mac_pid_running_ignores_zombie_child` and its `sysctl` helper
  `mac_process_status`. No code change on Linux or Windows.
- `src/loop/session_state.rs`: unchanged from round 01 (shared same-value
  `root_hash` cache, now allowed by the contract).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Do: find why cruise on macOS counts a place as busy and fix it | Round 01 cause: slow mac process start plus many redundant `git hash-object` spawns from `root_hash`; the cache at `src/loop/session_state.rs:159-200` keeps the same value and cuts the spawns. Round 02 fix for liveness: a probe on billet-mac showed `proc_pidinfo(PROC_PIDT_SHORTBSDINFO)` returns 0 with `errno=3` for a zombie while `kill(pid, 0)` returns 0, and `sysctl` returns `p_stat=5` (`SZOMB`). `src/hold.rs:33-65` now uses `sysctl` and returns false for `SZOMB`. |
| Do: Linux and Windows keep the same results; shared same-value cache may change `git hash-object` calls | `root_hash` returns the same value with an in-process cache only (`src/loop/session_state.rs:159-200`). Linux suite counts unchanged: unit 14, loop 74, cli 801 passed, 1 ignored, prompts 23. `cargo check --locked --tests --target x86_64-pc-windows-msvc` exit 0. The mac check is `#[cfg(target_os = "macos")]`. |
| Do: macOS-only zombie test | `tests/cli.rs:66028-66077`: `#[cfg(target_os = "macos")]` test `mac_pid_running_ignores_zombie_child` asserts `billet::hold::pid_running` is true for the live test pid, spawns `/usr/bin/true`, waits until `mac_process_status` reports `SZOMB` (5), asserts `pid_running` is false for the zombie child, then reaps it. Passes on billet-mac: targeted log `tmp/remote/billet-mac-20261218-220631.log` (1 passed, 0 failed, exit 0); both full mac logs pass it (cli 765 passed, 1 ignored, was 764 passed before). Fails on billet-mac when the macOS `SZOMB` block is removed: log `tmp/remote/billet-mac-20261218-220641.log` (`FAILED`, exit 101). Not compiled on Linux: cli stays 801 passed, 1 ignored. |
| Done when: two full mac runs in a row with worktree changes | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`, no `CLEAN=1`, run twice in a row: logs `tmp/remote/billet-mac-20261218-221230.log` and `tmp/remote/billet-mac-20261218-222056.log`. Both have header `code: c80d774 + worktree changes`, exit 0, and 0 failed in all suites: unit 14, loop 75, cli 765 passed/1 ignored, prompts 23. |
| Done when: all four README gates on Linux | All four exit 0; see Checks run. |
| D1: two full mac logs in a row | The two full mac logs above; both headers, exit 0 and zero failed tests checked. |
| D2: macOS-only zombie test proof | Test above; passes on mac with the code and fails on the mutant without the `SZOMB` check (`tmp/remote/billet-mac-20261218-220641.log`). |
| D3: list all four README gates | See Checks run. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo test --locked` (Linux): exit 0; unit 14, loop 74, cli 801
  passed/1 ignored, prompts 23; log `/config/workspace/Billet/tmp/b204-gate-test.log`.
- `cargo +1.89 test --locked` (Linux): exit 0; same counts; log
  `/config/workspace/Billet/tmp/b204-gate-test-189.log`.
- `cargo clippy --locked --all-targets -- -D warnings` (Linux): exit 0.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 1 (macOS, worktree changes): exit 0; unit 14, loop 75, cli 765
  passed/1 ignored, prompts 23; log `tmp/remote/billet-mac-20261218-221230.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'`
  run 2 (macOS, worktree changes): exit 0; same counts; log
  `tmp/remote/billet-mac-20261218-222056.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked --test cli mac_pid_running_ignores_zombie_child'`
  (macOS): exit 0, 1 passed; log `tmp/remote/billet-mac-20261218-220631.log`.
- Same targeted command with the macOS `SZOMB` block removed (macOS):
  exit 101, `mac_pid_running_ignores_zombie_child ... FAILED`; log
  `tmp/remote/billet-mac-20261218-220641.log`.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc`: exit 0.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff a667221212da untracked e69de29bb2d1

# Handoff: B181, round 01

## Summary

Fixed the `output_with_limit` cleanup so `output_with_limit_stops_child_that_keeps_stdout_open` stops a new-group child on billet-mac (macOS 26.6.2). Each command run by `output_with_limit` now gets its own session, and `stop_processes` also collects processes by session ID with `getsid`.

## Changes

- `tests/cli.rs`: `output_with_limit` starts the command in a new session through `setsid` in `pre_exec` instead of only setting a process group.
- `tests/cli.rs`: added `session_pids`, which lists pids with `ps -A -o pid=` and checks `getsid`; `stop_processes` adds those pids to its kill tree before `SIGTERM` and before `SIGKILL`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Cause | On billet-mac (`sw_vers -productVersion` -> `26.6.2`, `uname -m` -> `arm64`, `which setsid` -> `setsid not found`), the test uses the bash `set -m` case. `ps -o pid=,ppid=,pgid=,stat=,command= -p <child>` showed `ppid 1`, own `pgid`; `ps eww -A -o pid=,command=` and `ps eww -o pid=,command= -p <child>` did not show `BLT_TEST_PROC_TAG`, and `KERN_PROCARGS2` returned no environment for the child. After the main shell exited, `descendant_pids` had no link to the reparented child and `tagged_processes` found nothing, so `stop_processes` never killed the child or its new group. |
| Done when 1: 5 of 5 on billet-mac | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b181 "for i in 1 2 3 4 5; do ... cargo test --locked --test cli output_with_limit_stops_child_that_keeps_stdout_open ...; done"` -> 5 runs `test result: ok. 1 passed; 0 failed`, exit 0, log `tmp/remote/billet-mac-20261217-055141.log`. Full remote `tmp/remote-test.sh billet-mac /config/workspace/Billet-b181` -> `584 passed; 0 failed`, exit 0, log `tmp/remote/billet-mac-20261217-055327.log`. |
| Done when 1: Linux and CI paths | `cargo test --locked --test cli output_with_limit_stops_child_that_keeps_stdout_open` -> `1 passed; 0 failed` on Linux. The test and its helpers are `#[cfg(unix)]`, so the Windows build is unchanged; CI was not run in this session. |
| Done when 2: cause in handoff | The Cause row and Summary give the cause and the fix. |
| Done when 3: README gates | `cargo fmt --check` -> exit 0. `cargo clippy --locked --all-targets -- -D warnings` -> exit 0. `cargo test --locked` -> all suites ok, including `tests/cli.rs` `621 passed; 0 failed; 1 ignored` and `tests/loop_prompts.rs` `23 passed; 0 failed`. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b181` (full suite, passed)
- 5 runs of `cargo test --locked --test cli output_with_limit_stops_child_that_keeps_stdout_open` on billet-mac via `tmp/remote-test.sh billet-mac /config/workspace/Billet-b181`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b181
Branch: b181-stop-a-new-group-test-child-on-billet-mac-in-output-with-limit
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff 532dec2e777d untracked e69de29bb2d1
Change: 30570c378301884cec3878facec7e84d6b2beb74
Change base: 473ed1dc807b7183a028f6142441152c9b81c999
Change tree: e6e46f1ddb39a51b4c7e310638f071fa585b6e53

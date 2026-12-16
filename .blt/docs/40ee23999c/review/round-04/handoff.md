# Handoff: B164, round 04

## Summary

Cleanup now kills tagged descendants that leave the parent group, and all test waits after a timeout are bounded. Snapshot call waits are bounded with the same cleanup, and the wrapper test uses installed Git.

## Changes

- `tests/cli.rs`: `output_with_limit` adds a unique `BLT_TEST_PROC_TAG` to the child, scans `/proc` or `ps eww` for tagged processes during cleanup, and stops the process group, descendants, and tagged processes with bounded waits. Post-timeout input, output, and child waits have a 2s limit.
- `tests/cli.rs`: `output_with_limit_stops_child_that_keeps_stdout_open` keeps the same-group case and adds a new-group case with `setsid`, or `bash -c 'set -m'` when `setsid` is missing.
- `tests/cli.rs`: `receive_git_wrapper_runs_real_git_without_dirname` symlinks installed Git into a `PATH` with no `dirname` and compares wrapper output with direct `git --version`.
- `tests/loop_prompts.rs`: `exec_call` uses `run_call` with a 30s `RECEIVE_TEST_LIMIT` and process-group/tagged cleanup, for calls with or without input.
- `tests/loop_prompts.rs`: `run_call_stops_hanging_process_tree` checks both the no-input and input paths with a 500ms limit and asserts the child is gone.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | `tests/cli.rs:32959` `receive_git_wrapper_runs_real_git_without_dirname`: `PATH` has only `rbin` and a directory with a symlink to installed Git; asserts success, stdout equal to direct `git --version`, and empty stderr. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 2 | `tests/cli.rs:33004` `receive_git_wrapper_refuses_to_run_itself` and `tests/cli.rs:33029` `receive_git_wrapper_searches_current_dir_for_empty_path_entries`: wrapper-only `PATH` exits 126 with the self-match error; empty `PATH` entries still find a real Git. The same command passed 3 tests. |
| 3 | `tests/cli.rs:33104` `output_with_limit_stops_child_that_keeps_stdout_open` covers same-group and new-group children that hold stdout open after the parent exits 0; asserts timeout error, elapsed 500ms..5s, and child gone. `cargo test --quiet --locked --test cli output_with_limit_stops_child_that_keeps_stdout_open -- --exact` passed in 1.07s. `tests/cli.rs:40858` `loop_receive_take_timeouts` passed in 5.29s. `tests/loop_prompts.rs:975` `run_call_stops_hanging_process_tree` covers both input paths; passed in 1.10s. A temp-copy probe set `RECEIVE_TEST_LIMIT` to 2s and wrote a hanging shell at `home/loop/bin/loop` in `receive/take-accepted`: `loop_prompts` failed with `receive/take-accepted: receive/take-accepted call 0: call did not finish within 2s`, and both recorded PIDs were gone. |
| 4 | README gates: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` all exited 0. Default and 1.89 test runs each passed 574 tests with 1 ignored. |
| D1 | `tests/cli.rs:139` `tagged_processes` finds `BLT_TEST_PROC_TAG` processes with `/proc` on Linux or `ps eww` elsewhere; `tests/cli.rs:178` `stop_processes` kills groups, descendants, and tagged processes, then waits with limits; `tests/cli.rs:283` `wait_thread_finished` bounds post-timeout joins in `output_with_limit` at `tests/cli.rs:291`. The test at `tests/cli.rs:33104` passes both cases. |
| D2 | `tests/loop_prompts.rs:132` sets the 30s `RECEIVE_TEST_LIMIT`; `tests/loop_prompts.rs:316` `run_call` uses process groups, tagged cleanup, and bounded thread joins; `tests/loop_prompts.rs:641` `exec_call` always calls it at line 657, with or without stdin. The temp-copy hang probe failed at the 2s limit and left neither process running; the no-input path is covered by `tests/loop_prompts.rs:975`. |
| D3 | `tests/cli.rs:32959`: the test no longer writes an argument recorder; it links installed Git and checks status, its stdout, and empty stderr. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings` passed.
- `cargo test --quiet --locked` passed: 574 passed, 1 ignored.
- `cargo +1.89 test --quiet --locked` passed: 574 passed, 1 ignored.
- `cargo package --locked --quiet` passed.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b164
Branch: b164-stop-the-receive-git-test-wrapper-from-running-itself
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff c19f3c723762 untracked e69de29bb2d1

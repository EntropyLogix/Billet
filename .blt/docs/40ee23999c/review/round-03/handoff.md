# Handoff: B164, round 03

## Summary

Kept the test deadline active until input and output finish, and applied bounded waits with process cleanup to every direct receive test command and custom receive wait.

## Changes

- `tests/cli.rs`: `output_with_limit` now limits the whole wait for process exit, stdin write, and stdout/stderr readers; on expiry it stops the process group and its children and fails even if the parent already exited with code 0.
- `tests/cli.rs`: `output_with_limit_stops_child_that_keeps_stdout_open` covers a parent that exits 0 while a child keeps stdout open; it checks the timeout failure, elapsed time, and that the child is gone.
- `tests/cli.rs`: every direct `receive_command` or `receive_command_in` call uses `output_with_limit` with the 30s `RECEIVE_TEST_LIMIT`; the custom signal tests use process groups, bounded waits, and `stop_test_processes` or `wait_test_child` cleanup.
- Kept the wrapper path checks and the push deadline test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | `tests/cli.rs:32849` `receive_git_wrapper_runs_real_git_without_dirname`: `PATH` has no `dirname` or `basename`; asserts success, empty stderr, and real git args `--version`. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 2 | `tests/cli.rs:32893` `receive_git_wrapper_refuses_to_run_itself` and `tests/cli.rs:32918` `receive_git_wrapper_searches_current_dir_for_empty_path_entries`: a wrapper-only `PATH` exits 126 with the self-match error; trailing and empty `PATH` entries run git in the current directory or report the wrapper. The same command passed 3 tests. |
| 3 | `tests/cli.rs:40728` `loop_receive_take_timeouts`: the push child `sleep 30` is killed at the 1s limit; asserts timeout error, elapsed 500ms..2500ms, child gone, and clean lock, work dir, and worktrees. `cargo test --quiet --locked --test cli loop_receive_take_timeouts -- --exact` passed in 6.40s. `tests/cli.rs:32993` also checks the test helper timeout and leaves no child. A forced hang probe (copy with receive spawning `sleep 120`, both PIDs written, test limit 3s) made `loop_receive_state_dir_path_boundary` fail in 3.23s with `receive did not finish within 3s`; both PIDs were gone. |
| 4 | README gates: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` all exited 0. Default and 1.89 test runs each passed 573 tests with 1 ignored. |
| D1 | `tests/cli.rs:209` `output_with_limit` checks process status, stdin writer completion, and stdout/stderr reader completion before returning; on timeout it calls `stop_test_processes` and panics after joining the readers. `tests/cli.rs:32993` `output_with_limit_stops_child_that_keeps_stdout_open`: the shell exits 0 while its `sleep 30` child holds stdout open; asserts the panic message `did not finish within 500ms`, elapsed 500ms..5s, and the child PID is gone. `cargo test --quiet --locked --test cli output_with_limit_stops_child_that_keeps_stdout_open -- --exact` passed in 0.52s. |
| D2 | `tests/cli.rs:188` sets `RECEIVE_TEST_LIMIT` to 30s; `tests/cli.rs:32658` `Fork::receive` and the direct receive calls at `tests/cli.rs:34213,36055,36855,37049,40623,41070,41080,41153,41161` use `output_with_limit`. The custom waits in `tests/cli.rs:35897` and `tests/cli.rs:40962` use process groups, deadlines, and `stop_test_processes`/`wait_test_child` cleanup. In a forced-hang copy with the helper limit set to 3s, `loop_receive_state_dir_path_boundary` failed after 3.23s and the receive and child PIDs were gone; `loop_receive_audit_only_signal_cleans_up_worktree_and_lock` failed after 3.23s and `loop_receive_signal_during_take_cleans_up` failed after 3.25s, with both PIDs gone in each case. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings` passed.
- `cargo test --quiet --locked` passed: 573 passed, 1 ignored.
- `cargo +1.89 test --quiet --locked` passed: 573 passed, 1 ignored.
- `cargo package --locked --quiet` passed.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b164
Branch: b164-stop-the-receive-git-test-wrapper-from-running-itself
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff 9201139820d5 untracked e69de29bb2d1

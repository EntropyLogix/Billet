# Handoff: B164, round 02

## Summary

Fixed the receive git wrapper for empty `PATH` entries and added bounded test waits with process cleanup.
Added checks for path lookup errors, empty `PATH` entries, and the push timeout deadline.

## Changes

- `tests/cli.rs`: the `RECEIVE_GIT` wrapper reads every `PATH` field with shell expansion, maps empty fields to `.`, keeps the self-match error, and exits 126 when it finds itself.
- `tests/cli.rs`: `output_with_limit` and `stop_test_processes` limit wrapper and receive test commands to 5s and 30s, kill the process tree when the limit expires, and fail the test.
- `tests/cli.rs`: three wrapper tests cover no-`dirname` lookup with an empty stderr check, the self-match error, and trailing or empty `PATH` entries.
- `tests/cli.rs`: the push timeout test checks completion near the 1s configured limit and keeps the child-gone check.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | `tests/cli.rs:32815` `receive_git_wrapper_runs_real_git_without_dirname`: `PATH` has no `dirname` or `basename`; asserts success, empty stderr, and real git args `--version`. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 2 | `tests/cli.rs:32859` `receive_git_wrapper_refuses_to_run_itself` and `tests/cli.rs:32884` `receive_git_wrapper_searches_current_dir_for_empty_path_entries`: a wrapper-only `PATH` exits 126 with the self-match error; `PATH="$rbin:"` and empty `PATH` run git in the current directory. The same command passed. |
| 3 | `tests/cli.rs:40646` `loop_receive_take_timeouts`: the push child `sleep 30` is killed at the 1s limit; asserts timeout error, elapsed 500ms..2500ms, child gone, and clean lock, work dir, and worktrees. `cargo test --quiet --locked --test cli loop_receive_take_timeouts -- --exact` passed in 6.67s. |
| 4 | README gates: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, and `cargo package --locked --quiet` all exited 0. Default and 1.89 test runs each passed 572 tests with 1 ignored. |
| D1 | `tests/cli.rs:186` `output_with_limit` and `tests/cli.rs:134` `stop_test_processes` set limits of 5s for wrapper tests and 30s for `Fork::receive`. Forced probes: a wrapper hang failed in 5.40s with `did not finish within 5s` and left no wrapper process; a receive hang (deadline +3600s, temporary 3s limit) failed in 3.25s with no test or child process left. |
| D2 | `tests/cli.rs:32346` the wrapper walks every `PATH` field, including trailing and empty entries; `tests/cli.rs:32884` passed the 3 wrapper tests and failed when the wrapper uses the old `for d in $PATH` loop (probe exited 126). |
| D3 | `tests/cli.rs:40722` asserts push timeout elapsed is 500ms..2500ms. A temporary +3s deadline probe failed at this assertion with 4.011s. |
| D4 | `tests/cli.rs:32847` asserts empty stderr on the small `PATH`. A temporary `own=$(basename "$0")` probe failed at this assertion with `basename: not found`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings` passed.
- `cargo test --quiet --locked` passed: 572 passed, 1 ignored.
- `cargo +1.89 test --quiet --locked` passed: 572 passed, 1 ignored.
- `cargo package --locked --quiet` passed.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b164
Branch: b164-stop-the-receive-git-test-wrapper-from-running-itself
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff 8034e6fd3f40 untracked e69de29bb2d1

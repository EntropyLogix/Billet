# Handoff: B164, round 06

## Summary

Round 06 fixes round 05 D1 and D2. The wrapper test finds installed Git with a shell-style execute access check and skips non-runnable mode `001` files. The wrapper skips directories named `git`, and the wrapper test puts one before installed Git.

## Changes

- `tests/cli.rs`: `executable_file` checks a regular file with `access(X_OK)`; `receive_git_wrapper_runs_real_git_without_dirname` uses it to find installed Git.
- `tests/cli.rs`: the `RECEIVE_GIT` wrapper checks `[ -x "$candidate" ] && [ ! -d "$candidate" ]`.
- `tests/cli.rs`: `receive_git_wrapper_runs_real_git_without_dirname` adds a searchable directory named `git` between the wrapper and installed Git in `PATH`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:32958` `executable_file` requires a regular file and `access(path, X_OK) == 0`; `tests/cli.rs:32986` uses it for the installed Git lookup. As user `abc`, a `PATH` with a user-owned mode `001` `git` file first made `/bin/sh -c 'command -v git'` print `/usr/bin/git`; `cargo test --quiet --locked --test cli receive_git_wrapper_runs_real_git_without_dirname -- --exact` passed. |
| D2 | `tests/cli.rs:32512` skips candidates that are directories. `tests/cli.rs:32979` `receive_git_wrapper_runs_real_git_without_dirname` puts `dir-bin/git` as a searchable directory after the wrapper directory and before installed Git; the test asserts success, stdout equal to `git --version`, and empty stderr. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 1 | `tests/cli.rs:32979`: `PATH` has no `dirname`; the test runs the wrapper and asserts real Git output, matching stdout, and empty stderr. The 3 wrapper tests and full suite passed. |
| 2 | `receive_git_wrapper_refuses_to_run_itself` and `receive_git_wrapper_searches_current_dir_for_empty_path_entries` passed in the 3 wrapper tests. |
| 3 | Unchanged: `output_with_limit_stops_child_that_keeps_stdout_open`, `loop_receive_take_timeouts`, and `run_call_stops_hanging_process_tree` passed in both full suites. |
| 4 | README gates all exited 0: see Checks run. |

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
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff 9d6a58d45a8d untracked e69de29bb2d1
Change: 0585435f480597d9bb25e01494bd85f249fd0163
Change base: 4069546ac16e02baccc40974bd13d2ef55cce36e
Change tree: 031a62ae97e219d35b1b7247c7e7084278c3e6b1

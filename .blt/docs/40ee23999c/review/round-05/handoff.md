# Handoff: B164, round 05

## Summary

Round 05 follows the navigator note: D1 and D2 are dropped. From D3, the installed Git check now skips non-executable `git` files like normal shell `PATH` lookup, and the wrapper test puts a non-executable `git` before installed Git.

## Changes

- `tests/cli.rs`: `receive_git_wrapper_runs_real_git_without_dirname` finds the installed `git` only among regular files with an execute bit, and adds a `blocked-bin/git` non-executable file between the wrapper directory and the installed Git directory in `PATH`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D3 | `tests/cli.rs:32959` `receive_git_wrapper_runs_real_git_without_dirname`: the `git` lookup uses `fs::metadata` and requires `is_file()` and `mode() & 0o111 != 0`; `PATH` is `rbin:blocked-bin:real-bin` where `blocked-bin/git` is non-executable. The test passes and confirms the wrapper still runs real Git with no `dirname`, matching stdout and empty stderr. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 1 | `tests/cli.rs:32959`: the wrapper runs real Git with a `PATH` that has no `dirname`, and the new `blocked-bin` entry is skipped. `cargo test --quiet --locked --test cli receive_git_wrapper` passed 3 tests. |
| 2 | Unchanged from round 04: `receive_git_wrapper_refuses_to_run_itself` and `receive_git_wrapper_searches_current_dir_for_empty_path_entries` passed in the same 3-test run. |
| 3 | Unchanged from round 04: `output_with_limit_stops_child_that_keeps_stdout_open`, `loop_receive_take_timeouts`, and `run_call_stops_hanging_process_tree` passed in the full test runs. D1 and D2 are dropped by the navigator note. |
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
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff 6c451172b7c6 untracked e69de29bb2d1

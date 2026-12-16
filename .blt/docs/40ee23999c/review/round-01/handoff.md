# Handoff: B164, round 01

## Summary

Updated the receive git test wrapper to avoid `dirname` and to stop when it finds itself.
Added tests for missing `dirname`, self detection, and cleanup after a timed out hanging git child.

## Changes

- `tests/cli.rs` derives the wrapper directory with shell parameter expansion.
- The wrapper checks executable candidates with `-ef`, reports a self match, and exits 126.
- Receive timeout coverage starts a child process, waits for the timeout, and checks that the child is gone.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | `cargo test --locked` passed. `receive_git_wrapper_runs_real_git_without_dirname` ran the wrapper with a PATH containing no `dirname` and recorded the real git call. |
| 2 | `cargo test --locked` passed. `receive_git_wrapper_refuses_to_run_itself` returned code 126 and the self-match error with only the wrapper directory in PATH. |
| 3 | `cargo test --test cli loop_receive_take_timeouts -- --exact --quiet` passed. The push fixture waited on `sleep 30`, timed out with the receive error, and `kill -0` confirmed the child was gone. |
| 4 | The README gates below passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed with 491 tests passed and 1 ignored.
- `cargo +1.89 test --locked` passed with 491 tests passed and 1 ignored.
- `cargo package --locked` passed. Cargo reported existing yanked-lockfile warnings for serde packages.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b164
Branch: b164-stop-the-receive-git-test-wrapper-from-running-itself
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff bdb5e32e67cb untracked e69de29bb2d1

# Handoff: B248, round 05

## Summary

Report ownership is separate from live session ownership. A wait that cannot take the report lock returns without treating the lock as a worker or writing state from a later liveness check. Answer resume takes the report lock before clearing the old part and keeps it through the worker handoff.

## Changes

- `src/loop/session_state.rs` adds exclusive and nonblocking report locks in `report.lock`. The existing `supervised` lock remains the live start and worker lock.
- `src/loop/session.rs` takes report ownership before reading a session part and holds it through exit, end time, session record and report writes. Report contention and damaged lock paths do not report `running`.
- `session answer` takes report ownership before checking or changing a pending question, then keeps it while it clears the old part and starts the resumed worker.
- `tests/cli.rs` adds a regression test that holds report ownership, checks that wait writes no state and does not report `running`, then releases the lock and checks that answer resume completes with exit 0.
- `tests/loop_prompts/sandbox.rs` excludes the empty report lock artifact from prompt snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A report lock does not count as a live session and a losing wait writes no state | `cargo test --locked --offline --quiet --test cli loop_session_report_lock_does_not_look_like_a_live_session -- --nocapture` passed. The test at `tests/cli.rs:20523-20530` holds `report.lock`, asserts no `01-dev: running` line and unchanged `info`, `exit` and `reported` files. |
| Answer resume can proceed after report ownership is released | The same test starts `session answer` at `tests/cli.rs:20532-20555`, proves it is blocked while the report lock is held, releases the lock, and checks `Resumed: 01-dev` followed by `01-dev: ended, exit code 0`. |
| The new regression fails without the report lock separation | In a temporary copy with the new report lock code removed, the same test command failed at `tests/cli.rs:20545:5` with `assertion failed: answer.try_wait().unwrap().is_none()`. The old answer path did not wait for the report lock. |
| Missing PID and log sessions fail with a next action | Existing tests `loop_session_wait_reports_failed_start_without_pid_and_log`, `loop_work_engine_session_wait_reports_failed_start_without_pid_and_log` and `loop_cruise_reports_failed_start_without_pid_and_log` passed. They assert failed output, no false `running` output and the required `Next:` lines. |
| Live starts and live workers remain running | Existing `loop_session_wait_does_not_fail_a_live_start_before_pid` and live PID cases passed in the full suite. |
| Full suite | `cargo test --locked --offline --quiet` passed 14, 80, 899 and 23 tests, with 1 ignored. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`
- `git diff --check`
- `cargo test --locked --offline --quiet`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff d3b33d3190ac untracked e69de29bb2d1

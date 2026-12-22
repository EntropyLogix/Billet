# Handoff: B248, round 04

B248 is fixed for D1 and D2. Wait now takes the same exclusive session ownership used by answer resume before it checks or writes a session result. The worker reads the supervised prompt through the handle that owns that lock and fails on a prompt read error.

## Changes

- `src/loop/session_state.rs` adds a process-only liveness check and a nonblocking exclusive session lock. The existing liveness check still treats an owned start as live.
- `src/loop/session.rs` takes the exclusive session lock before wait checks the current part. It rechecks the PID and exit state under that lock and keeps the lock through exit, end-time, report and question writes. A wait that cannot take ownership reports the session as running and writes nothing.
- `src/loop/session/worker.rs` reads `supervised` from the worker ownership handle. A missing or unreadable prompt now fails the worker before the agent starts.

## Evidence

| Contract item | Evidence |
| --- | --- |
| A session with `info` and no `pid` or `log` fails instead of running | `cargo test --locked --offline --quiet --test cli loop_session_wait_` passed 5 tests. The assertions cover failed-start text, a `Next:` line, saved exit `1`, and no `running` output. |
| D1 wait and resume ownership | `cargo test --locked --offline --quiet --test cli loop_engine_role_question_stop_and_session_answer` passed. The test starts a question, answers it, resumes the worker, and asserts the resumed role completes with exit code `0`. The ownership fix closes the race between the old exit check and the resumed part writes. |
| D2 supervised prompt on start and resume | `cargo test --locked --offline --quiet --test cli loop_sessions_run_the_agents` passed. The test asserts the full supervised prompt is passed on the first agent call and on the resume call. `cargo test --locked --offline --quiet --test cli snapshot` also passed the worker file and output snapshot. |
| Full suite | `cargo test --locked --offline --quiet` passed 14, 80, 898 and 23 tests, with 1 ignored. |
| Formatting and lint | `cargo fmt --all -- --check`, `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`, and `git diff --check` passed. |

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 444fd4e2f3e4 untracked e69de29bb2d1

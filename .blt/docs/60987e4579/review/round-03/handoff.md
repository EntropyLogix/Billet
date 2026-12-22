# Handoff: B248, round 03

B248 is fixed. Session ownership now uses an exclusive lock held by the launcher, answer resume, or worker. Liveness checks use shared lock probes, so one status check cannot make another status check look live. PID files are checked as regular files and valid positive PIDs. Failed starts with incomplete exit files still report failure and a next step. A saved failed-start stop marks its session handled before an `again` answer clears the stop.

## Changes

- `src/hold.rs`: reject zero and negative Unix PIDs.
- `src/loop/session_state.rs`: avoid blocking reads from PID pipes, reject non-file PID paths, use shared liveness probes against exclusive owners, and classify empty or damaged exit paths as incomplete starts.
- `src/loop/session.rs`: keep launch and resume ownership through worker handoff, create the ownership file for old sessions during resume, and report incomplete starts when exit saving fails.
- `src/loop/session/worker.rs`: save the PID before taking the worker ownership lock, so the launcher can hand ownership to the worker.
- `src/loop/engine/driver.rs`: mark the failed session handled before clearing a saved failed-start `again` answer.
- Existing round-02 tests and snapshots remain in `tests/cli.rs` and `tests/snapshots/loop/session/worker/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 bad PID files and live ownership | Temporary focused probe `cargo test --locked --offline --quiet --test cli tmp_b248_malformed_session_states_are_not_running` passed for PID `0`, `-1`, a named pipe, an empty exit file, and an exit directory. Permanent coverage at `tests/cli.rs:20596` keeps unreadable PID paths dead and a live PID running. |
| D2 resume ownership | Temporary focused probe `cargo test --locked --offline --quiet --test cli tmp_b248_resume_keeps_wait_live_before_pid -- --nocapture` passed. It paused the resumed worker before PID creation, observed `01-dev: running` with no exit, then observed exit code 0 once. Existing question resume coverage is at `tests/cli.rs:64923`. |
| D3 concurrent liveness checks | Temporary focused probe `cargo test --locked --offline --quiet --test cli tmp_b248_parallel_liveness_checks_do_not_become_owners` passed with 32 overlapping waits and no false running line. |
| D4 failed stop recovery | `tests/cli.rs:20718` passed. It breaks the done mark after saving a failed stop, restores the stop, and verifies one failed stop with one `again` answer, one session, and no agent call. The recovery path marks the old failed session done before clearing `again`. |
| D5 damaged exit files and real launch failures | `tests/cli.rs:20467`, `20493`, and `20521` passed for info-only manual, engine, and cruise starts. The temporary malformed-state probe passed for empty and directory exit paths. `tests/cli.rs:20849` passed for a real launch failure after `info`, including saved exit 1, end time, session record, failed stop, and `Next:`. |
| Cruise and engine running output | `tests/cli.rs:20641`, `20784`, and `20933` passed. Dead sessions do not produce running rows, live sessions still do, and old progress does not create a running cruise row. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`
- `cargo test --locked --offline --quiet`: 14, 80, 898 passed with 1 ignored, and 23 passed
- `git diff --check`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff ae71fbec26d5 untracked e69de29bb2d1

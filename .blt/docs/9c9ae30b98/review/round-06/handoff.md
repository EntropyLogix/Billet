# Handoff: B196, round 06

## Summary

Fixed round-05 decision item D1. A Pi supervisor run now records `PI_SESSION_FILE` in its session row, and `report` uses that file for the matching supervisor session. If the file is missing or unreadable, `report` keeps the existing session search.

## Changes

- `src/loop/work.rs`: `record_supervisor` reads `PI_SESSION_FILE` for a Pi supervisor and adds `session_file` to its `sessions.jsonl` row when the value is not empty.
- `src/loop/report.rs`: `report_data` takes the last non-empty `session_file` from the supervisor row group. `render` passes that path only to the supervisor transcript lookup after it resolves the path with `pi_path`.
- `src/loop/report/transcript.rs`: the Pi branch reads the explicit file when it is readable and has records; otherwise it falls through to the existing session directory search. `pi_path` is shared with `report.rs`.
- `tests/cli.rs`: a new test starts a Pi run with `PI_SESSION_FILE` outside the settings and environment directories, reports from a shell without `PI_SESSION_FILE` or `PI_CODING_AGENT_SESSION_DIR`, and checks the four supervisor counts. It also checks the fallback search after the file is removed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): report counts from the Pi supervisor's actual session file | `src/loop/work.rs:153-167` records `session_file` only when `PI_SESSION_FILE` is not empty. `src/loop/report.rs:348-359` selects the file from the matching supervisor row group; `src/loop/report.rs:938-950` passes it only for that supervisor line. `src/loop/report/transcript.rs:598-612` uses the explicit file and falls back to the session directory search when it cannot supply records. `tests/cli.rs:36729` `loop_report_reads_pi_supervisor_tokens_from_recorded_session_file` passed: after `work` with `PI_SESSION_ID=sup` and `PI_SESSION_FILE=<root>/custom-pi/...`, `report` shows supervisor counts `42, 4, 5, 6`; after the file is deleted, the default session directory file shows input `7`. `tests/cli.rs:36403` and `tests/cli.rs:36474` session directory tests passed. `cargo test --locked --quiet loop_report_reads_pi`: 4 passed. |
| Existing Pi session tests | `cargo test --locked --quiet loop_sessions_run_pi`: 1 passed. `cargo test --locked --quiet loop_pi_agent_dir`: 2 passed. |
| Gates from README | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --quiet --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 801 passed with 1 ignored, 23 passed); `cargo +1.89 test --locked --quiet` exit 0 (same counts); `git diff --check` exit 0; `sh -n loop/install.sh` exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 74 + 801 passed, 1 ignored + 23 passed)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 74 + 801 passed, 1 ignored + 23 passed)
- `git diff --check`: exit 0
- `sh -n loop/install.sh`: exit 0
- `cargo test --locked --quiet loop_report_reads_pi`: exit 0 (4 passed)
- `cargo test --locked --quiet loop_sessions_run_pi`: exit 0 (1 passed)
- `cargo test --locked --quiet loop_pi_agent_dir`: exit 0 (2 passed)
- `cargo test --locked --quiet --test loop_prompts`: exit 0 (23 passed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 8346e0f00e41 untracked e69de29bb2d1

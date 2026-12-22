# Handoff: B248, round 01

## Summary

A session folder with `info` and no `pid` or `log` now ends as `failed`.
`session wait` and cruise report the failure with a `Next:` line.

Cause: `session_running` returned true when the `pid` file was missing. A
role start wrote `info` before the worker wrote `pid` and `log`. When
`launch_session` failed before that point, the folder stayed with `info`
only and looked running for ever. The engine also passed the launch error
up with `?` instead of writing a `failed` stop.

## Changes

- `src/loop/session_state.rs`: missing `pid` is not running unless a `log`
  exists (a damaged already-started session stays counted). New
  `session_failed_start` for a session with no `pid`, no `log` and no exit
  code or exit code `1`. `session_failed` treats that session as failed.
- `src/loop/session.rs`: a failed launch marks the session with exit `1`,
  an end time, a session record and `engine_done`, and removes its temporary
  folder. `session_report` writes exit `1` for a failed start, reports
  `failed, the session did not start (no pid and no log)` and `session_wait`
  adds the `Next:` line from the issue state.
- `src/loop/engine/driver.rs`: an engine role launch error now writes a
  `failed` stop with `Log: none` and a `Next:` line. A completed session
  with no log also lists `Log: none`.
- `src/loop/cruise.rs`: the issues table no longer says `running` from old
  progress when no session runs.
- Tests: three new tests in `tests/cli.rs` and the `session/worker`
  snapshot.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Role start with `info` and no `pid` or `log` ends failed, not running | `tests/cli.rs:20461` (manual session wait), `tests/cli.rs:20487` (work engine session wait), `tests/cli.rs:20515` (cruise). |
| Manual `session wait` reports failure with `Next:` | `loop_session_wait_reports_failed_start_without_pid_and_log` asserts the failed line, a `Next:` line, no `running`, and exit file `1\n`. |
| Work engine `session wait` reports failed stop with `Next:` | `loop_work_engine_session_wait_reports_failed_start_without_pid_and_log` asserts `Stop: B1 round 01: failed` and `Next: blt-loop answer B1 again --reason TEXT, or blt-loop answer B1 stop --reason TEXT`. |
| Cruise reports failed stop with `Next:` and no running row | `loop_cruise_reports_failed_start_without_pid_and_log` asserts the failed stop, `Next: answer each stop above, then run blt-loop navigate cruise again`, and no `running` row. |
| Pre-fix failure proof | Reverted only the missing-`pid` branch of `session_running`, then ran `cargo test --quiet --test cli failed_start_without_pid_and_log`: all 3 tests failed. Manual wait printed `01-dev: running` and `Next: blt-loop session wait B1 (the sessions still run)`. Work engine wait printed `running` and `Next: blt-loop session wait B1`. Cruise printed `B1  dev, round 01, running (claude)` and `Next: run blt-loop navigate cruise again`. |
| New tests pass with fix | `cargo test --quiet --test cli failed_start_without_pid_and_log`: 3 passed, 0 failed. |
| Snapshot updated for new state | `cargo test --quiet --test loop_prompts -- --exact loop_prompts`: passed. `session/worker` call 6 now shows the failed start and `Next:` line; call 10 now refuses because the session does not run. |
| Full suite | `cargo test --quiet`: 14, 80, 891 (1 ignored) and 23 tests passed, 0 failed. |

## Contract notes

## Checks run

- `cargo fmt`
- `cargo clippy --quiet --all-targets -- -D warnings`
- `cargo test --quiet`

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff b80bec8d1b2e untracked e69de29bb2d1

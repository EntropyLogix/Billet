# Handoff: B248, round 06

## Summary

Fixed round-05 D1 and D2 and aligned `session_answer`, `session_stop`, and `stop_sessions_of` with the architecture report-then-live lock protocol. A busy report lock now stays separate from an idle session, retries while timeout allows, writes no session state, and prints `Next: blt-loop session wait ID` at timeout. `session_report` now takes only a shared lock on `supervised`, never exclusive live ownership, so a concurrent `session stop` never sees a completed part as live.

## Changes

- `src/loop/session_state.rs:237-318`: added `REPORT_LOCK_TIMEOUT` (30s), `LiveLock`, `try_lock_session_live_shared` (read-only shared lock on `supervised`), `try_lock_session_report_until`, and `write_exit_atomic`; opened `supervised` read-only in `session_held`; removed `try_lock_session_live` and blocking `lock_session_report`.
- `src/loop/session.rs:1417,1968-2306`: replaced numeric report state with `ReportState` (`News`, `Running`, `Busy`, `Error`, `None`) and `ReportResult`; returned `ReportState::Busy` with `{name}: report is busy` when `try_lock_session_report` gets `WouldBlock` and `ReportState::Error` on non-`NotFound` lock errors; took `report.lock` then `try_lock_session_live_shared` before reading `name` and part state; added `crate::engine::pause_at_gate("BLT_LOOP_TEST_REPORT_GATE")` inside `session_report` for overlap testing; updated `session_wait` to retry on `Busy` (50ms cap), stay silent on `No session...` when busy or error occurred, never call a busy lock `running`, and print `Next: <loop> session wait <ID>` at timeout; wrote `exit` atomically in `launch_session` and `session_report`.
- `src/loop/session.rs:2329-2492`: `session_answer` waits for `report.lock` with `try_lock_session_report_until` and refuses with `Next: <loop> session wait <ID>` on timeout; rechecks `session_process_running` and `question_pending` after taking `lock_session_live`; saves `exit=1` (atomic), `ended`, and `record_session(..., Some("1"))` if `ended`/`part` update or `process::detach` fails after clearing the old part.
- `src/loop/session.rs:2522-2700`: extracted `stop_session_dir` (checks `session_process_running`, requires `pid > 1`, signals `stop_group`, rechecks `!exit.is_file()`, writes `stopped` atomically, updates `ended` and `sessions.jsonl`); updated `stop_sessions_of` and `session_stop` to take `report.lock` (sorted order, all dirs before engine state writes in `session_stop`) then `try_lock_session_live_shared`, keeping idle locks until `session_stop` finishes; `session_stop` refuses with `Next: <loop> session wait <ID>` if any `report.lock` times out.
- `src/hold.rs:82-84`: rejected `pid == 0` in Windows `pid_running`.
- `tests/cli.rs:20493-20820,21179-21275`: strengthened `loop_session_report_lock_does_not_look_like_a_live_session`; added `loop_session_wait_report_busy_gives_next_for_live_worker_and_launcher`, `loop_session_wait_overlapping_answer_and_resume`, and `loop_session_stop_does_not_stop_completed_part_during_wait`; extended `loop_work_engine_saves_a_real_failed_launch_after_info` to answer `again` and assert `sessions/02/info` appears only after `again`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (P1) busy report gives `Next:` and retries | Case group: `try_lock_session_report` returns `Ok(None)` for (1) live launcher before PID, (2) live worker, (3) ended part with pending question, (4) held resume launch. Tests: `tests/cli.rs:20493` (`loop_session_report_lock_does_not_look_like_a_live_session`), `tests/cli.rs:20566` (`loop_session_wait_report_busy_gives_next_for_live_worker_and_launcher`), `tests/cli.rs:20657` (`loop_session_wait_overlapping_answer_and_resume`). All assert no `running`, no `No session of `, `{name}: report is busy`, `Next: blt-loop session wait <ID>`, and unchanged files. |
| D1 red-before-fix proof | `cargo test --locked --offline --test cli -- loop_session_report_lock_does_not_look_like_a_live_session loop_session_wait_report_busy_gives_next_for_live_worker_and_launcher loop_session_wait_overlapping_answer_and_resume loop_session_stop_does_not_stop_completed_part_during_wait --nocapture` failed 4/4 before the fix: the three D1 tests printed `No session of B1 is running or waiting to be reported.` at `tests/cli.rs:20525`, `20598`, and `20690`. |
| D2 (P1) reporter stays out of exclusive live ownership | Case group: `session_report` holding `report.lock` and checking/reporting a completed exit-0 part while `session stop` runs concurrently. Test: `tests/cli.rs:20753` (`loop_session_stop_does_not_stop_completed_part_during_wait`) pauses `session wait` at `BLT_LOOP_TEST_REPORT_GATE`, checks `supervised.try_lock_shared().is_ok()`, runs concurrent `session stop`, verifies `No session of <ID> was running.`, unchanged `exit` (`0\n`), `info`, and `sessions.jsonl`, single `exit code 0` report, and second wait silent. Live start before PID kept safe by `tests/cli.rs:20883` (`loop_session_wait_does_not_fail_a_live_start_before_pid`). |
| D2 red-before-fix proof | Same pre-fix command failed `loop_session_stop_does_not_stop_completed_part_during_wait` at `tests/cli.rs:20798` with `session wait held an exclusive live lock`. |
| Contract: live-part lock handoff and worker ownership | `launch_session` (`src/loop/session.rs:1402-1425`) and `session_answer` (`src/loop/session.rs:2410-2472`) hold exclusive `supervised` lock across start/detach and save `exit=1`, `ended`, and `record_session` on failure. `worker.rs:60-100,202-205` writes `pid` atomically, then calls `join_session_live` before reading `supervised` and holds it through the agent call and exit write (note: `pid` is written before `join_session_live` because `process::detach` holds `supervised` while polling `pid`; `session_process_running` covers the handoff). Covered by `tests/cli.rs:20883`, `tests/cli.rs:20657`. |
| Contract: wait/report separate report lock and no false `running` | `src/loop/session.rs:1994-2055`, `src/loop/session_state.rs:245-312`, `src/hold.rs:24-26,82-84`. Covered by `tests/cli.rs:20493`, `20566`, `20926`, `20971`, `21276`. |
| Contract: info-only orphan failed start in manual wait, engine wait, and cruise | `tests/cli.rs:20467`, `20823`, `20851`, `21114`. |
| Contract: answer and stop lock ordering and completed part safety | `src/loop/session.rs:2329-2472,2522-2700`. Lock order is `issue.lock` -> `report.lock` -> `project_lock` -> `supervised` (never inverted). Wait/answer/resume overlap: `tests/cli.rs:20657` (asserts `# Supervised session` in resumed call args and single `exit code 0`). Wait/stop overlap: `tests/cli.rs:20753`. |
| Contract: `session_answer` timeout and resume-failure save | Implemented at `src/loop/session.rs:2329-2341,2446-2470`; not separately fault-injected in a CLI test (no detach-failure hook on resume). |
| Contract: `session_stop` / `stop_sessions_of` report-lock timeout | Implemented at `src/loop/session.rs:2556-2578,2606-2622`; not separately CLI-tested because `REPORT_LOCK_TIMEOUT` is 30s. |
| Contract: failed launch stop before next attempt, retry only after `again` | `tests/cli.rs:21048` (`loop_work_engine_recovers_a_failed_start_after_a_stop_write_error`), `tests/cli.rs:21179` (`loop_work_engine_saves_a_real_failed_launch_after_info`, now runs `answer ID again --reason retry` and verifies `sessions/01/engine_done` and `sessions/02/info`). |

## Contract notes

None in header.

## Checks run

- `cargo fmt --all -- --check`: passed (`FMT OK`)
- `cargo clippy --locked --offline --quiet --all-targets -- -D warnings`: passed (`CLIPPY OK`)
- `git diff --check`: passed (`DIFF CHECK OK`)
- `cargo test --locked --offline --quiet`: passed (`lib`: 14 passed; `blt`: 0 passed; `blt-loop`: 80 passed; `tests/cli.rs`: 902 passed, 0 failed, 1 ignored; `tests/loop_prompts`: 23 passed)
- `cargo check --locked --offline --quiet --target x86_64-pc-windows-msvc --bins`: passed (`WIN CHECK OK`)
- No `//` comments added in `src/` diff (verified with `rg -n "^\+.*//" <(git diff -- src/)`).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 0a942fee3367 untracked e69de29bb2d1
Change: 8185d6e0159bcac605c29b2be2fd19d956af99a5
Change base: da586d9b846cfa53ed25834b064d792d78bd98fd
Change tree: 251033e92443e549cefdabfa80fb27fddd18ec1f

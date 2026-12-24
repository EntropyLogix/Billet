# Handoff: B292, round 01

## Summary

A running engine now starts every blt-loop process from the path it got at its start, and checks the version at that path before each role start. Same version: the role starts. Other version, missing program or no version line: no role starts, the issue gets a `failed` stop with a `Reason:` line, and the engine ends without ending the run.

## Changes

- `src/loop/main.rs`: `START_PATH` set once; `start_path()`. Only one `current_exe` call is left.
- `src/loop/session/process.rs`: `check_program` (version check, reason texts); `detach` uses `start_path()`.
- `src/loop/session.rs`: `prepare_dev` uses `start_path()`; start reason kept (`take_start_reason`) from spawn errors and first refusal line; check in manual `session start` and `session one` (before dev prepare) and in `session_launch`.
- `src/loop/session/worker.rs`: closer commit runs the start path after the version check; on failure writes `Not committed: REASON` in `result`. The commit stays a separate process (allowed by decision 4).
- `src/loop/engine/driver.rs`: check before prepare and after the launch pause; `Reason:` line in all three start-failure stops; `retired` flag ends the engine without `end` file or `ended` state (work and cruise).
- `README.md`: text on installing during a run.
- `tests/cli.rs`: new tests; two old launch-failure tests now expect a `Reason: cannot start` line.

## Evidence

| Item | Evidence |
| --- | --- |
| 1 same version after rename | `loop_engine_work_starts_next_role_after_install_of_same_version`, `loop_engine_cruise_starts_next_role_after_install_of_same_version`: copy of program replaced by rename during the launch pause; dev starts, run ends closed. Before the fix both failed: stop `{"kind":"failed","lines":["Log: none"]}` (ran on the code before my changes, Linux). |
| 2 other version | `loop_engine_work_stops_on_other_version_after_install`, `loop_engine_cruise_stops_on_other_version_after_install`: exact `Reason:` text, `Log: none` after it, engine pid gone, no `end` file, run not `ended`, no role started; then the real program is put back, `answer ID again` starts a new engine, the run closes. These cannot pass without the check. |
| 3 missing / no version | `loop_engine_stops_when_program_is_missing`, `loop_engine_stops_when_program_gives_no_version` (work and cruise): texts `is missing.` and `gives no version.` |
| 4 Reason for other start failure | `loop_engine_failed_stop_names_a_start_failure_that_is_not_the_program` (worktree path blocked: `Reason:` before `Log:`, not the default text); `loop_work_engine_saves_a_real_failed_launch_after_info` (`Reason: cannot start ...`). |
| 5 running role ends | `loop_engine_{work,cruise}_takes_result_of_role_that_ran_during_install` (dev gated, program replaced, run closes, no failed stop); `loop_engine_{work,cruise}_closer_commits_after_install` (closer session `result` starts with `Commit: ` or `Not committed: `, never a version text). |
| 6 manual start | `loop_session_start_refuses_when_program_has_another_version`: exit 2, same reason text after `blt-loop: `. |
| 7 grep | `grep -rn current_exe src/` gives only `src/loop/main.rs:108`. |
| 8 README | New paragraph before the release paragraph in "Installation details". macOS: the path of `current_exe()` is the path, so the fault does not show, and the new check works the same (not tested here). Windows: a running `.exe` cannot be replaced, so `install.ps1` and the skill rename fail while an engine runs; the engine keeps its own program (not tested here). |
| 9 gates | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass (cli: 1062 passed, 1 ignored). |

## Contract notes

None.

## Checks run

fmt, clippy -D warnings, full `cargo test`: pass.

## Disputed

- A program that exists but cannot be started (for example no execute right) passes the version check; the launch then fails with `Reason: cannot start PATH: ERROR`. This keeps the old launch-failure tests meaningful and gives the reason of decision 5.
- A `session answer` resume (question answers) uses the start path but has no version check; the contract names only role starts and `session start`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b292
Branch: b292-let-a-running-engine-start-roles-after-an-install-replaced-its-program
Fingerprint: HEAD 589cc5e2ebfa3df7d626672c0f68513e21b6ec77 diff 2f4d5db96499 untracked e69de29bb2d1

# Handoff: B278, round 02

## Summary

Round 02 puts back the strict stop in all tests where the run cannot end by itself. `cruise_stop_or_ended` stays at five calls in three tests, and now accepts a refusal only when the run end file exists or the run is gone. D1 and D2 are done. Product code is not changed.

## Changes

- `tests/cli.rs:14398`: `cruise_stop_or_ended` no longer accepts any refusal. It checks exit code 2, empty stdout and `no cruise run is running.`. Then it waits until `cruise/end` exists or `cruise/settings` is gone, so a refusal of a live run fails.
- All helper stops from round 01 are strict again, except the five calls listed in Evidence. The two D2 stops at `tests/cli.rs:73579` and `74132` are again `navigate cruise stop <id>`; the diff against the base has no change there.
- The other round-01 fixes stay: test 1 waits for printed `Stop:` lines (`tests/cli.rs:22975-22981`), test 3 waits for the full `Step: closer ...` line (`tests/cli.rs:16825-16841`), `engine_start_saved` also needs `started=1` as the last line (`tests/cli.rs:63970-63976`), and the two sibling close-wait tests wait for the full `Step: closer` line (`loop_engine_closer_waits_for_close_lock`, `loop_engine_close_wait_reads_issue_again`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: helper sites and why the run can end by itself | 1. Test 2, `tests/cli.rs:16928` (`loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs`): after `lead started`, the lead accepts and the closer closes the issue; no gate, sleep or waiting session holds the run. 2. `tests/cli.rs:76323` and `76371` (`loop_cruise_change_at_stop_and_question`): both wait for a `lead codex` call after an answer or resume; the lead accepts and the closer closes the issue; no gate, sleep or waiting session holds the run. 3. `tests/cli.rs:68287` and `68359` (`loop_engine_preparation_stop_updates_agents_on_change`): each waits for a `dev agy` call after prepare or role change; dev, lead and closer then finish and close; no gate, sleep or waiting session holds the run. |
| D1: refusal check in the helper | `tests/cli.rs:14398-14417`: a refusal passes only after `cruise/end` is a file or `cruise/settings` is gone. A refusal of a live run does not pass. |
| D1: mutant makes strict tests fail | Worktree mutant at `src/loop/cruise.rs:2615`: `|| ids.is_empty()` (stop with no ID always refuses). Run on the 89 tests from the round-01 stop set, 8 threads: 81 strict tests failed at `tests/cli.rs:8824` with `blt-loop: no cruise run is running.`; the 3 helper tests (`loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs`, `loop_cruise_change_at_stop_and_question`, `loop_engine_preparation_stop_updates_agents_on_change`) passed; test 1, the 2 close-wait tests and the 2 D2 `stop <id>` tests passed (no no-ID stop). Result: 8 passed, 81 failed. Mutant removed after the check; `git status --short` shows only `M tests/cli.rs`. |
| D1: strict tests fail at the mutant, helper tests pass | Same mutant run: `loop_cruise_peak_hours_close_wait_names_the_next_free_agent`, all peak-hours tests except test 2, session-limit tests, gate tests, wait/wake tests, `ended_cruise_without_stop`, `late_failed_events_read_keeps_the_end`, old driver/answer tests all failed. Test 2 and the other helper tests passed. |
| D2: two stop-ID tests | Diff against base has no change at `tests/cli.rs:73579` (`loop_engine_auditors_stop_for_review_without_full_note`) and `tests/cli.rs:74132` (`loop_engine_invalid_stop_file_is_treated_as_missing`). Both tests pass: `cargo test --test cli -- --exact loop_engine_auditors_stop_for_review_without_full_note loop_engine_invalid_stop_file_is_treated_as_missing` (2 passed, 0 failed). |
| Test 1: waits for printed `Stop:` lines | `tests/cli.rs:22975-22981`. Probe: temporary 500 ms sleep in `stop_issue` after `write_stop` before `append_stop_block` in `src/loop/engine/driver.rs`. Run: `loop_cruise_handles_dead_sessions_without_reporting_running --exact` passed (1 passed, 0 failed). |
| Test 1: fails when a stop is never printed | Probe: temporary `render_stop_block` returns empty for `stop.kind == "failed"` (`src/loop/engine.rs`). Run: `loop_cruise_handles_dead_sessions_without_reporting_running --exact` failed at `tests/cli.rs:22981` with `dead sessions were not handled` after 121.03 s (exit 101). |
| Test 2: delay at the end does not fail | Probe: temporary 2500 ms sleep before `cruise_stop_or_ended` in the test. Run: `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs --exact` passed (1 passed, 0 failed, 8.34 s). Under the stop mutant it also passed with the helper. |
| Test 3: full `Step: closer` line | `tests/cli.rs:16825-16841`. Probe: temporary 1500 ms sleep in `wait_cruise` after `let events = seen;` before the table is made (`src/loop/cruise.rs`). Run: `loop_cruise_peak_hours_close_wait_names_the_next_free_agent --exact` passed (1 passed, 0 failed, 2.99 s). |
| Test 4: `engine_start_saved` waits for the last write | `tests/cli.rs:63970-63976`: also needs `engine.lines().last() == Some("started=1")`. Probe: temporary 800 ms sleep between `progress_set(..., "answered", "0")` and `progress_set(..., "started", "1")` in `src/loop/engine/driver.rs`. Run: the three accept tests (`loop_accept_changes_needed_refuses_in_work_run`, `loop_accept_changes_needed_refuses_after_cruise_takes_rework`, `loop_accept_changes_needed_round_02_after_rework_and_after_cruise_stop`) passed (3 passed, 0 failed, 9.03 s). |
| Four tests pass many times under load | 8 rounds of the 4 tests at the same time (4 test processes per round), with 16 busy CPU loops: 32 runs, 0 failures. |
| Product code does not change | `git status --short` in worktree: only `M tests/cli.rs`. Probe edits in `src/` were removed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (cli 1015 passed, 1 ignored; 14 + 117 + 23 other tests).
- `cargo +1.89 test --locked`: pass (cli 1015 passed, 1 ignored; 14 + 117 + 23 other tests).
- Mutant `|| ids.is_empty()` at `src/loop/cruise.rs:2615` in a probe copy: 81 strict tests failed, 3 helper tests passed (see Evidence).
- Forced delay probes at the four contract points: pass (see Evidence).
- `cargo test --test cli -- --exact ...` for test 1, test 2, test 3, test 4 callers and D2 tests: pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b278
Branch: b278-fix-four-loop-tests-that-fail-under-load
Fingerprint: HEAD e5f6f502eaedd8825f9005f1cf57278662be4a50 diff 5f4f8e448c68 untracked e69de29bb2d1
Change: 9721f5ecb2487877393feedaee7e0dcfbc4b549d
Change base: e5f6f502eaedd8825f9005f1cf57278662be4a50
Change tree: 27918aec49413e0a65533db2b348451ac98daf0d

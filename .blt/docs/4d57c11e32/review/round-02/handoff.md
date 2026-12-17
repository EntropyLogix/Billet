# Handoff: B190, round 02

## Summary

Round 02 fixes the round-01 audit findings: engine tests stop their engines and
check none stays, a cruise issue never starts a work driver, stops take an ID
out of the cruise queue and let it be added or started by hand again, a new
run after reopen reports and stats again, `session stop` writes no failed stop,
a failed `blt rework` stops with `failed` without a loop, the missing tests for
the contract points and the close lock are in place, invalid stop files and an
empty or failed cruise start recover or end cleanly.

## Changes

- `tests/cli.rs`: `Supervised::drop` stops all processes of its test, also on
  failure, and asserts no `_engine` process is left. New tests for the round-01
  decisions.
- `src/loop/engine.rs`: `reset_issue_state` clears `reported`, `statsline` and
  `stopped`; `ensure_work_driver` never starts a work driver for a cruise run;
  `wait_work` sends a cruise issue to `wait_cruise_issue`; cruise roster helpers
  and `in_live_cruise_run` / `remove_from_cruise_queue`; `CruisePaths` can be
  built from the state hash directory.
- `src/loop/engine/driver.rs`: stop checks use `read_stop`; cruise end uses the
  roster and ends on an empty queue; answer `stop` removes the ID from the
  cruise queue; failed rework goes through `rework_issue` and writes a `failed`
  stop; `process_completed` ignores sessions stopped by `session stop`.
- `src/loop/cruise.rs`: start writes settings last and clears old run files;
  add updates the roster; stop removes targets from the queue and ends a run
  with no issues.
- `src/loop/session.rs`: `session_stop` for an engine run records the stopped
  issue and sets state `stopped` before killing sessions, clears stop, answer
  and the close lock.
- `src/loop/work.rs`: `work` refuses an issue in a live cruise queue by state,
  without an extra root hash call.
- `src/loop/answer.rs`: unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1: every engine test stops its engines and checks none stays | `tests/cli.rs` `cleanup_test_processes` and `impl Drop for Supervised` kill all tagged test processes and `assert!(left.is_empty())` for `engine_pids`; all engine tests use `Supervised` (`cruise_setup` / `Supervised::new`). `cargo test` passes; `ps -eo args= \| grep -c '[_]engine'` is 0. |
| lead-2 / 2-1: no work driver for a cruise issue | `engine::ensure_work_driver` returns early for `run_kind() == "cruise"`; `wait_work` calls `wait_cruise_issue`; test `loop_engine_session_wait_on_cruise_issue_starts_no_work_driver`: `session wait` on a cruise issue leaves no state `driver.pid`, no `_engine work` process, one dev/lead/closer call and `Run of B1: 1 review round, 3 sessions`. |
| lead-3 / 2-2: stop removes the queue ID, add and work work again | `cruise.rs stop_command` removes targets from the queue under `with_queue_lock`; `driver::process_answer` `stop` calls `engine::remove_from_cruise_queue`; `roster` keeps the end rows; `work.rs` refuses a live cruise queue member through `engine::in_live_cruise_run`. Test `loop_engine_stop_removes_id_and_modes_refuse_live_runs`: stop leaves no ID in `queue`; `navigate cruise ID` prints `Added:`, starts dev; after stop `work ID` closes with one lead and one closer call and no second cruise driver; `loop_engine_cross_mode_refusals` passes. |
| lead-4 / 2-3: reopen clears report and stats markers | `reset_issue_state` removes `reported`, `statsline`, `stopped`; test `loop_engine_reopen_new_run_reports_again_and_new_stats`: first close has `Run of B1: 1 review round` / `Closed B1: 1 review round`; after `blt reopen` and a new cruise run the output has `Run of B1: 2 review rounds` and `Closed B1: 2 review rounds`. |
| lead-5 / 2-4: `session stop` writes no failed stop | `session_stop` writes `StoppedInfo` and state `stopped` before killing; `driver::process_completed` returns on a terminal run and skips exit `stopped` sessions; test `loop_engine_session_stop_has_no_failed_stop`: wait and `status` have no `Stop:` / `failed`; wait has `Run ended: 1 issue: 0 closed, 1 stopped` and `B1  stopped: stopped, round 01`. |
| lead-6 / 2-5: failed `blt rework` stops once and keeps the answer | `driver::rework_issue` is used in `process_answer` `rework`, `process_completed` work changes needed and `decide_and_act` Lead; failure writes `Stop: ID round NN: failed` with `Log:` and no loop. Test `loop_engine_failed_rework_gives_failed_stop` with a failing `blt` wrapper: work changes needed fails once and the call count is stable after 500 ms; cruise `answer rework` gives a `failed` stop and the answer note `changes needed round 01: rework: please fix` is kept; manual review decision changes needed fails once in `work`. |
| lead-7 / 2-6: answered issue goes first | Test `loop_engine_answered_issue_goes_first`: parallel 2, holder active, queue order `waiting` before `answered` with `answered=1`; after the driver starts, output has `Step: dev B1 (answered)` started, no start for waiting, and `waiting  waits for a free place`. |
| lead-7 / 2-7: closer question stop and `session answer` | Test `loop_engine_closer_question_stop_and_session_answer`: closer writes the question; stop is `question of the closer` with the `session answer` command; `session answer` resumes and closes; status shows the answer command. |
| lead-7 / 2-8: auditors stop for review without a full note | Test `loop_engine_auditors_stop_for_review_without_full_note`: review issue with `preparation: the issue was already claimed` stops with `auditors` round 01 and the old `Preparation:` line; answer writes `preparation: designer not asked, architect not asked, contract audit not asked, auditors lead: small`. |
| lead-7 / 2-9: `go-to-dev` answer | Test `loop_engine_go_to_dev_answer`: at `contract audit limit`, `answer go-to-dev --reason ...` prints the answer line, writes `contract audit: go to dev: developer can do it`, and the next cruise run starts dev and closes. |
| lead-7 / 2-13: worktree preparation is serialized | Test `loop_engine_worktree_preparation_runs_one_at_a_time`: two `work` runs prepare dev through a `git worktree add` wrapper that detects overlap with a marker; no `wt-overlap`, both handoffs have existing worktrees. Without `dev-prepare.lock` the marker is written; without `prepare_dev` the handoffs are missing. |
| lead-8 / 2-10: every close form takes and waits for the lock | Test `loop_close_forms_take_and_wait_for_close_lock`: for show, `--check-base`, `--gates-passed`, `--rebase`, `--approve-conflict`, `--finish` and `--finish-conflict` on a free lock, `close.lock` has `kind=by hand` and the holder ID; with another holder each prints `waits for the close of ID`, exits 2 after `BLT_LOOP_CLOSE_WAIT=0`, and the error has `Next: blt-loop close ... again`. |
| lead-8 / 2-11: archive close forms wait for the lock | Test `loop_close_archive_forms_take_and_wait_for_close_lock`: single and multiple archive closes print `waits for the close of ID` and time out with `Next: blt-loop close ... again`; after the holder leaves, the commands wait, hold `kind=archive` with the first ID as holder while committing, clear the lock and print `: archive committed`; a stale archive lock with a dead pid is taken without waiting. |
| lead-8 / 2-12: lock free when the driver is gone | Test `loop_close_lock_free_when_driver_is_gone`: an engine closer holds `kind=run`; its driver and closer session are killed; `close` of another issue succeeds with `BLT_LOOP_CLOSE_WAIT=0` without waiting and writes `kind=by hand` for the other ID. |
| lead-9 / 2-14: invalid stop file is treated as missing | `driver::issue_at_stop` and stop checks use `engine::read_stop`; test `loop_engine_invalid_stop_file_is_treated_as_missing`: an empty `stop` file is rewritten by the driver, `status` shows the stop block again, `answer prepare ...` succeeds, and the run ends with `Next: none`. |
| lead-9 / 2-15: atomic start, empty queue ends, stop clears | Start writes queue, roster and issue states before settings; `tick_cruise` ends the run with end events on an empty queue; `stop_command` removes targets from the queue and starts the driver to end a run with no issues. Test `loop_engine_empty_queue_ends_and_start_is_all_or_nothing`: missing queue ends with `Run ended:` and `Next: none` and removes the run dir; stop of an empty queue ends the run; a failed start with `queue` as a directory leaves no `settings` and the retry starts. |
| lead-9 / 2-16: refusal texts in design T5 | Not done by the developer: decision lead-9 assigns this text-only change to the designer; no code change is needed. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --all-targets -- -D warnings`: pass.
- `cargo test`: lib 14 passed; blt-loop unit 62 passed; cli 693 passed, 1 ignored; loop_prompts 23 passed.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 883f5f1ef8ba untracked e69de29bb2d1

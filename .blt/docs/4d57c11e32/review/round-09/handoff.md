# Handoff: B190, round 09

## Summary

Round 09 fixes D1 to D3 of round 08 and the old issue reads on the
engine and stop path.

Places where the engine or a stop command acted on issue state read earlier (this list was made before coding; each place now reads the issue again under the lock before it acts):

- Engine waiting for a free place: `IssueState` held the issue loaded when it joined the queue; `decide_and_act` used it later.
- Engine before a role start: `start_named_role` used the issue from the decision after `prepare_engine_role` released the lock.
- Engine at a stop and answer: `process_answer` and stop blocks used the cached issue.
- Engine at close: the close step used the cached issue while it waited for the close lock.
- `navigate cruise stop`: issues were loaded before the issue locks and before the run state check.
- `session stop`: `Run` held the issue loaded before the issue lock.
- Close by hand: the issue was loaded before the close lock wait and used after it.
- `answer`: the issue was loaded before the issue lock and used to copy preparation choices.

## Changes

- `src/loop/engine/driver.rs`: removed the `stale` flag. `drive_issue` reloads the issue under the issue lock before every decision. `process_answer` reloads before it acts. `start_named_role` reloads the issue under the lock after `prepare_engine_role`, checks `same_issue_decision`, uses the fresh issue for the launch, and writes a launch pause marker and sleeps when `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE` is set. `end_events` loads fresh issues. `same_issue_decision` allows only the claim to `dev` that dev preparation makes.
- `src/loop/cruise.rs`: `stop_command` locks targets, then reloads each issue under its lock, skips `closed`, `stopped` and `ended` run states, and uses the fresh issue for the stop line and fallback role.
- `src/loop/session.rs`: `session stop` reloads the issue under the issue lock and reads the run files again.
- `src/loop/answer.rs`: `answer` reloads the issue under the issue lock before it reads the stop and the preparation note.
- `src/loop/close.rs`: `close --finish`, `--rebase`/`--approve-conflict`, `--check-base`/`--gates-passed` and the show command reload the issue after the close lock is taken before they build `Close`.
- `tests/cli.rs`: tests for D1 to D3 and for each old issue read; helpers `install_show_marker` and `assert_no_session_running`; test hook `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Stale reads: engine waiting for a place | `src/loop/engine/driver.rs:463` `drive_issue` reloads before every decision; test `tests/cli.rs:59735` `loop_engine_queued_issue_is_read_again_before_decision` writes a full note on B2 while B1 dev runs and checks B2 starts dev with no `Stop: B2`. Passed. Mutant without the reload failed with `Stop: B2 round 00: preparation`. |
| Stale reads: engine before a role start | `src/loop/engine/driver.rs:1447` reload under lock, `:1453` `same_issue_decision`, `:1475` pause hook; test `tests/cli.rs:59795` `loop_engine_role_start_reads_issue_again_after_preparation` changes the preparation note during dev claim wait in `work` and cruise; checks `Stop: ... auditors` and no `Step: dev`. Passed in both modes. Mutant without the reload started dev before the stop. |
| Stale reads: engine at stop and answer | `src/loop/engine/driver.rs:478` `process_answer` reloads; stop blocks come from the reloaded decision; test `tests/cli.rs:60067` `loop_engine_answer_reads_issue_again_under_lock` changes the preparation note while `answer` waits for the lock and checks the answer note copies the fresh choices. Passed. Mutant without the reload wrote the old choice. |
| Stale reads: engine at close | `src/loop/engine/driver.rs:463` reload before every decision; test `tests/cli.rs:59867` `loop_engine_close_wait_reads_issue_again` reworks the issue while its closer waits for the close lock and checks the fresh `Stop: ... auditors`. Passed. |
| Stale reads: `navigate cruise stop` | `src/loop/cruise.rs:707` reload under issue lock; test `tests/cli.rs:59965` `loop_engine_cruise_stop_reads_issue_again_under_lock` adds a `designer first:` note while stop waits for the lock and checks `Stopped: ID (designer, round 00, not running)`. Passed. Mutant without the reload printed `dev` instead of `designer`. |
| Stale reads: `session stop` | `src/loop/session.rs:1613` reload under issue lock; test `tests/cli.rs:60012` `loop_engine_session_stop_reads_issue_again_under_lock` moves the issue to review round 01 while stop waits for the lock and checks end line round 01. Passed. Mutant without the reload printed round 00. |
| Stale reads: close by hand | `src/loop/close.rs:1677`, `:1745`, `:1809`, `:2152` reload after close lock; test `tests/cli.rs:59920` `loop_close_by_hand_reads_issue_again_after_lock_wait` waits behind a held lock, reworks the second issue, frees the holder, and checks the claimed refusal. Passed. Mutant without the show reload printed `Role:  closer`. |
| D1: closed issue stays closed in `navigate cruise stop` | `src/loop/cruise.rs:721` skips terminal run states; test `tests/cli.rs:59578` `loop_engine_cruise_stop_keeps_closed_issue_closed` runs both forms (with and without IDs), checks no `Stopped:` line for B1, B2 stopped, `Run ended: 2 issues: 1 closed, 1 stopped`, B1 report line, no `stopped` file, and `state=closed`. Passed. Mutant without the skip printed `Stopped: B1` and made B1 stopped. |
| D2: cruise stop in the launch window | `src/loop/engine/driver.rs:415` pause hook, called at `:1475` while the issue lock is held; test `tests/cli.rs:59663` `loop_engine_cruise_stop_in_launch_window_stops_session` checks `Stopped: B1 (dev, round 01, session ended)`, `Next: none`, no session process and `Run ended: 1 issue: 0 closed, 1 stopped`. Passed. Mutant without the lock at `cruise.rs:702` failed with `Stopped: B1 (dev, round 00, not running)`. |
| D2: work stop in the launch window | Same pause hook; test `tests/cli.rs:59699` `loop_engine_work_stop_in_launch_window_stops_session` checks `Stopped: 01-dev`, the stopped run line, no session process and `Run ended: 1 issue: 0 closed, 1 stopped`. Passed. Mutant without the lock at `session.rs:1607` failed with `No session of B1 was running.`. |
| D3: queued issue is read again | Same as stale reads waiting for a place; test `loop_engine_queued_issue_is_read_again_before_decision` passed; mutant without the reload failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: exit 0; lib 14 passed; blt-loop unit 62 passed; cli 723 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0 after the full suite.
- Mutant runs: the D1 skip mutant, both D2 no-lock mutants, the queued reload mutant, the role-start reload mutant, the two stop reload mutants, the answer reload mutant and the close show reload mutant each failed its test. Restored code passed.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; output below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 03182174575e untracked e69de29bb2d1

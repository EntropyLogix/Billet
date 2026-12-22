# Handoff: B251, round 05

## Summary

Fix D1 of round 04. In round 04, `changes_needed_rework_taken` checked `changes-needed-rework=<run-id>|<round>`, which the driver wrote only in `Mode::Cruise` and only for that run's `run-id`. So a `work` run never set it (`src/loop/engine/driver.rs:676-681`, `src/loop/engine.rs:1133-1139`), and a restarted cruise after `navigate cruise stop` got a new `run-id` and moved `engine` aside (`src/loop/cruise.rs:1699`, `src/loop/engine.rs:1630-1650`). The simpler rule checks the state directly: inside an active run (`work` or live `cruise`), accept a `changes needed` round only when `run_kind` is `cruise` and there is an open `changes needed` stop for that round, with no queued answer and no same-run taken rework.

## Changes

- `src/loop/engine.rs:777-783`: add `open_changes_needed_stop`, which checks `active_stop` for `kind == "changes needed"`, `round == format!("{:02}", issue.rounds)`, and `role.is_none()`.
- `src/loop/accept.rs:886-892`: inside `changes_needed && engine::in_active_run(&issue, &state)`, after the queued-answer and same-run taken-rework refusals, refuse when `state.run_kind() != "cruise"` or `!engine::open_changes_needed_stop(&issue, &state)` with `<id> is in an active run with no open changes needed stop.` and the existing `answer_next()` line. No writes happen on refusal.
- `tests/cli.rs:61486-61589`: add `loop_accept_changes_needed_refuses_in_work_run`.
- `tests/cli.rs:61593-61729`: add `loop_accept_changes_needed_refuses_in_restarted_cruise`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case group: active `work` run driving dev round 02 after round 01 `changes needed` (also covers `work` before rework finishes, while waiting/preparing dev, or at non-`changes needed` stops) | `tests/cli.rs:61486` (`loop_accept_changes_needed_refuses_in_work_run`) starts `blt-loop work ID` with `CRUISE_VERDICT_R01=changes needed` and `CRUISE_DEV_R02_GATE`, verifies `run` has `kind=work`, `state=running`, `engine=1`, waits until dev round 02 starts and pauses, and checks both person and `--by navigator` accept exit 2 with `blt-loop: B1 is in an active run with no open changes needed stop.\nNext: blt-loop session wait B1\n`. Decision bytes, issue `status`/`notes`/`history`/`claim_id`, `run` bytes, and `engine` bytes stay unchanged, with no `.blt/.accept.tmp-transaction`, `stop`, or `answer`. On gate release, `session wait` shows dev round 02 `handoff written`, lead round 02 `accepted`, closer round 02 `closed`, `Run ended: 1 issue: 1 closed, 0 stopped`, round 01 stays `changes needed` without `later choice`, and status is `closed`. |
| D1 case group: cruise stopped with `navigate cruise stop` after `rework` is taken and started again (also covers restarted cruise after external `blt rework`, lost `engine` file, or cruise before `stop` is written) | `tests/cli.rs:61593` (`loop_accept_changes_needed_refuses_in_restarted_cruise`) stops at round 01 `changes needed`, answers `rework`, waits until dev round 02 pauses with `changes-needed-rework=` in `engine`, runs `navigate cruise stop`, removes the ready file, starts `navigate cruise ID` again in the background with `CRUISE_DEV_R02_GATE`, verifies a new `run-id` with `kind=cruise`, `state=running`, `engine=1`, waits until restarted dev round 02 starts and pauses, and checks both person and `--by navigator` accept exit 2 with `blt-loop: B1 is in an active run with no open changes needed stop.\nNext: run blt-loop navigate cruise again\n`. Decision bytes, issue `status`/`notes`/`history`/`claim_id`, `run` bytes, and `engine` bytes stay unchanged, with no `.blt/.accept.tmp-transaction`, `stop`, or `answer`. On gate release, the restarted cruise exits 0 with dev round 02 `handoff written`, lead round 02 `accepted`, closer round 02 `closed`, `Run ended: 1 issue: 1 closed, 0 stopped`, round 01 stays `changes needed` without `later choice`, and status is `closed`. |
| D1 pre-fix failures (both new tests) | `cargo test --locked --quiet --test cli -- loop_accept_changes_needed_refuses_in_work_run loop_accept_changes_needed_refuses_in_restarted_cruise` exited 101: `loop_accept_changes_needed_refuses_in_work_run` panicked at `tests/cli.rs:61531:9` (`Some(0)` vs `Some(2)`, stdout `"accepted round 01 with changes not done: later choice\nNext: blt-loop close B1\n"`); `loop_accept_changes_needed_refuses_in_restarted_cruise` panicked at `tests/cli.rs:61672:9` (`Some(0)` vs `Some(2)`, stdout `"accepted round 01 with changes not done: later choice\nNext: blt-loop close B1\n"`). |
| Required existing tests pass | `tests/cli.rs:61170` (`loop_accept_changes_needed_refuses_after_cruise_takes_rework`), `tests/cli.rs:61280` (`loop_accept_changes_needed_round_02_after_rework_and_after_cruise_stop`), `tests/cli.rs:60837` (`loop_accept_changes_needed_refuses_queued_answer`), `tests/cli.rs:61395` (`loop_accept_reopened_issue_refuses_old_round`), and `tests/cli.rs:58832` (`loop_accept_changes_needed_round_without_cruise`) all passed in `cargo test --locked --quiet`. |
| Direct accept outside active run, open `changes needed` stop, queued answer, and same-run taken rework stay unchanged | `tests/cli.rs:58832`, `tests/cli.rs:61280`, `tests/cli.rs:14479`, `tests/cli.rs:61063`, `tests/cli.rs:60837`, and `tests/cli.rs:61170` all passed in `cargo test --locked --quiet`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14 passed, 80 passed, 908 passed (1 ignored), 23 passed, 0 failed.
- `git diff --check` passed.
- `blt-loop fingerprint` in `/config/workspace/Billet-b251` gave the result below with no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b251
Branch: b251-let-accept-answer-a-changes-needed-stop
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff cc20296acadc untracked e69de29bb2d1
Change: 4618d804eef38ef2938cbec8e817a6ede808ecbc
Change base: 95e8048d5c80c0a50033e32cf401b3eaffe9fca5
Change tree: 0cc81807173ee60442f4da68f3c747c73fc9b69a

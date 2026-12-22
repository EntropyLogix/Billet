# Handoff: B251, round 04

## Summary

Fix D1 and D2 of round 03. In an active cruise, `rework` stays the winning answer for that `changes needed` round after the driver takes the answer, until the next review round is submitted or the cruise ends. Outside an active run, old cruise answers do not block direct accept. Rounds before the latest reopen are history, so accept gives the no-review-round refusal until a new review round is submitted.

## Changes

- `src/loop/engine.rs`: add `in_active_run`, `CHANGES_NEEDED_REWORK_KEY`, `changes_needed_rework_token`, `record_changes_needed_rework`, and `changes_needed_rework_taken`. Require `issue.rounds > issue.reopen_rounds` in `changes_needed_round_accepted`.
- `src/loop/engine/driver.rs`: in `process_answer`, record `changes-needed-rework` as `<run-id>|<round>` before `clear_answer` when cruise takes a `rework` answer for the current `changes needed` stop.
- `src/loop/answer.rs`: reuse `engine::in_active_run` instead of local `in_running_run`.
- `src/loop/accept.rs`: require `issue.rounds > issue.reopen_rounds` for `changes_needed`. Check queued `changes needed` answers and `changes_needed_rework_taken` only inside `engine::in_active_run`. Refuse a taken `rework` with `the changes needed stop of <id> already has the answer: rework.` and the existing cruise or `session wait` next step.
- `tests/cli.rs`: add `CRUISE_DEV_R02_GATE` for fake `dev` round 02 and three tests for D1 and D2.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 rework stays the winning answer after cruise takes it (case group: active cruise after `clear_answer`, dev round 02 paused before edits or submit, both callers) | `tests/cli.rs:61170` (`loop_accept_changes_needed_refuses_after_cruise_takes_rework`) stops at round 01 `changes needed`, answers `rework`, waits until `dev` round 02 starts and pauses with no `answer` file left. Both person and `--by navigator` accept exit 2 with `blt-loop: the changes needed stop of B1 already has the answer: rework.\nNext: run blt-loop navigate cruise again\n`. Decision bytes, issue `status`/`notes`/`history`/`claim_id`, `run` bytes and `engine` bytes stay unchanged, with no transaction journal, `stop` or `answer`. On gate release, `dev` round 02 writes handoff, `lead` accepts round 02, `closer` closes round 02, round 01 stays `changes needed` without `later choice`, and run ends `1 closed, 0 stopped`. |
| D1 next round and ended cruise are not blocked (case group: new round 02 `changes needed` in same cruise; old `changes-needed-rework` and stale `answer` after `navigate cruise stop`) | `tests/cli.rs:61280` (`loop_accept_changes_needed_round_02_after_rework_and_after_cruise_stop`) accepts round 02 `changes needed` after round 01 `rework` in the same cruise and closes round 02. In a second cruise, it waits until `dev` round 02 pauses with `changes-needed-rework=` in `engine`, stops the cruise with `navigate cruise stop`, writes a stale round 01 `rework` `answer` file, and verifies direct accept exits 0 and sets round 01 to `accepted` and status to `review`. |
| D1 queued answer and old answer coverage stays (case group: queued `rework` and `stop`, both callers, late `answer` and stale `answer` after accept, answers for other stops) | `tests/cli.rs:60837` (`loop_accept_changes_needed_refuses_queued_answer`), `tests/cli.rs:60946` (`loop_accept_changes_needed_leaves_other_answers_alone`), `tests/cli.rs:60983` (`loop_cruise_accept_wins_over_old_changes_needed_answer`), and `tests/cli.rs:61063` (`loop_status_and_cruise_offer_accept_on_old_changes_needed_stop`) all pass in the full suite. |
| D2 pre-reopen round refused and current post-reopen round accepted (case group: closed/reopened issue `open` and `claimed` with no new review round; reopened issue with new round 02 `changes needed`) | `tests/cli.rs:61395` (`loop_accept_reopened_issue_refuses_old_round`) closes a `changes needed` round 01 issue, reopens it, and checks accept exits 2 with `is open: there is no review round to accept.` while open and `is claimed: there is no review round to accept.` after `blt claim --by dev`, leaving round 01 bytes, `status`/`assignee`/`claim_id`/`history`/`notes` unchanged and no journal. It then submits round 02 with `changes needed` and `blt rework`, verifies direct accept accepts round 02 (`accepted round 02 with changes not done: take current round`) and leaves round 01 bytes unchanged. |
| Existing direct, review, and cruise accept coverage stays | `tests/cli.rs:58832` (`loop_accept_changes_needed_round_without_cruise`, includes never-reviewed claim refusal), `tests/cli.rs:58961` (`loop_accept_changes_needed_round_still_in_review`), and `tests/cli.rs:14479` (`loop_cruise_accepts_a_changes_needed_stop`) all pass in the full suite. |
| D1 taken-rework failure before fix | `cargo test --locked --quiet --test cli loop_accept_changes_needed_refuses_after_cruise_takes_rework` failed at `tests/cli.rs:61223`: accept exited `Some(0)` with stdout `"accepted round 01 with changes not done: later choice\nNext: blt-loop close B1\n"`, expected `Some(2)`. |
| D1 old-cruise-answer failure before fix | `cargo test --locked --quiet --test cli -- loop_accept_changes_needed_refuses_after_cruise_takes_rework loop_accept_changes_needed_round_02_after_rework_and_after_cruise_stop loop_accept_reopened_issue_refuses_old_round` failed in `loop_accept_changes_needed_round_02_after_rework_and_after_cruise_stop` at `tests/cli.rs:8803`: `loop ["accept", "B1", "--reason", "take after cruise ended"] failed: blt-loop: the changes needed stop of B1 already has a queued answer: rework.\nNext: run blt-loop navigate cruise again`. |
| D2 failure before fix | Same pre-fix test command failed in `loop_accept_reopened_issue_refuses_old_round` at `tests/cli.rs:61414`: accept exited `Some(0)` with stdout `"accepted round 01 with changes not done: take new work\nNext: blt-loop close B1\n"`, expected `Some(2)`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14 passed, 80 passed, 906 passed (1 ignored), 23 passed, 0 failed.
- `git diff --check` passed.
- `blt-loop fingerprint` in the worktree gave the result below with no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b251
Branch: b251-let-accept-answer-a-changes-needed-stop
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff a7300be1d549 untracked e69de29bb2d1

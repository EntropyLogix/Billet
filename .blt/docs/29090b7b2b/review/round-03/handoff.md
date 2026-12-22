# Handoff: B251, round 03

## Summary

Fix D1 and D2 of round 02. Accept refuses a queued `rework` or `stop` for the same `changes needed` stop and the driver drops an old answer after acceptance. Status and cruise show `accept ID --reason TEXT` on an active `changes needed` stop saved in the old format.

## Changes

- `src/loop/accept.rs`: hold the issue lock from before preflight through the save and stop clearing. Refuse before saving when a queued `rework` or `stop` answer belongs to the current `changes needed` stop, with a next step that lets cruise apply it. Leave answers for other stops alone.
- `src/loop/engine.rs`: add `answer_for_changes_needed_stop` and `obsolete_changes_needed_answer`. On read, add the missing `accept ID --reason TEXT` command to a `changes needed` stop and rebuild `next` from `commands`. Do not duplicate the choice or change other stops.
- `src/loop/engine/driver.rs`: in `process_answer`, remove an old `rework` or `stop` answer when the changes needed round is already accepted and clear its stale stop. Do not change answers for other stops.
- `tests/cli.rs`: add four tests for D1 and D2.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 queued answer refusal and driver use (case group: queued `rework` and `stop` for the same `changes needed` stop, both callers) | `tests/cli.rs:60829` (`loop_accept_changes_needed_refuses_queued_answer`) pauses after saving `rework` and `stop` before the driver uses it. Person and `--by navigator` accept exit 2 with `blt-loop: the changes needed stop of B1 already has a queued answer: rework.\nNext: run blt-loop navigate cruise again\n` (`:60882-60888`); answer bytes, decision bytes, issue status and notes stay equal (`:60892-60896`); no journal or stop (`:60897-60898`). After the gate, `rework` writes dev round 02 and closes (`:60902-60919`); `stop` ends with `Run ended: 1 issue: 0 closed, 1 stopped` and its stop note (`:60921-60931`). |
| D1 accept wins and an old answer cannot act after (case group: late `answer` and stale queued answer after acceptance) | `tests/cli.rs:60975` (`loop_cruise_accept_wins_over_old_changes_needed_answer`) runs person accept with an old `rework` answer and navigator accept with an old `stop` answer. Late `answer` exits 2 with `blt-loop: B1 has no stop to answer.\nNext: blt-loop status B1\n` (`:61014-61015`) and writes no answer (`:61019`). A stale answer file for that stop is ignored by the driver: the closer closes round 01 (`:61034-61036`), no dev round 02 runs (`:61040`), the run ends `1 closed, 0 stopped` (`:61044`), and the answer file is removed (`:61049`). |
| D1 answers for other stops stay (case group: queued answers for another kind or round) | `tests/cli.rs:60938` (`loop_accept_changes_needed_leaves_other_answers_alone`) queues answers for `preparation` round 01 and `changes needed` round 00. Accept saves the acceptance and the answer bytes stay equal (`:60965-60969`). |
| D2 old stop shows accept and still accepts (case group: active `changes needed` stop saved before the update) | `tests/cli.rs:61055` (`loop_status_and_cruise_offer_accept_on_old_changes_needed_stop`) loads a stop with only `rework` and `stop` in `commands`. Status shows all three choices in `Answer:` and `Next:` (`:61104-61115`); cruise shows the stop block with accept once (`:61117-61123`). Accept writes the reason and both changes not done in the decision (`:61125-61142`) and the closer closes round 01 (`:61147-61157`). |
| Existing tests for both callers and retry after failed save stay | `loop_accept_changes_needed_round_without_cruise` (`tests/cli.rs:58824`), `loop_accept_changes_needed_round_still_in_review` (`tests/cli.rs:58953`), `loop_cruise_accepts_a_changes_needed_stop` (`tests/cli.rs:14471`), `loop_accept_changes_needed_stop_removal_failure_retries` (`tests/cli.rs:60543`) and `loop_accept_changes_needed_retry_after_failed_save` (`tests/cli.rs:60706`) pass. |
| D1 failure before the fix | `cargo test --locked --quiet --test cli loop_accept_changes_needed_refuses_queued_answer` failed at `tests/cli.rs:60882`: accept exited `Some(0)` with stdout `accepted round 01 with changes not done: take the round as is\nNext: blt-loop close B1\n`, not refusal `Some(2)`. |
| D1 accept-wins failure before the fix | `cargo test --locked --quiet --test cli loop_cruise_accept_wins_over_old_changes_needed_answer` failed at `tests/cli.rs:61034`: the old answer ran after accept and the output had `Step: dev B1, agent claude, round 02, started`, `Step: closer B1, agent claude, round 02, closed`, and `Closed B1: 2 review rounds`. |
| D2 failure before the fix | `cargo test --locked --quiet --test cli loop_status_and_cruise_offer_accept_on_old_changes_needed_stop` failed at the status assertion (`tests/cli.rs:61104`): `Answer:` had only `rework` and `stop` and `Next:` was `blt-loop answer B1 rework --reason TEXT, or blt-loop answer B1 stop --reason TEXT`, with no accept command. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14, 80, 903 (1 ignored), 23 tests, 0 failed.
- `blt-loop fingerprint` in the worktree gave the result below with no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b251
Branch: b251-let-accept-answer-a-changes-needed-stop
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff f35cd6336e59 untracked e69de29bb2d1

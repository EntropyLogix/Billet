# Handoff: B251, round 02

## Summary

Fix the four P1 findings of round 01. Accept on a `changes needed` round now
works from `review` and `claimed`, checks the handoff code before and under
the registry lock, recovers a replaced decision from its exact old text, and
ignores or clears a stale `changes needed` stop after a saved acceptance.

## Changes

- `src/store/review_write.rs`: store the exact old decision bytes in the
  journal (`old_decision`). Recovery replaces only that text or accepts the
  saved new text. Other text is refused and kept. Replacement is no longer
  inferred from the status change.
- `src/store.rs`: pass `old_decision` to `write_acceptance`.
- `src/loop/accept.rs`: build a `changes needed` plan with the old decision
  and the handoff code check. Set `plan.code` so the lock check repeats the
  handoff fingerprint check. On retry, clear a stale `changes needed` stop
  for the accepted round and print the saved result without a second note.
- `src/loop/engine.rs`: add `stale_changes_needed_stop` and `active_stop`.
  Use them in session waits.
- `src/loop/engine/driver.rs`: use `active_stop` in cruise stop checks and
  stop output.
- `src/loop/status.rs`: ignore a stale `changes needed` stop in `Next:`.
- `src/loop/answer.rs`: answer only an active stop.
- `tests/cli.rs`: add tests for D1 to D4.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 same-round accept from `review` (case group: same-round `changes needed` acceptance from `review` and `claimed`) | `tests/cli.rs:58953` (`loop_accept_changes_needed_round_still_in_review`) accepts in `review` before `blt rework`. Checks reason, skipped changes, `review`, `Next: blt-loop close`, no journal, a later `blt note`, and a real close. |
| D1 same-round accept from `claimed` and no-round refusal | `tests/cli.rs:58824` (`loop_accept_changes_needed_round_without_cruise`) keeps the `claimed` accept and the claimed no-round refusal. |
| D2 handoff code check on `changes needed` (case group: live handoff fingerprint on the same-round accept path, before and under the lock) | `tests/cli.rs:59006` (`loop_accept_changes_needed_round_checks_handoff_code`) edits the worktree after the handoff. Accept exits 2 with `the code of B1 is not the code of the round-01 handoff.` and `Next: a person restores the worktree code, then runs this command again`. Issue notes, decision and stop stay equal. Restoring the code accepts and the closer closes. `accept.rs` sets `plan.code` for this path and `run()` repeats `fingerprint::checked_at` under the lock. |
| D3 replacement recovery from old text (case group: decision replacement recovery after an interrupted write) | `tests/cli.rs:60594` (`loop_accept_changes_needed_recovery_replaces_once`) interrupts the decision rename, checks the journal and interrupted decision, then retries and checks one reason, one skipped-change list and one note. `tests/cli.rs:60649` (`loop_accept_changes_needed_recovery_keeps_later_decision_edit`) adds text after the interrupt. Retry exits 1, keeps the edit, journal and issue; restoring the saved text finishes the retry once. |
| D4 direct retry (case group: stale `changes needed` stop after a saved acceptance) | `tests/cli.rs:60706` (`loop_accept_changes_needed_retry_after_failed_save`) interrupts the save with a matching stop, retries, checks one note, one decision body and the removed stop. |
| D4 recovery by an unrelated write before retry | `tests/cli.rs:60763` (`loop_accept_changes_needed_retry_after_other_write`) recovers the journal with `blt add`, checks one note, status `Next:` to the closer and no stop block, then retries and checks the stop is removed with no second note. |
| D4 stop removal fails once | `tests/cli.rs:60543` (`loop_accept_changes_needed_stop_removal_failure_retries`) makes the state directory read-only for the first accept, then restores it. Status ignores the stale stop and goes to the closer. Retry creates no second note and removes the stop. |
| D4 status and cruise go to the closer without a duplicate note | `tests/cli.rs:14540` (`loop_cruise_ignores_a_stale_changes_needed_stop_after_accept`) restores the stop after a saved acceptance. Status has no `Stop:` block and `Next:` is the closer. Cruise closes the issue and has one acceptance note. |
| D4 different stop stays | `tests/cli.rs:60517` (`loop_accept_changes_needed_round_keeps_other_stop`) keeps a `preparation` stop unchanged through accept, status and a retry refusal. |
| Failure before the D3 fix | `cargo test --locked --quiet --test cli loop_accept_changes_needed_` before the fix: `loop_accept_changes_needed_recovery_keeps_later_decision_edit` got exit 0 and stdout `the acceptance of B1 is already saved.\nNext: blt-loop close B1 (the closer integrates and closes it)`; the edit was lost. |
| Failure before the D2 fix | Same command before the fix: `loop_accept_changes_needed_round_checks_handoff_code` got exit 0 and stdout `accepted round 01 with changes not done: take the reviewed round as is\nNext: blt-loop close B1` after the code edit. |
| Failure before the D4 fix | Same command before the fix: `loop_accept_changes_needed_retry_after_other_write` and `loop_accept_changes_needed_stop_removal_failure_retries` failed because status still printed `Stop: B1 round 01: changes needed`. |
| Failure before the D1 fix | Same command before the fix: `loop_accept_changes_needed_round_still_in_review` got exit 1 with `accept: could not finish saving the acceptance of B1: acceptance journal: .blt/docs/7e405c68a1/review/round-01/decision.md exists with different content; a person fixes it, then runs a write command`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14, 80, 899 (1 ignored), 23 tests, 0 failed.
- `blt-loop fingerprint` in the worktree passed with no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b251
Branch: b251-let-accept-answer-a-changes-needed-stop
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff e5e4872073fe untracked e69de29bb2d1

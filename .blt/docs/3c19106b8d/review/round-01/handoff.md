# Handoff: B274, round 01

## Summary

A refused `blt-loop answer` now gives the cause. A reason that is too long gets the number of characters it may have in this answer. Other write errors show the text of the `blt note` error. A refused answer changes nothing.

## Changes

- `src/text.rs`: new `NOTE_MAX` (500); the note check uses it.
- `src/loop/answer.rs`: before the write, if the note is over `NOTE_MAX`, refuse with "the reason has N characters; this answer takes at most M." (M = 500 minus the text before the reason). Any other write error is now in the refusal.
- `tests/cli.rs`: 3 new tests and helper `failed_closer_stop`.

## Evidence

| Item | Evidence |
| --- | --- |
| Reason at the maximum | `loop_answer_takes_a_reason_up_to_the_room_left_in_the_note`: 477 characters accepted, note shown. |
| One over | `loop_answer_says_how_long_a_reason_may_be_and_changes_nothing`: 478 refused with "takes at most 477."; `blt show` and `status` equal before and after; 477 then accepted. |
| Other write error | `loop_answer_gives_the_cause_when_the_note_is_refused_for_another_reason`: reason with a line break refused, message has "single line", `blt show` unchanged. |
| New tests fail without the fix | `git checkout src/loop/answer.rs; cargo test --test cli loop_answer_`: the over-maximum and other-error tests FAILED; the at-maximum test passes (it guards the limit). |
| Gates | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass (975 passed in cli). |

## Contract notes

None.

## Checks run

fmt, clippy -D warnings, full test suite: pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b274
Branch: b274-say-that-a-reason-is-too-long-when-a-loop-answer-fails
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff fdff61f82cfa untracked e69de29bb2d1

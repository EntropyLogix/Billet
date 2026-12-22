# Handoff: B274, round 02

## Summary

D1: the other `blt note` error is now one `blt-loop:` line with the cause. D2: tests now fix the room per stop kind and count the reason in characters.

## Changes

- `src/loop/engine.rs`: `write_note` takes the first non-empty line of `blt note` stderr and drops the `blt: ` prefix. No `Usage:` or `See` lines remain.
- `src/loop/answer.rs`: the refusal trims a final period from the cause, so the line has one prefix and one period.
- `tests/cli.rs`: the other-error test checks the full stderr; new tests `loop_answer_room_follows_the_text_before_the_reason` and `loop_answer_counts_the_reason_in_characters`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: one line with the cause | `tests/cli.rs:18204` `loop_answer_gives_the_cause_when_the_note_is_refused_for_another_reason`: full stderr is `blt-loop: could not write the note for B1: note text must be a single line without control characters or Unicode line separators.\nNext: blt-loop status B1\n`; `blt show` and `status` equal before and after. |
| D1 test fails without the fix | Before the fix, `cargo test --test cli loop_answer_`: FAILED. Got `... blt note failed: blt: note text must ...\nUsage: blt note ID TEXT [--by NAME]\nSee 'blt help note'..` instead of the one line. |
| D2: room depends on the stop | `tests/cli.rs:18225` `loop_answer_room_follows_the_text_before_the_reason`: prepare stop refuses 403 with `the reason has 403 characters; this answer takes at most 402.`; show and status unchanged; 402 accepted and shown. |
| D2: counts in characters | `tests/cli.rs:18290` `loop_answer_counts_the_reason_in_characters`: 478 `é` refused with `the reason has 478 characters; this answer takes at most 477.`; show and status unchanged; 477 `é` accepted and shown. |
| D2 mutant: room fixed to `NOTE_MAX - 23` | `cargo test --test cli loop_answer_`: `loop_answer_room_follows_the_text_before_the_reason` FAILED: got `note has 501 characters; maximum is 500.`, lacks `takes at most 402.` |
| D2 mutant: lengths in bytes | `cargo test --test cli loop_answer_`: `loop_answer_counts_the_reason_in_characters` FAILED: got `the reason has 956 characters`, lacks `the reason has 478 characters`. |
| Reason at the maximum | `loop_answer_takes_a_reason_up_to_the_room_left_in_the_note`: 477 accepted, note shown. |
| Reason one over | `loop_answer_says_how_long_a_reason_may_be_and_changes_nothing`: 478 refused with `takes at most 477.`; show and status unchanged; 477 accepted. |

## Contract notes

None.

## Checks run

`cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`: pass (cli 977 passed, 1 ignored; loop_prompts 23 passed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b274
Branch: b274-say-that-a-reason-is-too-long-when-a-loop-answer-fails
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 9ca33e0df340 untracked e69de29bb2d1
Change: d8311d0db5f479e5ae86f22adaa77c8a3581fbf4
Change base: ea660dde884cfaf0928936036d6828aead0256d5
Change tree: 95834f062a7be7d631eedb75f06713a25b3b680f

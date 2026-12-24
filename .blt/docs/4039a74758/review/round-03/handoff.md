# Handoff: B295, round 03

## Summary

Fixed lead-1 and lead-2 of the round-02 decision. Every human record of Claude Code now ends a background turn, also when its text is empty, only metadata or only an image. A refresh no longer loses words: a `person` or `navigator` part of the old day file that the new text of the day does not have stays in the file, in the place of its time; a day the transcript no longer has stays byte for byte (N5); an old day file that cannot be read is not written, with one `Talk may be old` line. Gates pass.

## Changes

- `src/loop/navigate/talk.rs:113` `Reader::person_turn` clears the turn mark. Called for each Claude `user` record with no `origin` turn, not meta and with no `tool_result` block (`talk.rs:620`), before its text blocks are read (a notice block still starts its turn after it), and for each queued person command (`talk.rs:643`). A `tool_result` record (a tool answer inside the turn) does not end the turn.
- `src/loop/navigate/talk.rs:346` `refresh` reads the old day file first. `with_old_words` (`talk.rs:984`) compares the `person` and `navigator` parts of old and new text by kind and words (the text after the heading line; time and turn mark are not compared, so lead-1's changed marks give no copies), as a multiset. Each old part not in the new text goes in, byte for byte as in the old file, before the first new part with a later time. A second refresh gives the same bytes. An old file that cannot be read (for example not UTF-8) is not written: `cannot write PATH: cannot read the old file: ERROR`, shown by `load` as a `Talk may be old` line.
- `loop/README.md`: the day-file paragraph says that a day the transcript no longer has stays, that a lost `person` or `navigator` part stays in the file in the place of its time, and that a day file that cannot be read or written stays.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1 parser: empty string, metadata-only, image-only, empty text block, empty queued message each end a `task` turn; a `tool_result` record does not | `talk.rs:2931` `every_person_message_ends_a_background_turn`: heading of each answer is `navigator`, `report six` after a tool result stays `navigator, turn: task` |
| lead-1 reduced load | same test: `reduced` keeps each of the five answers as ` navigator\n...`; `tests/cli.rs:59626` `loop_navigator_load_and_hook_keep_answers_after_empty_person_messages`: exact load file, answers after empty, image-only and metadata-only messages are kept |
| lead-1 hook | same unit test: `exchanges` (the hook's reader) gives the five answers; same CLI test: `blt-loop hook compact` context has the three answers and no report |
| lead-1 fails without the fix | person_turn calls removed: both tests fail (`every_person_message_ends_a_background_turn` at the `expect` assertion; CLI test at `tests/cli.rs:59664`, load file has `navigator, turn: task`). Only the queued call removed: unit test fails with `("navigator, turn: task", "answer after empty queued message")`. Guard `!tool_result` made always true: unit test fails (`report six` becomes `navigator`) |
| lead-2 words a shorter transcript lost stay, in time order, byte for byte, no copies on a second refresh | `talk.rs:3051` `refresh_keeps_words_the_transcript_lost` (exact file text, with a text with spaces at both ends and a trailing newline; second refresh same bytes; reduced form has the old words); `tests/cli.rs:59687` `loop_navigator_load_keeps_words_a_shorter_transcript_lost` (exact load file) |
| N5 a day the readable transcript no longer has stays byte for byte and is loaded | `talk.rs:3108` `refresh_keeps_a_day_the_transcript_lost`; CLI `loop_navigator_load_keeps_words_a_shorter_transcript_lost`: old day file bytes equal, `Loaded now: 2026-12-15 (1 KB), 2026-12-14 (1 KB)`, old words in load file |
| No copy when only the turn mark changed | `talk.rs:3130` `refresh_adds_no_copy_when_only_the_turn_mark_changed`; fails when the key is the raw part with heading (mutant run) |
| Old day file that cannot be read stays | `talk.rs:3157` `refresh_keeps_an_old_day_file_it_cannot_read`: exact error, file bytes equal |
| lead-2 fails without the fix | `Ok(old) => with_old_words(..)` replaced by `Ok(_) => text`: `refresh_keeps_words_the_transcript_lost` and the CLI test (`tests/cli.rs:59720`) fail. Read error path replaced by `Err(_) => text`: `refresh_keeps_an_old_day_file_it_cannot_read` fails |
| Round-02 items gate-1 to gate-4, N4 | unchanged; their tests pass in the full run |
| Manual compact check in live Claude Code | not verified (as in round 02) |
| macOS, Windows | not verified; the new code uses only `fs::read_to_string` and string work, no platform code |

## Contract notes

- CA1 (runs at both ends summarized): done. `talk.rs:2740` `reduced_form_keeps_words_and_sums_runs` and `talk.rs:2793`; pass in the full run.
- CA2 (hook limit on the escaped JSON line): done. `hook.rs:263` `escapes_count_against_the_limit`; passes in the full run.
- CA3 (load file write error: stderr refusal with `Next:`, no lists): done. `tests/cli.rs` `loop_navigator_load_file_write_error_refuses_and_keeps_loaded_days` passes in the full run.

## Checks run

- `cargo fmt`: no change after it.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: 14 lib, 177 bin, 1063 CLI (1 ignored), 23 prompt tests passed, 0 failed.
- Mutant runs listed in Evidence; each file was put back and the full run was after them.

## Disputed

- Items of the round-01 handoff `Disputed` stay as they are (accepted by the gate).
- Not disputed, a note: a lost old part goes after new parts with the same time (`HH:MM`), so with equal times its order can differ from the old file. Words stay byte for byte.

## Unrelated problems recorded

- none.

Worktree: /config/workspace/Billet-b295
Branch: b295-load-the-navigator-s-talk-with-one-simple-command
Fingerprint: HEAD a99d0fe869f02551832de00916aaf73adfeb9418 diff 9c6adc90e625 untracked e69de29bb2d1

# Handoff: B224, round 01

## Summary

Implemented `blt-loop navigate brainstorm` as designed: start, save, list, show, close, reopen, remove, find, navigate/load count line, pause rules, commit and subject support, role text and docs. Changes are in the worktree and are not committed, as asked. Two new files (`loop/roles/brainstorm.md`, `src/loop/navigate/brainstorm.rs`) are untracked; `blt-loop fingerprint` includes them in the untracked hash.

## Changes

- `loop/roles/brainstorm.md`: exact role text from the design.
- `src/loop/navigate/brainstorm.rs`: brainstorm file parse, scan, rows, start, save, list, show, close, reopen, remove.
- `src/loop/navigate.rs`: brainstorm dispatch, navigate/load open count line, status paths for brainstorm files.
- `src/loop/navigate/views.rs`: find rows for brainstorms; notes with the same name rows.
- `src/loop/navigate/commit.rs`: stage and describe brainstorm files with `Add`, `Update`, `Close`, `Reopen`, `Remove` subjects.
- `src/loop/navigate/edits.rs`: expose the shared close summary check.
- `src/loop/help.rs`, `src/loop/text.rs`: command usage and help forms.
- `loop/roles/navigator.md`, `loop/SKILL.md`, `loop/README.md`: role line, exception, commands, notes, help and commit text.
- Tests and snapshots: `tests/cli.rs`, `tests/loop_prompts/prompts.rs`, `tests/snapshots/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Start: open, closed, none; writes nothing; role text; notes with name; missing/closed chapter; paused line | `loop_navigator_brainstorm_start_save_close_and_suffixes`: exact start output for none and open, no file change, no start mark with and without a session id, closed row and no body, notes rows in design order. `loop_navigator_brainstorm_chapters_and_paused_edges`: start with bare current chapter, open after chapter close, refused missing and closed chapter, paused line after `Notes:`. |
| 2. Save: head, file name, headings, empty/non-UTF-8, replace, new after close, name suffixes, api/api-2 kept apart | `loop_navigator_brainstorm_start_save_close_and_suffixes`: exact file bytes and head; exact refusal text for wrong order, missing heading, empty and non-UTF-8; refused saves change no file; second save keeps Date first save; save after close; `-2`, `-3` suffix; `api`, `api-2` and `beta-2` heads disambiguate files. |
| 3. List and `--history` | `loop_navigator_brainstorm_list_show_reopen_remove`: exact output for none, open, closed count, history rows with summary, sort newest first then label. |
| 4. Close, reopen, remove, show; more than one fits; DATE errors; chapter gone/closed/renamed remains | `loop_navigator_brainstorm_list_show_reopen_remove`: exact close/open/no-file/date/usage refusals, multiple rows with summary, `Next:` lines, remove last Git line and numbered file match. `loop_navigator_brainstorm_chapters_and_paused_edges`: show, close, reopen, remove and replacing save after chapter close, rename and remove; chapter changes leave the file. |
| 5. Find rows, fields, no full text, summary search, body search | `loop_navigator_brainstorm_start_save_close_and_suffixes`: `find` finds closed body and prints one row without summary or body. `loop_navigator_brainstorm_chapters_and_paused_edges`: find works while paused. |
| 6. Navigate and load open line; second load no line | `loop_navigator_brainstorm_invalid_two_open_and_commit_subjects`: `navigate` prints `Brainstorms: 1 open ...` and ignores an invalid file. `loop_navigator_brainstorm_load_line`: first `load` prints the line and ignores an invalid file; second `load` in the same session prints no start output and no line. |
| 7. Pause, remove while paused, all-or-nothing, commit subjects, `Not committed:` | `loop_navigator_brainstorm_chapters_and_paused_edges`: save and close refuse paused; start, list, show, find and remove work paused. `loop_navigator_brainstorm_invalid_two_open_and_commit_subjects`: exact `Not committed:` lines and commit subjects for Add, Update, Close, Reopen, Remove; refused saves leave files unchanged. |
| 8. Role text, navigator one line, README and SKILL | `loop_navigator_brainstorm_start_save_close_and_suffixes` compares start output with `loop/roles/brainstorm.md` rendered. `loop_navigator_role_text_and_docs` passes. `loop_prompts` snapshot case `navigate/start` call 9 holds the rendered brainstorm role; `tests/loop_prompts/prompts.rs::all_prompt_sources_have_snapshot_output` passes. |
| 9. Usage names the commands; CA4 usage refusals | `loop_navigator_brainstorm_list_show_reopen_remove`: `brainstorm TOPIC --history` and `show brainstorm TOPIC --history` refuse with the navigate usage that names all brainstorm commands. `loop_help_prints_only_each_command_usage_without_writing` and `loop_shows_people_only_the_usage_forms` pass. |
| 10. README gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`: all pass. |
| Bad file names first file by file-name order; navigate/load count valid files | `loop_navigator_brainstorm_invalid_two_open_and_commit_subjects`: invalid `a.md` and `z.md` refuse and name `a.md`; start counts the valid open file. `loop_navigator_brainstorm_load_line`: load counts the valid file and ignores the invalid one. |
| Two open files of one topic | `loop_navigator_brainstorm_invalid_two_open_and_commit_subjects`: exact refusal in start, save, close and reopen; list shows both rows. |
| `show brainstorm` and `show brainstorm --history` keep topic meaning | `loop_navigator_brainstorm_start_save_close_and_suffixes` on notes without chapters: both show the topic named `brainstorm`. |
| Closed brainstorm text printed only by `show brainstorm` | `loop_navigator_brainstorm_start_save_close_and_suffixes`: start with closed row has no body, list/history/find have no body, `show brainstorm` prints the file. |
| `show`, close, reopen, remove and replacing save while paused or chapter gone | Covered by tests above: `loop_navigator_brainstorm_chapters_and_paused_edges`, `loop_navigator_brainstorm_list_show_reopen_remove`. |

## Contract notes

- CA1: done. The start prints the existing `Notes: SHOWN (FROM)` line; exact output asserted in `loop_navigator_brainstorm_start_save_close_and_suffixes`.
- CA2: done. All brainstorm dates use `today()` from `src/loop/navigate.rs`, which calls `billet::clock::today()` (UTC), the same source as other notes dates; tests fix `BLT_LOOP_TEST_NOW` and assert `Date: 2026-12-20` and close dates.
- CA3: done. Bad files are read in file-name order and the refusal names the first one; tested with `a.md` and `z.md`.
- CA4: done. (a) `brainstorm TOPIC --history` and `show brainstorm TOPIC --history` refuse with usage; tested. (b) The role text is kept word for word from the design, as the contract asks; CA4 says the tool may add `show chapter` for a chapter row, and the design text does not change.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass. Tests: 14 unit, 75, 815 passed + 1 ignored in CLI, 23 loop prompts; 927 passed, 1 ignored, 0 failed. Added 5 CLI tests and 1 prompt snapshot witness call.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b224
Branch: b224-add-blt-loop-navigate-brainstorm-a-guided-talk-with-a-saved-result
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 575a781c63fc untracked 45e970ba4061

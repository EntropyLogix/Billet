# Handoff: B296, round 05

## Summary

Round 05 does lead-1 to lead-5 of the round-04 decision, each with its test, and nothing else (navigator note 15:31:51). `--write` checks the stored draft as given before it writes undecided sections `whole` (lead-1). `--draft` and Show write the view, the index and then the draft in step: on a failed write the files written before are put back, and the draft is changed only when all writes pass (lead-2). A second unescaped `Text:` in a section gives `line N: given twice`; `\Text:` stays text, and the role text names it (lead-3). Show uses the same compact file read and day check as `load` before it makes a draft (lead-4). The table puts a topic with `|` (and `\`) in one cell (lead-5).

## Changes

- `src/loop/navigate/compact.rs:1341`: `--write` runs `check_draft` on the draft as stored (proposal for a missing choice) and refuses on a problem; only then sets undecided choices to `whole` and checks again (as before).
- `src/loop/navigate/compact.rs:1420-1491`: `--draft` and Show (draft made from the compact file) no longer write the draft first. The new draft text is kept in `new_draft`; the view and index text are made from it; then `write_in_step` (`compact.rs:1546`) writes view, index, draft in that order. Before writing, it reads the old bytes of all files but the last; an old file that cannot be read stops it before any write. On a failed write it puts back each file written before (old bytes, or removes it when there was none) and names a failed put-back. The refusal is `cannot write PATH: ERROR` and a `Next:` line. Show from a compact file whose draft cannot be written is now this refusal, not the `Draft not made` warning (same cause, same path: a draft with no matching view).
- `src/loop/navigate/compact.rs:345`: in `parse_draft`, a line `Text:` (trailing spaces allowed, as for the first) in a section that has `Text:` already gives `line N: given twice` and is not text.
- `src/loop/navigate/compact.rs:1122`: new `compact_of_day` (UTF-8, `read_compact`, day of the title). `compact_day` (load) and Show both use it, so Show warns `No draft made from the compact file: cannot read PATH: it is of DAY` and makes no draft.
- `src/loop/navigate/compact.rs:728`: `cell` puts `\` before `\` and `|` in the topic cell of the table (GitHub table form). The stored topic, the view and the compact file are not changed.
- `loop/roles/compact.md:56-58`: the escape line names `Text:`, and says a second `Text:` with no `\` is refused. `tests/snapshots/loop/navigate/compact/expected.json`: the same text.
- `tests/cli.rs`: `compact_talk_asking` (`tests/cli.rs:88838`, `compact_talk` calls it); five new tests (below); one new role text rule (`tests/cli.rs:90032`). `compact.rs` unit tests: new case in `each_draft_problem_has_its_line` (`compact.rs:1780`), `\Text:` in `escaped_text_lines_stay_text` (`compact.rs:1971`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1 stale undecided section | Case group: `--write` checks a changed draft, not the stored one. Only place: the one `choice = whole` loop (`compact.rs:1345`). Test `loop_navigator_compact_write_refuses_an_undecided_section_that_no_longer_passes` (`tests/cli.rs:89589`): old compact written; draft `Range: p2 p4`, `Proposal: mixed`, no `Choice:`, `Quote: p3`; `u2` changed in the transcript and the day file removed; `--write`: exit 2, stdout empty, stderr exactly `blt-loop: draft refused` / `section 1 "Code": quote of unknown ID p3` / `Next: ...--draft again`; compact file bytes and draft text unchanged. Then range ends have the same IDs, p3 is new; a draft with the new ID passes and `--write` prints row `1 10:01-10:06 Code mixed whole`, the compact file has `Proposal: mixed\nChoice: whole\n` and not the text, the draft is gone. |
| lead-1 fails without the fix | First `check_draft` taken out (scratch copy of `compact.rs` in `tmp/b296-r5`, restored, `cmp` same, removed): `cargo test -q --test cli -- loop_navigator_compact_write_refuses_an_undecided` panicked at the exit code assert: left `Some(0)`, right `Some(2)`. |
| lead-2 view, index, draft in step | Case group: a draft written before the view and index (`--draft`, and Show from a compact file). Test `loop_navigator_compact_draft_save_keeps_the_old_files_when_a_write_fails` (`tests/cli.rs:89642`): with no old draft, view made a directory, then index: each `--draft` exit 2, stdout empty, stderr exactly `blt-loop: cannot write PATH: Is a directory (os error 21)` and `Next: fix the problem, then give the draft again with blt-loop navigate compact 2026-12-15 --draft`; the other two files byte for byte as before; no draft made. Draft path made a directory (view and index are written, then put back): same refusal, view and index as before, no draft file. With an old draft, view and index broken in turn: old draft text kept, other files as before. Then a valid save: exit 0, table has `New code`, draft is the new text, view has `>>> Section 2 "New code"`, index IDs as before. |
| lead-2 fails without the fix | Old order put back (draft written first, then read from disk), same copy and restore: panicked at the assert now at `tests/cli.rs:89676` (draft file was the new draft, expected none). |
| lead-3 second `Text:` | Unit test `compact.rs:1780`: `Text:`, `first text`, `Text:`, `second text`, `Text:  ` gives exactly `line 6: given twice`, `line 8: given twice`. `compact.rs:1971`: `\Text:` is `TextLine::Plain("Text:")`, no problem, renders `Text:`. CLI test `loop_navigator_compact_refuses_a_second_text_line_and_keeps_an_escaped_one` (`tests/cli.rs:89711`): refused save: exit 2, stderr exactly `blt-loop: draft refused` / `line 7: given twice` / `Next:`, old draft kept; `\Text:` saved; compact file `Text, lines: 3\nfirst text\n\Text:\nsecond text\n`; load file has `first text\nText:\nsecond text`. Role text: `loop/roles/compact.md:56-58`, checked by `tests/cli.rs:90032`; snapshot passes. |
| lead-3 fails without the fix | `parse_draft` put back (`if in_text {`), same copy and restore: unit test panicked (left `[]`, right the two lines); CLI test panicked at the exit code assert (now `tests/cli.rs:89730`). |
| lead-4 title day in Show | Case group: Show reads the compact file without the load checks of the title day. Only other reader is `compact_day`; both now use `compact_of_day`. Test `loop_navigator_compact_makes_no_draft_from_a_compact_of_another_day` (`tests/cli.rs:89757`): only the title day changed to 2026-12-14, no draft; `load`: talk part starts `Compact file of 2026-12-15 not used: cannot read PATH: it is of 2026-12-14` then `Loaded now: 2026-12-15 (3 KB)`, load file has the original talk and no `Short form`; Show: exit 0, stderr empty, `Draft: none`, the warning `No draft made from the compact file: cannot read PATH: it is of 2026-12-14`, no table, no draft file, compact file unchanged. Title put back: Show makes the draft, text checked exactly (same sections, choices, texts and quotes). |
| lead-4 fails without the fix | Show put back to `read_compact` with no day check, same copy and restore: panicked at the `Draft: none` assert (now `tests/cli.rs:89788`). |
| lead-5 topic with `\|` | Case group: a topic cell in the table (draft and final table use one `table` function). Test `loop_navigator_compact_table_keeps_a_topic_with_a_bar_in_one_cell` (`tests/cli.rs:89817`): topics `A \| B` and `C \ D`; `--draft` and `--write` tables: each row has 7 cells (`row_is`), topic cells `A \| B` and `C \\ D`, sizes in form, proposal and choice (`-`, then `whole` for the undecided one); compact file `Topic: A \| B` and `Topic: C \ D`; draft made again starts `# A \| B`. |
| lead-5 fails without the fix | `cell` returns the topic as given, same copy and restore: panicked in `row_is` (`tests/cli.rs:88810`): left 8 cells, right 7. |
| Other contract points and forms | Not changed in this round; the tests of rounds 01-04 pass (full suite below). |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q --locked`: exit 0 (unit 14 and 191, CLI 1088 passed and 1 ignored, `loop_prompts` 23 passed). One earlier `loop_prompts` run failed only on the `navigate/compact` snapshot (the new role text line); after that line in `expected.json` all passed.

## Disputed

None.

lead-2, a note on the forced failures: when the index path is a directory, the tool stops before any write (it cannot read the old index to put it back), so that case keeps all files by not writing. The put-back after a write is checked with the draft path as a directory (view and index are written, then put back).

## Unrelated problems recorded

None.

The `blt-loop fingerprint` warnings name `loop/roles/compact.md`, `src/loop/navigate/compact.rs` and `tests/snapshots/loop/navigate/compact/{expected,recipe}.json`: they are new work files of this change and stay (not committed; no commit was asked).

Worktree: /config/workspace/Billet-b296
Branch: b296-make-a-shorter-form-of-a-day-s-talk-together-with-the-person
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 29946639e3fd untracked ab5bb7c1b934
Change: cd3372fe086d368b57456f2fea4e997eb7a159c6
Change base: 99fc27613cc210008cc2e508f456bc9878f9b32a
Change tree: 8192bc669d10374271cce6f9abb0396263f637f6

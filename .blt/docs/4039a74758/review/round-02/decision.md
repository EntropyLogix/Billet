# Decision: B295, round 02

## Verdict

changes needed

## Changes

### gate-1 (P2) Notes start state is shared by `navigate` and `navigate load`

- Change: mark the notes start as seen after `navigate` registers and prints it, with the existing compaction reset.
- Where: `src/loop/navigate.rs`, `src/loop/navigate/load.rs`, CLI test.
- Done when: done. `loop_navigator_load_after_navigate_gives_no_second_notes_start` passed and its recorded mutant failed.

### gate-2 (P2) Remove the paused brainstorm step

- Change: remove the `Paused:` and `navigate resume` step and update the role snapshot and role-file test.
- Where: `loop/roles/brainstorm.md`, `tests/snapshots/loop/navigate/start/expected.json`, `tests/cli.rs`.
- Done when: done. `loop_navigator_role_text_and_docs` passed.

### gate-3 (P2) Keep the last report after the last person part

- Change: keep the final report in each reduced day file and summarize the preceding reports and work lines.
- Where: `src/loop/navigate/talk.rs` and its unit test.
- Done when: done. `reduced_form_keeps_the_last_report_after_the_last_person_part` passed and its recorded mutant failed.

### gate-4 (P2) Pin hook tests to 9,000 characters

- Change: assert the literal 9,000-character escaped JSON-line limit in unit and CLI hook tests.
- Where: `src/loop/navigate/hook.rs`, `tests/cli.rs`.
- Done when: done. The five hook unit tests and focused CLI hook test passed, and the recorded 9,001 mutant failed.

### N4 (P3) Name each day file once in reduced output

- Change: put `Day file: PATH` once at the start of each day section and leave only times and non-zero counts in summary lines.
- Where: `src/loop/navigate/talk.rs`, `src/loop/navigate/load.rs`, `loop/README.md`, tests.
- Done when: done. The reduced-form and load-list tests passed.

### lead-1 (P2) End a background turn for empty and image-only human records

- Change: every human record, including empty, metadata-only and image-only content, clears the background turn marker. Add parser, reduced-load and hook tests proving the next assistant text is a plain `navigator` part and is retained.
- Where: `src/loop/navigate/talk.rs` and its tests.
- Done when: not done. The current `Reader::person` returns before clearing `turn`, and image-only arrays never call it.

### lead-2 (P2) Preserve old words when a readable transcript is shortened

- Change: refresh must retain prior day-file words when a readable transcript is shortened, replaced or cleaned. Keep stale day files and merge or retain the old same-day file rather than replacing it with a shorter version. Add a test for a readable transcript that loses a part.
- Where: `src/loop/navigate/talk.rs` and its refresh tests.
- Done when: not done. `refresh` calls `write_private` on the newly generated day text and replaces the previous file.

## Rejected points

| Point | Reason |
| --- | --- |
| Audit-2 finding 2-2 removal or exclusion of stale day files | Rejected by the person's N5 decision. A day file is retained and loaded even when a readable transcript no longer has that day. |
| Manual live Claude Code compact check and macOS/Windows execution | Not rejected. They remain unverified handoff checks and do not change the code decision in this round. |

## Decided by the person

The N5 decision accepts finding 2-1, including image-only human messages. It rejects removal of stale day files and requires old words to survive shortening of a readable transcript. These decisions affect contract points 10 and 15.

## Sources

- `.blt/docs/4039a74758/review/round-02/handoff.md`
- `.blt/docs/4039a74758/review/round-02/audit-2.md`
- `.blt/docs/4039a74758/review/round-02/audit-gate.md`
- `.blt/docs/4039a74758/navigator-points.md`
- `.blt/docs/4039a74758/review/round-01/decision.md`

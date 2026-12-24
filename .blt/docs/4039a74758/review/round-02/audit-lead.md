# Audit: B295, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff fingerprint: `/config/workspace/Billet-b295`, branch `b295-load-the-navigator-s-talk-with-one-simple-command`, HEAD `a99d0fe869f02551832de00916aaf73adfeb9418`, diff `60a349961657`, untracked `e69de29bb2d1`.

## Reports used

I used `audit-2` and `audit-gate`. `audit-2` has findings 2-1 and 2-2. `audit-gate` has no findings. The round-01 decision and the round-02 handoff were also checked.

The person's N5 decision accepts finding 2-1, including a human message with only an image. It rejects the removal remedy in finding 2-2. It also requires old words in a day file to stay when a readable transcript is shortened or replaced.

## Findings

### lead-1 (P2) An empty or image-only human message does not end a background turn

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:83-89`, `589-593`, `620-643`
- Problem: `Reader::person` returns before clearing `turn` when the extracted human text is empty. A Claude content array containing only an image does not call `person` at all. The next assistant text therefore keeps `navigator, turn: task`, `channel` or `other` from the previous background notice. The reduced load and hook exchange reader then omit that answer as a background report. This is the accepted audit-2 finding 2-1, with the person's N5 extension to image-only messages.
- Reproduce: use a Claude transcript with a task-notification, an assistant report, a human record whose content is empty or only an image, and a following assistant answer. Run `navigate load`. The following answer is headed `navigator, turn: task` and is not kept as a person-turn exchange. The control flow at the cited lines gives this result.
- Expected: every human record starts a person turn, including empty, metadata-only and image-only content. The following assistant text is headed `navigator` and remains in the day file, reduced load and hook exchanges.

### lead-2 (P2) Refresh replaces the last copy of shortened readable day files

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:339-345`, `170-190`
- Problem: `refresh` writes every day returned by the current readable transcript with `write_private`, which atomically replaces the old day file. If the transcript is shortened, edited or cleaned while still readable, words that were in the old day file are lost. The person's N5 decision requires the old words to stay. This is separate from audit-2 finding 2-2's rejected remedy of removing stale day files. Stale day files must remain and be loaded.
- Reproduce: write a registered session transcript with two person or navigator parts in one day and run `navigate load --list`. Replace the same readable transcript with only the first part and run `navigate load --list` again. `write_private` replaces the day file, so the second part is gone.
- Expected: a readable transcript refresh never removes words already present in a day file. Keep the prior file or merge the old and new parts under a day file name that remains in the load list. A transcript that is gone keeps its old day files as well.

## Verified claims

### Round-01 decision and round-02 fixes

- **gate-1, notes start after `navigate`**: checked by a probe. `cargo test -q --test cli loop_navigator_load_after_navigate_gives_no_second_notes_start` passed. The source calls `mark_notes_seen` after `navigate` prints the start. The changed test fails with the call removed, as recorded in the handoff.
- **gate-2, brainstorm role text**: checked by a probe. `cargo test -q --test cli loop_navigator_role_text_and_docs` passed. The role text and snapshot contain no paused step or removed command. This is a text and snapshot point, so no product mutant was used.
- **gate-3, last report after the last person part**: checked by a probe. `cargo test -q --bin blt-loop reduced_form_keeps_the_last_report_after_the_last_person_part` passed. The reduced form keeps the final report and summarizes the earlier run. The recorded mutant removing the final keep block failed the focused test.
- **gate-4, hook limit**: checked by a probe. `cargo test -q --bin blt-loop navigate::hook::tests` passed, and the focused CLI hook test passed. The tests use literal `9,000` and the recorded `9,001` mutant failed them.
- **N4, one day-file name and no zero counts**: checked by a probe. `cargo test -q --test cli loop_navigator_load_list_sizes_the_new_talk_and_loads_nothing` passed. The reduced-form tests and the load-file assertions require one `Day file:` line followed by time and non-zero counts.
- **CA1, CA2 and CA3**: checked by the source and focused tests named in the handoff. The handoff lists all three notes as done, and no note is missing from the handoff.
- **Accepted finding 2-1**: not done. There is no test for an empty, metadata-only or image-only human record, and the cited control flow still leaves the previous turn marker in place.
- **Rejected finding 2-2 remedy**: accepted as rejected. No code removes stale day files. The missing part is the separate N5 requirement to preserve old words when a readable transcript is shortened.

### Later-round case groups

- Files missing, unreadable, not made by the tool or empty: not used here because the later changes cover notes state, reduced text and role text. The existing unreadable, missing-session and write-error tests passed in the full run and focused suite.
- A command failing in the middle: not used here because none of the round-02 fixes changes the command mutation paths. The load-file and day-file error tests passed.
- Parallel work or another issue changing main: not used here because the handoff fingerprint matched the worktree and the audit did not change it.
- Submodules, nested checkouts, renames and long histories: not used here because the round-02 changes do not alter repository traversal.
- Other operating systems and case-insensitive file systems: not used here because this audit ran on Linux, as in the handoff and audit-gate report.
- A run started again or stopped in the middle: not used here because the fixes are deterministic formatting, state marking and test changes. The existing compaction and rerun tests passed.

### Mutants

- gate-1, gate-3 and gate-4 mutants recorded in the handoff were caught by their focused tests.
- gate-2 and the README/frame part of N4 are text points and need no product mutant.
- No mutant was made for lead-1 or lead-2 because the current tests do not cover those contract points. Each is a finding for the missing behavior and test.

## Not verified

- The manual compact check in live Claude Code was not run. The automated hook tests parse the JSON output.
- macOS and Windows were not run.
- The default full test run had two unrelated `Text file busy` failures in engine tests. Rerunning each test alone passed. The serial full run was terminated by the environment before completion. All focused B295 tests and 1059 of 1061 CLI tests passed in the default full run.

## Advice and recorded answers

- Fix lead-1 and add a test for empty, metadata-only and image-only human records. The person's N5 decision says finding 2-1 is right.
- Preserve old words in readable day files and add a shortening or replacement test. The person's N5 decision requires this while rejecting removal of stale day files.
- Keep the manual Claude Code check and cross-platform checks as handoff follow-up. No code change is requested by this audit for those unverified checks.

# Audit: B295, round 02 (2)

## Verdict

changes needed

## Code state

The worktree matches the handoff fingerprint: HEAD `a99d0fe869f02551832de00916aaf73adfeb9418`, diff `60a349961657`, untracked `e69de29bb2d1`. I audited `/config/workspace/Billet-b295`.

## Findings

### 2-1 (P2) Empty human messages do not end a background turn

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:83-89`, `Reader::person`
- Problem: `person` returns before clearing `self.turn` when the human text is empty or is reduced to an empty string by the metadata-block filter. An assistant message after a background `task-notification` is therefore written as `navigator, turn: task`, even though the empty human message started a new person turn. The reduced load omits that answer, and the hook exchange reader omits it too.
- Reproduce: In an isolated project, create a Claude transcript with a `task-notification` user record, assistant text `background report`, a human user record whose content is `""`, and assistant text `answer after empty`. Run `navigate load`. The day file contains `## 10:03 navigator, turn: task`, and the load file keeps the report but omits `answer after empty`. The same result occurs when the human content is only a filtered `<system-reminder>...</system-reminder>` block.
- Expected: A human record starts a person turn even when its text is left out. The following assistant text must be headed `navigator`, remain in the day file, and be kept in the reduced load and hook exchanges.

### 2-2 (P2) Refresh leaves stale day files after a readable transcript moves to another day

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:339-345`, `refresh`
- Problem: Refresh writes files for days returned by the current transcript but never removes files for days that the same readable transcript no longer contains. This leaves old talk in `talks/`, so later `load` and `--list` report and load words that are absent from the transcript. The contract keeps old files when a transcript is gone. It does not allow stale files while the transcript is still readable, and requires one file per day and session from the refreshed transcript.
- Reproduce: Create one registered Claude session whose transcript has a person message on `2026-12-15`, run `navigate load --list`, replace the same readable transcript with a person message on `2026-12-16`, then run `navigate load --list` again. The second output lists both `2026-12-16` and the stale `2026-12-15`, and both day files remain on disk.
- Expected: For a readable transcript, the session's day files match the days in the refreshed transcript. The old `2026-12-15` file is removed or otherwise excluded from the talk lists. Files remain unchanged only when the transcript is gone or a day-file write fails.

## Verified claims

- Round-01 gate-1 fix: `cargo test -q --test cli loop_navigator_load_after_navigate_gives_no_second_notes_start` passed. A temporary mutant removing `self.mark_notes_seen()` failed that test with the second `Role: navigator` start.
- Round-01 gate-2 fix: `cargo test -q --test cli loop_navigator_role_text_and_docs` passed. This is a text-only change, so no product mutant was used.
- Round-01 gate-3 fix: `cargo test -q --bin blt-loop reduced_form_keeps_the_last_report_after_the_last_person_part` passed. A temporary mutant removing the final `last_report` keep block failed with the report merged into a summary line.
- Round-01 gate-4 fix: `cargo test -q --bin blt-loop hook::tests` passed. A temporary `LIMIT = 9_001` mutant failed three hook tests.
- Round-02 N4 fix: `cargo test -q --test cli loop_navigator_load_list_sizes_the_new_talk_and_loads_nothing` passed. The focused load and role-text tests also passed, and the source has one `Day file:` line followed by summary lines with only times and non-zero counts.
- The compact hook focused test passed: `cargo test -q --test cli loop_hook_compact_speaks_only_in_a_navigator_session`.
- Gates passed in the worktree: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test -q` (14 library tests, 172 binary tests, 1061 CLI tests with 1 ignored, and 23 prompt tests).
- Runs at the start and end of a day, the last report after the last person part, the hook escaped-size cases, the write-error refusal, unreadable and missing sessions, old day files, Codex and Antigravity readers, compaction reset, removed commands, and role-session isolation are covered by the existing focused or full tests and were rechecked through the full suite.
- The first/full-round cases about parallel loops, nested checkouts, long histories, other operating systems and file systems are not repeated here because this is a later round and none of the round-02 fixes changes those paths.

## Not verified

- The handoff's manual compact check in live Claude Code was not run. The automated hook tests parse the JSON output.
- macOS and Windows behavior was not run in this Linux environment.

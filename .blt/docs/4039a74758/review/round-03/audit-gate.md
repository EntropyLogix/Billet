# Audit: B295, round 03 (gate)

## Verdict

changes needed (P1: 0, P2: 3, P3: 0)

## Code state

Matches the handoff: worktree `/config/workspace/Billet-b295`, branch
`b295-load-the-navigator-s-talk-with-one-simple-command`, HEAD
`a99d0fe869f02551832de00916aaf73adfeb9418`, diff `9c6adc90e625`,
untracked `e69de29bb2d1`. No source, test, document or git state changed
during the audit. Read the whole change against `main` and the new files
`load.rs`, `hook.rs`, `transcripts.rs`.

## Findings

### gate-1 (P2) Queued command notices are read as person text or drop their turn

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:614-624` (`claude` attachment
  branch), `talk.rs:594-604` (`notice_turn` is not used there).
- Problem: a Claude `attachment` of type `queued_command` does not use
  the notice rules of `claude_user_text` and decision 4. Three cases fail:
  1. `commandMode: "task-notification"` never starts a `task` turn.
  2. A prompt made only of `<channel ...>` blocks becomes a `person`
     part with the raw XML words and clears a background turn.
  3. A prompt made only of `<task-notification>` blocks is dropped as an
     empty person record and clears a background turn.
  N1 keeps the turn of a notice that comes while a turn runs; decision 4
  still makes a queued `task-notification` command a `task` turn start
  when no person turn runs.
- Reproduce: in an isolated project with a Claude transcript, run
  `blt-loop navigate load` and read `talks/DAY-claude-SID.md` and the load
  file:
  - `s5`: person message, tool call, `queued_command` with prompt
    `<channel source="peer">hello from peer</channel>`, assistant answer.
    The day file has `## 10:02 person` with the raw
    `<channel source="peer">hello from peer</channel>` text, and the load
    file keeps it. Expected: the channel notice is left out whole
    (no person part) and the answer stays `navigator`.
  - `s6`: user record with `origin.kind: "task-notification"`, assistant
    `report one`, the same queued channel prompt, assistant `report two`.
    The day file has `## 10:01 navigator, turn: task` (`report one`),
    `## 10:02 person` with the XML, then `## 10:03 navigator`
    (`report two`). Expected: no person part, and `report two` stays
    `navigator, turn: task` (N1).
  - `s7`: task turn, then `queued_command` with prompt only
    `<task-notification>another</task-notification>`, then assistant
    `report after`. The day file has `## 10:03 navigator` for
    `report after`; expected `navigator, turn: task`.
  - A transcript whose first record is `queued_command` with
    `commandMode: "task-notification"`, then assistant `background
    report`, then person `hello person`, assistant `answer to person`:
    the day file heads `background report` as plain `navigator`, not
    `navigator, turn: task`; the hook context includes it as a person-turn
    exchange. Expected: `navigator, turn: task` and no exchange in the
    hook context.
- Expected: queued command prompts use the notice and turn rules
  (`notice_turn`; task/channel kinds) and obey N1 when a turn is running.
  Add tests for the queued channel, queued task-text and queued
  `task-notification` cases, including the hook reader.

### gate-2 (P2) Refresh duplicates a person text from an old day file with a heading line

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:346` (`Ok(old) => with_old_words`),
  `talk.rs:984-1030` (`with_old_words`), `talk.rs:1066-1155` (`parse`).
- Problem: an old day file written before this change has no `, lines: N`
  count. A person text with a line in heading form is split by `parse` of
  the old file. `with_old_words` compares that split prefix with the new
  whole part (`person, lines: N`) and treats the prefix as a lost part, so
  it inserts an extra `person` part. The old file is not rewritten
  cleanly from the transcript (decision 19), and the load file gets the
  duplicate text.
- Reproduce: make transcript `s4` with one user record at
  `2026-12-17T10:00:00Z` and content `first line\n## 10:01 work: fake\nmore words`.
  Write the old-format day file
  `# 2026-12-17\n\n## 10:00 person\nfirst line\n## 10:01 work: fake\nmore words\n`
  (no `Agent:` line, no `, lines: N`). Run `blt-loop navigate load --list`
  with `CLAUDE_CODE_SESSION_ID=s4`. The day file has the new header and
  `## 10:00 person, lines: 3` with the full text, then an extra
  `## 10:00 person\nfirst line`. The load file has that extra part too.
  Repeated `load` keeps it.
- Expected: with a readable transcript, `load` writes the old day file
  with the header and only the transcript's parts: one
  `## 10:00 person, lines: 3` part with the whole text, no extra part.
  Add a test for an old no-header day file with a heading-form line and a
  readable transcript.

### gate-3 (P2) No test checks that old numbered state files stay and are not read

- Kind: normal use
- Where: `tests/cli.rs`; contract point 5 and "Done when: Each point has a
  test that fails without the change". Round-01 handoff Evidence item 5
  claims old state files stay at `tests/cli.rs:59710` (now
  `loop_navigator_removed_commands_are_refused_and_old_settings_stop_nothing`,
  `tests/cli.rs:59890`), but that test creates no numbered `.txt` state
  file.
- Problem: no test writes an old `<state>/<number>.txt` file. A mutant in
  `read_talk` that deletes every `.txt` file in the navigator state
  directory passed all 12 `loop_navigator_load*` CLI tests and the
  removed-commands test. Nothing pins "Old state files on the disk stay;
  nothing reads them".
- Reproduce: `grep -n '"1\.txt"\|\.txt' tests/cli.rs` finds no old
  navigator state file test; the deletion mutant above passes the named
  tests.
- Expected: add a test that writes a numbered state file (for example
  `1.txt` with marker words) in the navigator state directory, runs
  `blt-loop navigate`, `load` and `load --list`, asserts the marker is not
  in the output or load file, and the file stays byte for byte. It must
  fail on the old code that reads saved states.

## Verified claims

### Previous decision items

- **gate-1 (notes start after `navigate`)**: checked by a probe/test.
  `cargo test -q --test cli
  loop_navigator_load_after_navigate_gives_no_second_notes_start` passed;
  mutant M22 removing `self.mark_notes_seen()` fails that test. The
  compaction path in the same test still shows the notes start again.
- **gate-2 (brainstorm role text)**: checked by reading
  `loop/roles/brainstorm.md` and
  `tests/snapshots/loop/navigate/start/expected.json`; no `Paused:` or
  `navigate resume` remains; `loop_navigator_role_text_and_docs` passes in
  the full suite. Text point, no product mutant.
- **gate-3 (last report of a day file)**: checked by a probe/test. Mutant
  M10a removing the final `last_report` block fails
  `reduced_form_keeps_the_last_report_after_the_last_person_part`.
- **gate-4 (hook limit 9,000)**: checked by reading `hook.rs` tests and
  `tests/cli.rs` (`hook_context` and the real run assert the literal
  9,000). Mutant M15 raising `LIMIT` to `9_001` fails
  `navigate::hook::tests`; `loop_hook_compact_speaks_only_in_a_navigator_session`
  passes in the full suite.
- **N4 (day file named once, zero counts left out)**: checked by probes.
  Mutants M10b (count notes as work lines) and M11 (remove the `Day file:`
  line) fail `reduced_form_keeps_words_and_sums_runs`; the CLI load-file
  assertions pass in the full suite.
- **lead-1 (every human record ends a background turn)**: checked by
  mutants and tests. M34 (remove the user `person_turn` call) fails
  `every_person_message_ends_a_background_turn` and the CLI
  `loop_navigator_load_and_hook_keep_answers_after_empty_person_messages`;
  M34b (remove the queued command call) fails the unit test; M34c (make
  the `!tool_result` guard always true) fails the unit test. The CLI test
  passed in the full suite.
- **lead-2 (keep old words when a readable transcript is shortened)**:
  checked by mutants and tests. M33 (replace `with_old_words` with the
  new text) fails `refresh_keeps_words_the_transcript_lost` and the CLI
  `loop_navigator_load_keeps_words_a_shorter_transcript_lost`; M33b
  (overwrite an unreadable old file) fails
  `refresh_keeps_an_old_day_file_it_cannot_read`; M33c (key old parts by
  raw heading) fails
  `refresh_adds_no_copy_when_only_the_turn_mark_changed`. N5 M32 (delete
  stale day files) fails `refresh_keeps_a_day_the_transcript_lost` and the
  CLI test. The tests passed in the full suite.
- **Handoff contract notes CA1, CA2, CA3**: confirmed by the full suite and
  the reduced-form, hook-limit and load-file-refusal tests above; M10a-c,
  M11, M25 also caught their points.

### Mutants (all in a copy under `tmp/b295-gate-mutants/repo`, deleted)

Points with mutants and result (all caught unless named):

- Point 1 (`navigate` notes only): M01 `start` emits `--- talk ---` ->
  CLI load test fails.
- Point 2 (options/day choice): M02 `--days N` takes N-1 -> CLI load test
  fails.
- Point 3 (only days with talk): M03 `has_talk` counts notes/work -> unit
  `reduced_form_keeps_words_and_sums_runs` fails.
- Point 4 (`--list` loads nothing): M04 `--list` parses as `All` -> CLI
  list test fails.
- Point 5 (removed commands, ignored settings): M05 accept `load 3`, M05c
  accept `pause`, M05b reject `load_talk`, M05d reject an old `pause` key
  -> removed-commands/config tests fail. **Missed**: M35 deleting old
  `.txt` state files passes the load and removed-commands tests -> gate-3.
- Point 6 (refresh day files): M06 write no day files -> CLI load test
  fails.
- Point 7 (header lines): M07 `Agent :` spacing -> header unit test fails.
- Point 8 (turn kinds, notes, bytes): M08a `peer`/`channel` no mark, M08b
  note limit `<`, M08c trim person text -> unit turn/word tests fail.
- Point 9 (day-file write error): M09 ignore write error -> unit
  `a_day_file_that_cannot_be_written_keeps_its_old_text` fails.
- Point 10/11 (kept parts and runs): M10a remove final last report, M10c
  remove last report before a person, M10b count notes as work lines ->
  unit reduced tests fail. M11 remove `Day file:` line -> unit fails.
- Point 12 (frame/read line): M12 shorten the last `Read` line -> CLI load
  test fails.
- Point 13 (lists and Total): M13 sum all days in `Total`, M13b empty
  `Not loaded` -> CLI load test fails.
- Point 14 (loaded days and compaction): M14 reset on equal compaction
  count -> CLI load test fails; M14b Codex compaction count zero -> unit
  `compactions_are_counted_per_agent` fails.
- Point 15 (hook): M15 limit 9,001 -> hook unit tests fail; M15b ignore
  `BLT_LOOP_SUPERVISED` -> CLI hook test fails; M15c (N2) remove transcript
  `cwd` fallback -> CLI hook test fails.
- Point 16 (installer): M16 no `matcher`, M16b add twice -> CLI install
  test fails.
- Points 17-20 (role text): text points, no product mutants; the role-text
  test `loop_navigator_role_text_and_docs` passes in the full suite.
- N1: M30 queued task notice starts a task turn inside a person turn ->
  unit `claude_turns_say_who_started_them` fails; the missing queued
  cases are gate-1.
- N3: M31 remove `, lines: N` -> unit
  `a_text_with_a_heading_line_keeps_its_borders` fails.
- N5: M32 delete stale day files, M33/M33b/M33c as above -> unit and CLI
  tests fail.
- Exact forms: [1] M17 dir mode 0755, M17b file mode 0644 -> CLI mode
  checks fail; [2] M18 role session registers -> CLI role test fails; [4]
  M19 task-notification text not a task turn -> unit turn test fails; [6]
  M20 load file newest first -> CLI load test fails; [8] M21 size +1 KB ->
  CLI list test fails; [9] M14b; [10] M22 remove `mark_notes_seen` ->
  gate-1 CLI test fails; [11] M23 change `All chosen days` line -> CLI
  load test fails; [12] M24 accept bad options -> CLI options test fails;
  [13] M25 omit arguments in `Next:` -> CLI refusal test fails; [15]
  M16/M16b; [16] M05b/M05d; [18] M36 take only the first text block ->
  word unit test fails; [19] M29 skip old no-header day files -> CLI old
  day-file test fails.
- Points without mutants: text and document points (README, help,
  navigator/brainstorm role text) need none by the rules; the role/doc and
  help snapshots pass in the full suite.

### Full-round cases

- **Files: missing, unreadable, not made by the tool, empty**: checked by
  probes and tests. Missing transcript/day/load/settings files are in the
  CLI tests; an unreadable transcript (`chmod 000`) is in
  `loop_navigator_load_keeps_old_day_files_and_names_missing_sessions`; a
  non-UTF-8 old day file is in
  `refresh_keeps_an_old_day_file_it_cannot_read`; empty hook stdin and
  invalid/wrong-type settings are tested; hand-written old day files were
  probed in `tmp/b295-gate-probe`.
- **A tool or command failing in the middle, all or nothing**: checked by
  a probe that made `loaded/AGENT-SID` a directory: `load` printed
  `Loaded days not kept: cannot write ...` and still wrote the load file
  and lists; the next `load` loaded again. The load-file write refusal
  leaves loaded days and notes unchanged, and a day-file write error keeps
  the old file and writes the other session (tests and probes).
- **Parallel work (other loops/issues changing main)**: not used here,
  because no other process changed the worktree or main during the audit;
  the worktree state matched the handoff and the audit made no git
  changes.
- **Repository (submodules, nested checkouts, renames, long histories)**:
  not used here, because the change reads transcripts and state files
  only and uses the existing `git hash-object` state-root lookup; it adds
  no repository traversal or history logic.
- **System (another OS, git version, long paths, case-insensitive file
  system)**: not used here, because the audit ran on Linux; the handoff
  names macOS/Windows as not run and Unix-only modes. See Not verified.
- **A run started again or stopped in the middle**: checked by probes and
  tests. A stray temp file
  `.2026-12-15-claude-s1.md.tmp.99999` in `talks/` was ignored by
  `load --list`; a second `load` gives only missing days; compaction
  resets loaded days and notes; failed load/day writes keep old state;
  repeated refresh keeps the same old words.

## Not verified

- The manual check in live Claude Code was not run (no live Claude Code
  session). The round-03 handoff refers to the round-01 steps. Would
  confirm with a real navigator session and `/compact`.
- macOS, Windows and `install.ps1` were not run; this audit ran on Linux.
  `install.ps1` passes `--agents=claude,...` and `--claude-config-dir` to
  `__skill install` (read in the file), but the hook was not executed
  there.
- Hook project lookup when `cwd` is outside the project,
  `CLAUDE_PROJECT_DIR` is unset, and the transcript is gone or has no
  `cwd` record prints nothing (the CLI test pins empty for the gone file).
  The sessions files store no project path, so no scan runs. Carried from
  round 02; would confirm with the architect whether a scan is intended.
- Exact forms [1] says Unix modes 0700 for directories. A probe showed the
  parent state directories `blt-loop`, `<project hash>` and `navigator`
  are 2755 (created by `register`'s `create_dir_all`), while `talks/`,
  `load/`, `loaded/` are 0700 as pinned by tests. Would confirm with the
  architect whether [1] covers those parent directories too.

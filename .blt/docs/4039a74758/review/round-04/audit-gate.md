# Audit: B295, round 04 (gate)

## Verdict

no findings (P1: 0, P2: 0, P3: 0)

## Code state

Matches the handoff: worktree `/config/workspace/Billet-b295`, branch
`b295-load-the-navigator-s-talk-with-one-simple-command`, HEAD
`a99d0fe869f02551832de00916aaf73adfeb9418`, diff `51092a11520f`, untracked
`e69de29bb2d1`. No code, test, document or git state changed during the
audit. I read the whole change against `main` and the new files `load.rs`,
`hook.rs` and `transcripts.rs`, plus the role texts, help and README. The
mutant copy and probe files were in the worktree `tmp/` and were deleted.

## Findings

None.

## Verified claims

### Previous decision items (round 03)

- **gate-1 queued notices and turns**: checked by tests and a mutant.
  `src/loop/navigate/talk.rs:618-630` classifies a queued command with
  `commandMode: "task-notification"` and a prompt of only
  `<task-notification>` or `<channel ...>` blocks as a notice; `talk.rs:121`
  `queued_notice` starts a turn only when `running` is false; `talk.rs:659`
  ends a turn at a Claude `turn_duration` record. The unit test
  `queued_notices_follow_the_turn_rules` and the CLI test
  `loop_navigator_load_and_hook_read_queued_notices_as_notices` passed
  (`cargo test -q --test cli loop_navigator_load_and_hook_read_queued_notices_as_notices`).
  Mutant M17 (always start a turn for a queued notice) failed the unit test.
  The handoff's real-talk probe was repeated on the local transcripts
  without side-chain and `isMeta` records: 1,040 queued commands in 1,230
  transcripts, 0 at the start or after `turn_duration`.
- **gate-2 old no-header day file with a heading line**: checked by tests
  and a mutant. `src/loop/navigate/talk.rs:1025` checks whether old words
  are inside a fresh part when the old file has no `Agent:` line;
  `with_old_words` then writes the new text with the header and no extra
  part. Unit test
  `refresh_writes_an_old_day_file_with_a_heading_line_once` and CLI test
  `loop_navigator_load_writes_an_old_day_file_with_a_heading_line_once`
  passed. Mutant M22 (turn the no-header check off) failed the unit test.
  The N5 test `refresh_keeps_words_an_old_day_file_has_and_the_transcript_lost`
  also passed.
- **gate-3 old numbered state files**: checked by the CLI test
  `loop_navigator_reads_no_old_numbered_state_and_keeps_it`: it writes
  `1.txt` and `2.txt` with `OLD-STATE-MARKER`, runs `navigate`, `load`,
  `load --all` and `load --list`, finds no marker and no `saved state` in
  the output or load file, and finds both files byte for byte. Mutant M05d
  (delete `.txt` files in `read_talk`) failed that test.
- **CA1, CA2, CA3 and earlier items**: the reduced-form tests, hook unit
  tests (`navigate::hook::tests`, 5 passed), install test and full suite
  passed; mutants M11a/M11b, M15a and M26 failed their focused tests.

### Mutants

All mutants ran in a copy of the repository under the worktree `tmp/` and
were caught by the named focused tests. Result: 49 caught, 0 missed.

- Point 1 (`navigate` notes only): M01 caught by the load CLI test.
- Point 2 (options and day choice): M02 (`--days N` off by one) caught.
- Point 3 (only days with a talk; no-talk day reads no other day): M03
  (`has_talk` counts notes/work) and M03b (`--day` with no talk falls back
  to all days) caught.
- Point 4 (`--list` loads nothing): M04 (treat `--list` as a load) caught
  by `loop_navigator_load_list_sizes_the_new_talk_and_loads_nothing`.
- Point 5 (removed commands and old settings): M05a (`load 3` accepted),
  M05b (`load_talk` rejected), M05c (old `pause` key rejected), M05d (old
  `.txt` state files deleted) and M05e (`load --talk` accepted) caught.
- Point 6 (refresh writes day files): M06 (skip the day-file write) caught.
- Point 7 (day file header): M07 (`Agent :` spacing) caught by
  `day_files_start_with_agent_session_and_transcript`.
- Point 8 (turn kinds, notes, byte-for-byte words): M08a (`channel` turn
  mark dropped), M08b (note limit 1,999) and M08c (`person` text trimmed)
  caught.
- Point 9 (day-file write error keeps old file and continues): M09
  (ignore write error) caught by
  `a_day_file_that_cannot_be_written_keeps_its_old_text`.
- Point 10 (kept person/navigator/last reports): M10a (final last report
  not kept) and M10b (last report before a person not kept) caught.
- Point 11 (run summary and counts): M11a (count notes as work lines) and
  M11b (keep zero counts) caught by `reduced_form_keeps_words_and_sums_runs`.
- Point 12 (frame and read line): M12a (shorten the `Read` line) and M12b
  (change the frame) caught by the load CLI test.
- Point 13 (lists, `Total`, last lines, sizes, refusal Next line): M13a
  (`Total` of all days), M13b (`No talk on` line changed), M13c (`All
  chosen days` line changed), M13d (empty list not `none`), M24 (size +1 KB)
  and M26 (refusal `Next:` omits arguments) caught. M25 (remove
  `mark_notes_seen` after `navigate`) caught by
  `loop_navigator_load_after_navigate_gives_no_second_notes_start`.
- Point 14 (loaded days and compaction): M14a (reset on equal compaction
  count) and M14b (Codex compaction count zero) caught.
- Point 15 (hook): M15a (limit 9,001), M15b (ignore
  `BLT_LOOP_SUPERVISED`), M15c (drop transcript `cwd` fallback), M15d
  (accept any session), M15e (accept any `source`), M15f (include reports
  in exchanges), M15g (print nothing without a transcript) and M23 (drop
  `cd ROOT` from the instruction) caught.
- Point 16 (installer): M16a (no `matcher: "compact"`), M16b (add twice)
  and M16c (no message for invalid settings JSON) caught by
  `loop_install_adds_the_compact_hook_once_and_keeps_other_bytes`.
- N1: M17 caught. N2: M15c and M23 caught. N3: M18 (drop `, lines: N`)
  caught. N4: M19 (drop the `Day file:` line) caught. N5: M20 (delete
  stale day files) and M21 (drop old words from a refreshed day file)
  caught.
- Gate-1, gate-2 and gate-3 mutants: M17, M22 and M05d caught.
- Exact forms [8] size, [10] notes mark, [13] refusal Next arguments and
  [19] old no-header day file: M24, M25, M26 and M27 caught.
- Without mutants: points 17-20 and the README/help/role text changes are
  text and document points; `loop_navigator_role_text_and_docs`, the start
  snapshot tests and the full suite passed, and no removed command name
  appears in `README.md`, `loop/README.md`, role texts, help or `text.rs`.

### Full-round cases

- **Files: missing, unreadable, not made by the tool, empty**: checked by
  tests and probes. The CLI tests cover missing transcripts, day files,
  load files and settings; the unreadable transcript and sessions probes
  printed `Talk may be old: cannot read ... Permission denied (os error
  13)` and exit 0; a directory in place of a day file printed `cannot
  read the old file` and load went on; invalid and missing settings files
  kept their bytes and printed a message; empty hook stdin and invalid
  hook JSON printed nothing with exit 0; hand-written old day files and
  old `.txt` state files were read or kept as the contract says.
- **A tool or command failing in the middle, all or nothing**: checked by
  tests and probes. A day-file write error kept the old file and went on
  with the other day; a loaded-state write error printed `Loaded days not
  kept: cannot write PATH: ...` and did not stop `load`, and the next
  `load` gave the same day again; a load-file write error returned exit 2
  with the stderr refusal and changed neither the loaded days nor the
  notes mark; install settings use the atomic writer; the hook writes no
  file.
- **Parallel work (other loops, other issues changing main)**: not used
  here, because no other process changed the worktree or main during the
  audit; the handoff fingerprint matched at the start and end, and the
  audit made no git changes.
- **Repository (submodules, nested checkouts, renames, long histories)**:
  not used here, because the change reads transcripts and state files
  only and keeps the existing `git hash-object` state-root lookup; it adds
  no repository traversal, submodule, rename or history logic.
- **System (another OS, another git version, long paths, a case-insensitive
  file system)**: not used here, because the audit ran on Linux; see Not
  verified.
- **A run started again or stopped in the middle**: checked by tests and
  probes. A stray `.2026-12-15-claude-st.md.tmp.99999` file in `talks/`
  was ignored by `load --all` and stayed byte for byte; old `1.txt` stayed
  byte for byte; a second `load` gave only missing days; a compaction
  record made the day load and the notes start show again; failed load
  and day writes kept old state; repeated refresh kept the same old words.

### Gates and tests

- `cargo fmt --check`: no output.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: full suite passed: 14 library tests, 180 binary tests,
  1066 CLI tests (1 ignored), 23 prompt tests, 0 failed.
- Focused tests named above passed again.

## Not verified

- The manual compact check in live Claude Code was not run; the hook
  tests parse the JSON line and check `hookEventName`, `additionalContext`,
  the 9,000-character limit and the cut rule. Steps are in the round-01
  handoff.
- macOS, Windows and `install.ps1` were not run; this audit ran on Linux.
  The handoff and architecture name the Unix-only modes and the Windows
  state-root and PATH differences.
- Exact forms [1] modes, if it covers the parent directories and the
  `started` file: a probe found `blt-loop`, the project hash directory and
  `navigator` are 0755 and `started` is 0644, while `talks/`, `load/` and
  `loaded/` are 0700 and their files are 0600. Would confirm with the
  architect whether [1] covers the parent directories and `started`.
- Hook project lookup when `cwd` is outside the project,
  `CLAUDE_PROJECT_DIR` is unset, and the transcript is gone or has no
  `cwd` record prints nothing; the CLI test pins empty for the gone file.
  The sessions files store no project path, so no scan runs. Would confirm
  with the architect whether a scan by session ID is intended (carried
  from round 03).
- Long paths, a case-insensitive file system and another git version were
  not tested; the change uses the existing state-root and path helpers.

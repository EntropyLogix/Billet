# Audit: B295, round 01 (gate)

## Verdict

changes needed

## Code state

Matches the handoff: worktree `/config/workspace/Billet-b295` has the
uncommitted change on top of main `a99d0fe`; no source file changed during
the audit. I read the diff of all changed files and the new files
`load.rs`, `hook.rs`, `transcripts.rs`.

## Findings

### gate-1 (P2) `load` prints the notes start again after `navigate` in the same session

- Kind: normal use
- Where: `src/loop/navigate.rs:2244` (`Nav::start` prints the start and
  writes only `started`), `src/loop/navigate/load.rs:259` (`show_notes` reads
  only `loaded/AGENT-SID`).
- Problem: exact forms [10] says `load` prints the notes start only when the
  session has not seen it since its last compaction. After `navigate` printed
  the notes start in a session, `load` in that same session prints the whole
  start output and role text again.
- Reproduce: in a project with a registered navigator session `s1` and a
  transcript, run `blt-loop navigate` with `CLAUDECODE=1`,
  `CLAUDE_CODE_SESSION_ID=s1`, the same `HOME` and `XDG_STATE_HOME`, then run
  `blt-loop navigate load` with the same variables. Both outputs start with
  `Role:  navigator`; the second one must not print the notes start. A probe
  in `/config/workspace/Billet/tmp/gate-probe` showed this.
- Expected: `navigate load` prints no notes start in a session that already
  saw it from `navigate` since the last compaction; it prints the lists,
  `Total` and the last line only. Add a test for `navigate` then `load` in
  one session.

### gate-2 (P2) The brainstorm role text still names removed `navigate resume`

- Kind: normal use
- Where: `loop/roles/brainstorm.md:17-18`, snapshot
  `tests/snapshots/loop/navigate/start/expected.json:87`.
- Problem: issue point 5 removes `pause` and `resume`, and "Done when" says
  README, help and role texts name no removed command. The brainstorm role
  still has step 4: if the output has a `Paused:` line, the result cannot be
  saved until the person agrees to `blt-loop navigate resume`. The command no
  longer exists and `brainstorm.rs` no longer prints `Paused:`.
- Reproduce: run `blt-loop navigate brainstorm pricing` in a project with
  notes, or read `loop/roles/brainstorm.md`. The printed role text contains
  `Paused:` and `blt-loop navigate resume`.
- Expected: remove the pause step from the brainstorm role text (renumber if
  needed), update the start snapshot, and make the role text test reject
  `Paused:` and `navigate resume` in every role text.

### gate-3 (P2) No test catches removal of the last report of a day file

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:1141-1143`, test
  `reduced_form_keeps_words_and_sums_runs` in `talk.rs`.
- Problem: exact forms [7] keeps "the last report of all", which is the last
  report of each day file. The existing reduced-form tests put a person part
  after the last report, so "the last report before each person part" also
  keeps that report. A mutant that deletes the final
  `if let Some(report) = last_report { kept[report] = true; }` block leaves
  all 9 `loop_navigator_load_*` CLI tests and the reduced-form unit test
  passing.
- Reproduce: in a copy of the repository, delete that block at
  `talk.rs:1141-1143`, then run
  `cargo test --bin blt-loop reduced_form_keeps_words_and_sums_runs` and
  `cargo test --test cli loop_navigator_load_`. Both pass.
- Expected: add a test day file where reports come after the last person part
  and no later person part follows. The load file must keep the last report
  text and turn the earlier reports and work lines into one summary line. The
  test must fail without the final last-report block.

### gate-4 (P2) Hook size tests do not pin the 9,000-character limit

- Kind: normal use
- Where: `src/loop/navigate/hook.rs:9`, `hook.rs:192` (tests use the product
  constant `LIMIT` for both the budget and the assertion), and
  `tests/cli.rs:59810`.
- Problem: exact forms [14] and "Done when" require the printed JSON line to
  be at most 9,000 characters. The hook unit tests derive both the generated
  size and the assertion from `LIMIT`. Changing `LIMIT` from 9,000 to 9,001
  leaves all hook unit tests and
  `loop_hook_compact_speaks_only_in_a_navigator_session` passing. The CLI
  helper checks `<= 9_001` only on a small output.
- Reproduce: in a copy of the repository, change
  `const LIMIT: usize = 9_000;` to `9_001`, then run
  `cargo test --bin blt-loop hook::tests` and
  `cargo test --test cli loop_hook_compact_speaks_only_in_a_navigator_session`.
  Both pass.
- Expected: hook size tests assert against the literal 9,000, not the
  product constant, for the budget and the line length. A test with the
  limit raised by one must fail.

## Verified claims

- Gates: `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D
  warnings` exit 0. Full `cargo test` first run exit 101 with 4
  `Text file busy` failures at `tests/cli.rs:87601` in `loop_engine_*`
  tests; the second full run exit 0 (all suites). The handoff records this
  same pre-existing flake.
- Handoff evidence: every named test and line reference is present; the full
  suite passed on the second run. I read the assertion lines for items 1-20,
  N1-N3, CA1-CA3, install and hook. I ran probes for the load output, the
  `navigate` then `load` path, the loaded-days write error, the brainstorm
  role text and the hook size boundary.
- Handoff disputed items: `, lines: N` (N3) and `cd PROJECT` in the hook last
  line (N2) are required by `navigator-points.md`; accepted. `--- talk ---`
  and `load/unknown.md` for a session with no ID are not in exact forms;
  existing tests rely on the separator and exact forms define no load file
  path for no-ID sessions. Not findings.

### Mutants

Mutants were made in a copy of the repository at
`/config/workspace/Billet/tmp/gate-mutants/repo` and each ran only the tests
for its point. Caught:

- Point 1 (navigate notes only): emit a talk separator in `start` -- caught by
  `loop_navigator_load_gives_all_days_in_one_file_and_then_only_missing_days`.
- Point 2 (options and day choice): `--days 1` takes 0 days -- caught by the
  same test.
- Point 3/6 (only days with talk): count `note` as talk -- caught by
  `reduced_form_keeps_words_and_sums_runs`.
- Point 4 (`--list` loads nothing): parse `--list` as `All` -- caught by
  `loop_navigator_load_list_sizes_the_new_talk_and_loads_nothing`.
- Point 5 (removed commands): accept `load 3` -- caught by
  `loop_navigator_removed_commands_are_refused_and_old_settings_stop_nothing`;
  reject `load_talk` in loop problems -- caught by
  `navigator_load_talk_is_ignored_with_any_value`.
- Point 6 (refresh day files): skip writing day files -- caught by the first
  load test.
- Point 7 (day file header): omit `Agent:` -- caught by
  `day_files_start_with_agent_session_and_transcript`.
- Point 8 (turn kinds, notes): drop `peer`/`channel` turn kind -- caught by
  `claude_turns_say_who_started_them`; change note limit from `<=` to `<` --
  caught by `claude_words_stay_byte_for_byte`.
- Point 9 (day file write error): stop refresh after first write error --
  caught by `a_day_file_that_cannot_be_written_keeps_its_old_text`.
- Point 11 (run counts): count notes as work lines -- caught by
  `reduced_form_keeps_words_and_sums_runs`.
- Point 12 (read instruction): shorten the last line -- caught by the first
  load test.
- Point 13 (lists and `Total`): sum all days for `Total` -- caught by the
  first load test.
- Point 14 (loaded days and compaction): reset loaded days on equal
  compaction count -- caught by the first load test.
- Point 15 (hook): ignore `BLT_LOOP_SUPERVISED` -- caught by
  `loop_hook_compact_speaks_only_in_a_navigator_session`.
- Point 16 (install): drop the compact matcher -- caught by
  `loop_install_adds_the_compact_hook_once_and_keeps_other_bytes`.
- Points 17-20 (role text): change `--days 2`, the person-decides rule, the
  `Load the rest` rule and the reset rule -- each caught by
  `loop_navigator_role_text_and_docs`.
- N1: make a queued task notice start a task turn -- caught by
  `loop_navigator_load_keeps_answers_inside_a_turn_of_the_person`.
- N2: remove the transcript `cwd` fallback -- caught by
  `loop_hook_compact_speaks_only_in_a_navigator_session`.
- N3: do not add `, lines: N` -- caught by
  `a_text_with_a_heading_line_keeps_its_borders`.
- Exact forms: [1] file mode 0644 -- caught by the first load test; [2]
  register a role session -- caught by
  `loop_navigator_role_session_is_not_registered_and_keeps_nothing`; [6] day
  order oldest first -- caught by the first load test; [8] size +1 KB --
  caught by the first load test; [9] Codex compaction count 0 -- caught by
  `compactions_are_counted_per_agent`; [10] always show notes -- caught by
  the first load test; [13] omit arguments in `Next:` -- caught by
  `loop_navigator_load_file_write_error_refuses_and_keeps_loaded_days`; [19]
  warn for a missing transcript with a day file -- caught by
  `loop_navigator_load_keeps_old_day_files_and_names_missing_sessions`; [18]
  trim person text -- caught by `claude_words_go_to_day_files_byte_for_byte`.

Missed (findings):

- Point 10/11 exact forms [7] last report of the day file: removing the final
  last-report block passed every reduced-form and load test -- gate-3.
- Exact forms [14] hook limit: raising `LIMIT` to 9,001 passed all hook tests
  -- gate-4.

Points without mutants: text/document points (README and help wording,
navigator-points role needles outside the role text tests) need no mutant per
the rules; all behavior points had a mutant.

### First-round cases

- Files: missing, unreadable, not made by the tool, empty -- checked by
  probes and tests: old day files without a header, missing transcripts,
  missing/chmod 000 transcripts, empty transcript, malformed/empty
  `settings.json`, empty hook stdin, and a day file path blocked by a
  directory.
- Tool or command failing in the middle of a change: all or nothing --
  checked by probe (loaded-days path blocked by a directory: one warning,
  load file written, lists printed) and tests (load file refusal leaves
  loaded days and notes unchanged; day file write error keeps the old file
  and other sessions are written; `write_private` removes its temp file).
- Parallel work: not used here, because no other process changed the worktree
  or main during the audit and the fingerprint matched.
- Repository: submodules, nested checkouts, renames, long histories -- not
  used here, because the change reads transcripts and state files only and
  adds no repository traversal or history logic.
- System: other OS, other git version, long paths, case-insensitive file
  system -- not used here, because this audit ran on Linux only; the handoff
  names the Unix-only modes and Windows state-root/PATH differences.
- A run started again or stopped in the middle -- checked by tests and probes:
  second load gives missing days only, compaction resets loaded days and
  notes, failed load keeps old state, blocked write leaves the old file.

## Not verified

- The manual Claude Code compaction check was not run: no live Claude Code
  session in the audit. Would confirm with a real navigator session and
  `/compact`.
- `install.ps1`, macOS and Windows were not run (Linux only).
- Hook project lookup when `cwd` is outside the project and the transcript
  is gone or has no `cwd` record prints nothing. N2 says "or the session ID
  in the `sessions` files"; the sessions file does not store the project path.
  Would confirm with the architect whether a project scan is required.

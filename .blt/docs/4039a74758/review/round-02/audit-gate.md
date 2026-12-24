# Audit: B295, round 02 (gate)

## Verdict

no findings (P1: 0, P2: 0, P3: 0)

## Code state

Matches the handoff: worktree `/config/workspace/Billet-b295` has the
uncommitted change on top of main `a99d0fe`. No worktree file changed
during the audit. I read the changed code, the new files `load.rs`,
`hook.rs` and `transcripts.rs`, the role texts, help, README and the tests.

## Findings

None.

## Verified claims

### Previous decision items

- **gate-1 (notes start after `navigate`)**:
  `src/loop/navigate.rs:2244-2248` calls `register_start`, `print_start`
  and `mark_notes_seen`. `src/loop/navigate/load.rs:208-221` writes
  `compactions N` and `notes shown` in `loaded/AGENT-SID`, after the reset
  when the transcript has a higher compaction count.
  `tests/cli.rs:59230` `loop_navigator_load_after_navigate_gives_no_second_notes_start`
  runs `navigate` then `load` in session `s1`: the second output has no
  `Role:` and no `--- talk ---`, and is the lists, `Total` and `Read` line
  only. After a `compact_boundary` record, `load` prints the notes start
  again.
- **gate-1 (same case group, other paths)**: Forced probe in a project
  with session `s1`: after `navigate` the loaded file is
  `compactions 0` and `notes shown` with no day; `load` prints no start.
  After a compaction, `navigate` first prints the start, resets the loaded
  days and writes `compactions 1` and `notes shown`; the next `load` prints
  no start and loads the day again. After a second compaction,
  `load --list` prints the day without notes start and leaves the loaded
  file byte for byte; the next `load` prints the start and loads the day.
  The role session test (`tests/cli.rs:59744`) now asserts that
  `loaded/` holds only `claude-s1`, from the navigator session.
- **gate-2 (brainstorm role text)**: `loop/roles/brainstorm.md` has step 4
  about `Paused:` and `navigate resume` removed and the step numbers fixed.
  `tests/snapshots/loop/navigate/start/expected.json` has the new role
  text. `loop_navigator_role_text_and_docs` (`tests/cli.rs:57457`) now
  rejects `Paused:`, `navigate save`, `--talk`, `navigate pause`,
  `navigate resume` and `load_talk` in every `loop/roles/*.md`. Grep found
  no removed command in `loop/roles`, `loop/README.md`, `README.md`,
  `src/loop/help.rs` or `src/loop/text.rs`; the only `pause` text is the
  required note that an old `.state.json` key is ignored.
- **gate-3 (last report of a day file)**:
  `reduced` in `src/loop/navigate/talk.rs:1120-1186` keeps the final
  `last_report` of each day file. The new test
  `reduced_form_keeps_the_last_report_after_the_last_person_part`
  (`talk.rs:2708`) has reports after the last person part and no later
  person part; it asserts the last report text and one line for the
  earlier reports and work lines. CA1 edge runs stay covered by
  `reduced_form_keeps_words_and_sums_runs` (`talk.rs:2655`).
- **gate-4 (hook limit 9,000)**:
  `src/loop/navigate/hook.rs:180` has its own `const MAX: usize = 9_000;`
  and uses it for the budget and the line check;
  `tests/cli.rs` `hook_context` checks the line without its newline
  against `9_000`, and `loop_hook_compact_speaks_only_in_a_navigator_session`
  (`tests/cli.rs:59899`) asserts a real hook run gives exactly 9,000
  characters for a 20,000-character text. The multi-byte at-limit, long
  part and escaped control character cases stay in `hook.rs`.
- **N4 (day file named once, counts of 0 left out)**:
  `reduced` (`talk.rs:1144`) starts each day file part with
  `Day file: PATH`; summary lines are `(HH:MM-HH:MM: R reports, W work lines)`
  with a zero count left out and no path; a run of only notes is
  `(HH:MM-HH:MM)`. `load.rs:39` frame text, `loop/README.md:1049-1121`
  and the exact CLI load-file assertions match this form.
- **N4 (same case group)**: Unit tests cover runs before the first and
  after the last kept part, a day file with no kept part, a day file with
  no parts, and notes-only runs. CLI load tests assert the exact load file
  text, including `# DAY`, `Day file: PATH`, header lines and summary
  lines, for Claude Code, Codex and Agy.

### Mutants

Made in a copy of the repository at `tmp/gate-audit-02/repo` (deleted at
the end), each run with only the tests for its point:

- **gate-1**: remove `self.mark_notes_seen();` from `navigate.rs` ->
  `loop_navigator_load_after_navigate_gives_no_second_notes_start` fails
  (the second output prints `Role:`). Caught.
- **gate-1 role session**: make `role_session()` return `false` -> the
  role session test fails (session `claude:role1` is registered). Caught.
- **gate-3**: remove the final `if let Some(report) = last_report` block
  in `talk.rs` -> `reduced_form_keeps_the_last_report_after_the_last_person_part`
  fails. Caught.
- **gate-4**: change `LIMIT` from `9_000` to `9_001` ->
  `a_multi_byte_text_at_the_limit_stays_whole`,
  `one_long_part_keeps_its_heading_and_end` and
  `escapes_count_against_the_limit` fail; the CLI hook test fails at
  9001 vs 9000. Caught.
- **N4 counts**: always emit zero counts -> both `reduced_form` tests
  fail. Caught.
- **N4 day file name**: remove the `Day file:` line -> both
  `reduced_form` tests fail. Caught.
- Points without mutants: gate-2 is a role text point (`loop/roles/brainstorm.md`
  and snapshot), so it needs no mutant; the README/frame text part of N4
  needs no mutant; the same-group probes above need no mutant. Points fixed
  in round 01 keep the round-01 mutants and pass in the full suite.

### Gates and handoff claims

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (CLI: 1061 passed, 1 ignored; `loop_prompts`:
  23 passed; unit and lib suites passed).
- I read the assertion lines named in the handoff and ran the full suite.
  The fixes described in the handoff are present in the code and tests.
- Round-01 contract points checked again where round-02 touched their
  path: old day files without a header, removed commands and old
  `load_talk`/`pause` settings, load-file refusal and day-file write
  problem lines, hook install, and role text rules are covered by passing
  tests in the full suite.

## Not verified

- The manual check in Claude Code was not run (no live Claude Code
  session). The round-02 handoff points to the steps in the round-01
  handoff. Would confirm with a real navigator session and `/compact`.
- macOS, Windows and `install.ps1` were not run. This audit ran on Linux.
- Hook project lookup when `cwd` is outside the project,
  `CLAUDE_PROJECT_DIR` is unset and the transcript is gone or has no `cwd`
  record prints nothing. The sessions files store no project path, so no
  project scan runs. Carried from round 01; would confirm with the
  architect whether a scan is intended.

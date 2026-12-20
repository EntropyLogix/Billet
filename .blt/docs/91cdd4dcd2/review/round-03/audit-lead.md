# Audit: B226, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B226` reported a match to the handoff in
`/config/workspace/Billet-b226`: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`,
diff `8245f35f28dc`, untracked `e69de29bb2d1`. I read the diff from that
base, the issue, architecture, contract audit and both prior decisions.
No `Contract notes:` IDs. No other report in round 03.

## Findings

### lead-1 (P1) A failed live add leaves the whole command applied

- Kind: forced failure
- Where: `src/loop/cruise.rs:1034-1038`, `src/loop/engine.rs:1088-1095`
- Problem: The live add publishes all issue states, the queue and the roster
  before it clears old session files. A failure in that last step returns
  an error but leaves the add and any live changes in place. Round 02 D1.
- Reproduce: Start B1. In B2's state, write `sessions/stale` and make
  `sessions` read-only (`0555`, as a non-root user). Run `navigate cruise
  B1 B2 --profile two`. The probe got a nonzero exit, a changed B1 `run`,
  a new B2 `run`, and changed queue and roster.
- Expected: On failure, keep old sessions, issue states, wait marks, queue
  and roster for both IDs. The same command works after the block is gone.

### lead-2 (P1) A failed new start leaves a partial run and loses old events

- Kind: forced failure
- Where: `src/loop/cruise.rs:1335-1357`
- Problem: The new-run path reads and drops the ended run and writes the
  new queue before all issue states can be written. It does not use the
  same all-or-nothing rule as a live add. Point 17 and round 02 D1.
- Reproduce: Leave a run ended with unread events. Make a directory at
  B2's `run.loop-tmp`, then start B1 and B2 with `--profile two`. The
  probe got exit 2, B1's new `run`, a queue `B1\nB2\n`, and lost both
  `end` and `events` from the prior run.
- Expected: No new run or issue state on failure. The old run and its
  unread events stay as they were.

### lead-3 (P1) A kill splits a change to an old run

- Kind: forced failure
- Where: `src/loop/session_state.rs:594-619,720-751`
- Problem: A run with old separate `roles` and `run` files publishes the
  combined `run` first. Until `roles` is replaced with a link, readers use
  the old role table but read the new profile and limits from `run`.
  Point 19 and round 02 D2.
- Reproduce: Start B1 with `one` and hold its dev. Stop only the engine,
  then put its table and settings in old separate files. Run `navigate
  cruise B1 --profile two` under `strace`; kill it at the second rename
  (`-e inject=rename:error=EIO:signal=SIGKILL:when=2`). The `run` rename
  to `profile=two` and the new session limit landed; the `roles.loop-link`
  rename did not. Start the engine and release dev. The probe showed no
  `; profile two` and the next call was `lead claude B1`, from `one`.
- Expected: The row, next role, profile and session limit all come from
  one version of the state after restart. Both round limits stay.

### lead-4 (P1) An add can succeed into a run that ended while it waited

- Kind: normal use
- Where: `src/loop/cruise.rs:677,992-1038,1082-1083`,
  `src/loop/engine/driver.rs:290-301`
- Problem: The add checks the queue under the issue locks but not whether
  this is still the same live run. The driver can end it while the command
  waits on the lock of an issue not yet in the queue. Points 7 and 13.
- Reproduce: Start a run with B1 only. Hold B2's `issue.lock`. Start
  `navigate cruise B2 --profile two` and wait for it to block on that
  lock. Stop B1 and wait for `end`, then release the lock. The probe got
  exit 0, `Added:   B2`, the old run's end report, and `Next: none`.
  B2 had a `run` file, but the command removed the cruise settings.
- Expected: Do not report an add to a dead run. Start a valid new run, or
  refuse before writing B2 or reading old events.

### lead-5 (P1) A line break cuts the saved cruise default profile name

- Kind: normal use
- Where: `src/loop/cruise.rs:464-489,1376-1417`,
  `src/loop/engine.rs:1261-1289`
- Problem: The issue state now stores a profile name as data, but cruise
  still writes its saved default name into a plain line. Later commands
  read a shorter name. Points 2, 7, 10 and 15; round 02 D5 and D6.
- Reproduce: Use `two\nnight` as the default and start B1 with
  `--profile one`. Then run `navigate cruise B1 B2 --profile 'two
  night'` with a real line break in the argument. Both rows wrongly
  show `; profile two` with `night` on the next line. Add B3 with no
  option. Its table comes from `two\nnight`, but its `run` says
  `profile=two`.
- Expected: Keep the full saved default name. An explicit add or change
  to that name has no profile marker; a plain add stores that exact name.

### lead-6 (P1) A bad default role table can add an issue with no lead

- Kind: forced failure
- Where: `src/loop/cruise.rs:464-469,725-728,782-825`
- Problem: An add with no `--profile` uses the saved table without
  checking for required roles. The live change path has this check, but
  the add path treats an unreadable file as an empty table. Point 7.
- Reproduce: Start B1. Make `default.table` missing, empty, foreign
  (`not a role table\n`), or unreadable (a directory). Add another issue
  without `--profile`, with or without `--role dev=b`. The probe got
  exit 0 and `Added:` for all four cases. Each new table had no `lead`.
- Expected: Refuse before any write when the saved default table needed
  by an add is not usable. Do not take unrelated roles from the current
  loop file. An explicit valid profile can still be used.

### lead-7 (P2) The old-run test does not read old run settings

- Kind: normal use
- Where: `tests/cli.rs:64656-64661`, `src/loop/session_state.rs:744-751`
- Problem: `loop_engine_cruise_driver_drives_run_without_kind` copies a
  new combined `roles` file, with `kind` in it, before writing a separate
  `run` without `kind`. The reader ignores that separate file. The test
  cited for point 19 passes if old settings no longer work.
- Reproduce: Return `None` instead of reading the separate `run` in
  `run_value`. The cited test passes. In a probe with bare roles and a
  separate `run` that limits Claude to one session, the normal code waits
  for Claude while B1 runs; the mutant starts B2 in Claude too.
- Expected: Test with a real old table and separate run settings. Make
  the test fail when the old settings are ignored.

## Verified claims

- Round 02 D1: `loop_cruise_failed_multi_write_and_wait_write_keep_state`
  checks that a blocked temp write leaves both live states, queue and
  roster intact. A separate `strace` probe made the wait-file rename
  return `EIO` after the run-file rename. The three old files were restored.
  This does not cover cleanup after publication or a new start (lead-1
  and lead-2).
- Round 02 D2: `loop_cruise_issue_rounds_sessions_restart_and_profile_change`
  checks per-issue limits; `loop_cruise_failed_profile_write_keeps_state`
  checks the new combined state after a completed change and restart.
  It does not kill the change command between renames (lead-3).
- Round 02 D3: `loop_cruise_stop_race_adds_live_issue` and
  `loop_cruise_add_race_does_not_reset_live_issue` check both queue
  membership changes and the preserved sessions. Their run stays live
  because the other ID stays in it (lead-4 covers the last ID).
- Round 02 D4: `loop_cruise_role_change_refuses_missing_required_role_row`
  checks the refusal with no lead and success with no gate or extras.
- Round 02 D5 and D6: `loop_cruise_profile_name_with_line_break_stays_data`
  uses a line break in a non-default profile, and
  `loop_cruise_default_change_marks_add_and_change_with_saved_default`
  uses a plain saved default. The combined case fails in lead-5.
- Files: checked by a probe. Read the assertions for absent, empty,
  foreign and unreadable role tables in
  `loop_cruise_role_change_refuses_bad_roles_and_keeps_others`; a separate
  probe checked all four cases on the default for adds (lead-6), and
  another blocked cleanup of an old sessions directory (lead-1).
- A tool or command fails mid-change: checked by a probe. A late rename
  error rolled back on a live change. Failures after the live publication
  and on the new-run path did not (lead-1 and lead-2).
- A run starts again or stops in the middle: checked by a probe. The
  resumed engine read split state after the command was killed (lead-3).
- Parallel work: checked by a probe. A commit on `main` while the engine
  prepared a role did not stop the new choice from taking effect. The
  last-ID stop race lost a different issue's add (lead-4).
- Repository shapes: not used here for submodules, nested checkouts, file
  renames or long Git history. The changed paths read profiles, Billet
  state and role tables; they do not walk these parts of Git. The launch
  check still uses the existing linked worktree path.
- System: checked by a probe on Linux with Git 2.43.0, a state path over
  500 bytes, and names `a` and `A`. `--role dev=A` chose `A`. Agent name
  lookup does not use file names. Windows Clippy passed; this is not a
  run on Windows.
- Gates: `cargo fmt --all -- --check`, `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  The same Clippy gate for `x86_64-pc-windows-msvc` passed.
  `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  each passed 950 tests with one ignored.
- Text: read `loop/README.md`, `loop/SKILL.md`, `loop/roles/config.md`,
  `loop/roles/navigator.md`, `src/loop/help.rs` and `src/loop/text.rs`
  against points 17 and 20. No contract or scope change is needed.
- Mutants: one per behavior point in a scratch copy. I ran only the
  listed test for each edit. Point 20 is text only; no mutant.

| Point | One change | Test | Result |
| --- | --- | --- | --- |
| 1 | Skip checks of named entries | `loop_agents_config_show_names_and_problems` | caught |
| 2 | Allow control marks that are not white space | `loop_agents_config_show_names_and_problems` | caught |
| 3 | Do not resolve a name on the dev row | `loop_session_one_reads_named_agents` | caught |
| 4 | Start the extra audit error index at one | `loop_agents_config_show_names_and_problems` | caught |
| 5 | Do not check install for names outside profiles | `loop_agents_config_show_names_and_problems` | caught |
| 6 | Keep other extra auditors on `audit=` | `loop_cruise_audit_option_takes_one_extra_auditor` | caught |
| 7 | Save the first issue's table as default | `loop_cruise_added_profile_role_and_default_profile` | caught |
| 8 | Use profile rounds on an add despite `--rounds` | `loop_cruise_issue_rounds_sessions_restart_and_profile_change` | caught |
| 9 | Omit the keep-choice line for an attached `work --role` | `loop_work_role_options_header_and_refusals` | caught |
| 10 | Drop prior role choices on a role-only change | `loop_cruise_change_running_keeps_other_roles_and_profile_removes_them` | caught |
| 11 | Start the prepared role without checking the new table | `loop_cruise_change_while_engine_prepares_start` | caught |
| 12 | Omit `waits for an answer:` | `loop_cruise_change_at_stop_and_question` | caught |
| 13 | Keep the old choice when an issue starts a new run | `loop_cruise_choice_restart_and_leave_run` | caught |
| 14 | Print the first issue's profile in the header | `loop_cruise_added_profile_role_and_default_profile` | caught |
| 15 | Reverse the order of role choices in a row | `loop_cruise_change_running_keeps_other_roles_and_profile_removes_them` | caught |
| 16 | Omit `Roles:` on a new work run | `loop_work_role_options_header_and_refusals` | caught |
| 17 | Accept a duplicate name in one list | `loop_cruise_refusals_change_nothing_and_keep_ended_events` | caught |
| 18 | Accept `--allow-peak` on the running run | `loop_cruise_refuses_allow_peak_on_a_running_run` | caught |
| 19 | Drop `run_value` fallback for separate old files | `loop_engine_cruise_driver_drives_run_without_kind` | not caught; probe proved the break (lead-7) |

## Not verified

- No run on Windows, on a file system that ignores letter case, or with
  a different Git version. The Linux probe does not check Windows file
  replacement and restart.

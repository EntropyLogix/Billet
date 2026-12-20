# Handoff: B226, round 04

## Summary

Rework of D1 to D7 (round 03). D1 to D4 had one cause: a command wrote before
it knew that the whole command could go through. It is fixed in one place,
`session_state::publish_writes`, and used by a live add, a live change, a new
start and the `work` start. D3 has a second cause: two files (`roles` and
`run`) told which state counts. Now one file does. D5, D6 and D7 are fixed in
`cruise.rs` and in one test.

## Changes

- `src/loop/session_state.rs`: `publish_writes(writes, aside)` stages every
  new file under a temporary name, moves old files and directories aside
  (`NAME.loop-old`), renames the new files, and on an error puts back the old
  files of all IDs and the moved ones. It returns the moved list; the caller
  runs `drop_aside` only after success, and an error there does not fail the
  command. `SessionState` reads the table and settings from the `run` file when
  it has the `# state` mark; only else from the old separate `roles` and `run`
  files. `roles` is now only a link for people (`combined_bytes`,
  `roles_bytes`). All readers (`table_bytes`, `settings`, `run_value`,
  `set_run_value`, `no_extra_auditor_roles`) use this. The code that read
  `roles` first is gone.
- `src/loop/cruise.rs`:
  - `attempt` (the old body of `run`) is in a retry loop. A command takes the
    issue locks, then the queue lock, then reads the run again. If the run
    ended or a live run appeared, it returns `Retry` and plans again from the
    top (add to live run, or new start). Five tries, then a refusal.
  - New start: one transaction with all issue states, `roles`, `default.table`,
    queue, roster and settings. Old `events`, `events.offset`, `events.guard`,
    `end`, `driver.pid` and the old issue files are moved aside. The ended
    run is read from the aside copy and removed only after publish.
  - Live add and live change: one transaction under the queue lock. Stale
    issue files of an added ID are moved aside in it (no cleanup after publish).
  - D5: `profile` and `default_profile` in `cruise/settings` are stored with
    `encode_profile_name` and read with `decode_profile_name`.
  - D6: an add without `--profile` refuses before any write when the saved
    default table has not the five required roles (also with `--role`).
- `src/loop/engine.rs`: `issue_run_paths`, `issue_state_bytes`,
  `settings_bytes`, `read_ended_events`; removed `reset_issue_state`,
  `clear_issue_run_files`, `write_settings`, `write_roster` (unused now).
- `src/loop/engine/driver.rs`: `finish_cruise` takes the queue lock, checks the
  queue again, and does not end the run when a queued ID is unknown to the
  driver (an add that came in time). It returns whether the run ended.
- `src/loop/session.rs`: `new_run` (work start) uses `publish_writes` with the
  old files as `aside`.
- `tests/cli.rs`: six new tests, two tests changed (below).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 live add cleanup inside the change | `tests/cli.rs:69531` `loop_cruise_live_add_failed_cleanup_keeps_all_state`: B2 has a stale session dir and a blocked `sessions.loop-old/held` (mode 0555). `navigate cruise B1 B2 --profile two` fails; B1 `run`, queue, roster are the same; B2 has no `run`; its stale session is still there. After unblock the same command gives `Changed: B1` and `Added: B2`, and the stale session is gone. A read-only stale session dir of B3 does not fail an add (it is moved aside; the delete error is ignored). Code: `session_state.rs` `publish_writes`, `cruise.rs` `running_run`. |
| D2 new start keeps old events and issue state | `tests/cli.rs:69611` `loop_cruise_failed_new_start_keeps_old_run_and_events`: a directory at B2 `run.loop-tmp`. Without an old run: exit not 0, no `settings`, `queue`, `roster`, `roles`, no state of B1 and B2. With an ended run with unread events: exit not 0, `end`, `events`, `events.offset`, `settings` and `queue` are byte equal, no new state. After unblock: the old events print, then `Added: B1, B2`, `end` is gone, queue is `B1\nB2\n`. |
| D3 one version of the state | `tests/cli.rs:69683` `loop_cruise_split_old_state_change_killed_between_files_stays_whole`: separate bare `roles` and old `run` files; `--profile two` change; then the kill is simulated (new `run`, `roles` put back as the old bare table). After restart the row has `; profile two`, the next call is `lead codex` (profile two) and never `lead claude`, and `limit=` and `audits=` lines are the same as before. Mutant (`combined_bytes` reads `roles`): test fails. |
| D4 recheck the run before an add | `tests/cli.rs:69740` `loop_cruise_add_waiting_for_lock_while_last_issue_stops`: the add of B2 waits on B2 lock; B1, the last issue, is stopped; the run ends; lock released. The command prints `Added: B2` in a new live run (`end` absent, queue `B2`, `dev codex B2` starts). Mutant (no live check): test fails. Code: `cruise.rs` `running_run` (check after the locks, and again under the queue lock before publish), `driver.rs` `finish_cruise`. |
| D5 full default profile name | `tests/cli.rs:69803` `loop_cruise_default_name_with_line_break_is_kept_whole`: default `two\nnight`, start with `--profile one`, then `--profile 'two\nnight'` for B1 and B2: no `; profile` in the rows, no `# choice profile` in the tables. B3 with no option gets the default table and `profile=\0two\nnight` in its state. Mutant (no encode): test fails. |
| D6 bad saved default table | `tests/cli.rs:69864` `loop_cruise_add_refuses_a_bad_saved_default_table`: `default.table` missing, empty, foreign, a directory; each with and without `--role dev=b`: refusal `the saved default roles of the run are not valid`, queue same, no B2 state. Explicit `--profile two` works with the bad table; a sound table works with no option. Mutant (check removed): test fails. |
| D7 old run with separate files | `tests/cli.rs:64634` `loop_engine_cruise_driver_drives_run_without_kind`: bare `roles` (cut before `# state`), separate `run` with `sessions={"claude":1}`, run with `--parallel 2`. The second issue waits (`waiting-agent-` in its `engine` file) and `dev claude` is not called for it until the gate opens; then both close. Mutant (ignore `sessions` in the old read): test fails. |
| Tables written in `run` | `tests/cli.rs:68887` `loop_cruise_role_change_refuses_bad_roles_and_keeps_others` now spoils the `run` file (no table, empty, foreign, directory): each refuses with `not valid`; `roles` is only a link. |
| Old loop files and old runs | Full suite: all existing tests pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `git diff --check`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 75 + 844 (1 ignored) + 23 passed.
- `cargo +1.89 test --locked --quiet`: exit 0; the same counts.
- One run of `loop_cruise_peak_hours_close_wait_names_the_next_free_agent`
  failed once under full load (`agent codex` in the wait line); it passed alone
  three times and in the two full runs after. Not related to this change; not
  investigated further.

## Disputed

None.

## Unrelated problems recorded

None added. Other paths with the same cause (a write before the whole command
is known to pass), looked at:

- `work` start (`session::new_run`): had it; fixed with the same
  `publish_writes` (old files moved aside, deleted after publish).
- `blt-loop navigate cruise stop`: writes the stop state of each ID one after
  another, then the queue. An error in the middle leaves earlier IDs stopped.
  Not changed (not a live add, change or new start; stop is one way, to a
  stopped state).
- `wait_cruise` and `ended_run_read` remove the whole cruise directory after
  an ended run is read. A command that plans a new start in that moment goes
  through the queue lock and the `end` check, but the removal itself takes no
  lock. Not changed.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 93199df3f8dd untracked e69de29bb2d1

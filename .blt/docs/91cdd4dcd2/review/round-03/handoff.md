# Handoff: B226, round 03

## Summary

Rework fixes D1 to D6 from round 02. Issue state now lives in one combined file
per issue (`run`, with `roles` as a symlink to it on Unix; a mirror on Windows).
It holds the role table, the choice, profile, sessions and both round limits.
All readers use it, with fallback for runs of older versions. A command stages
every write (issue state, wait marks, queue and roster) before any rename, rolls
back renamed files on an error, and plans from the rechecked queue under the
issue locks. Role-only changes require the five mandatory role rows. Profile
names are stored as escaped data, not as role rows. Add and change use the
saved run default name for the choice marker.

## Changes

- `src/loop/session_state.rs`: combined state format (`# state` marker plus
  `key=value` lines), `build_combined`, `encode_profile_name` and
  `decode_profile_name`, `role_table_part`, `publish_writes` with staging,
  snapshots and rollback, `state_write_plan`, and `SessionState` methods
  `table_bytes`, `settings`, `run_value` and `set_run_value`.
- `src/loop/session.rs`: encoded profile names in choice lines; role table
  parsers cut the settings part; `valid_role_table` requires `designer`,
  `architect`, `dev`, `lead` and `closer` and does not require `gate` or extra
  auditors; new runs use the combined state writer.
- `src/loop/cruise.rs`: `running_run` rewritten to lock all live IDs, recheck
  the queue under the locks, classify add and change, plan all checks before
  any write, publish staged writes with rollback, use the saved run default in
  add and change, and carry wait clearing in the same staged write.
- `src/loop/engine.rs`: `cleared_waits` computes new wait bytes without a
  write; run state writes use `set_run_value`; reset and ended-run files use
  the combined state; role table readers cut settings.
- `src/loop/engine/driver.rs`, `src/loop/work.rs`, `src/loop/session.rs`,
  `src/loop/answer.rs`, `src/loop/proposals.rs`: run values go through
  `SessionState::run_value` and `set_run_value`; table reads use
  `table_bytes`.
- `tests/cli.rs`: five tests for the round-03 cases and one old format check
  updated to line checks.
- `tests/snapshots/loop`: expected state snapshots updated for the combined
  state file and `roles` link.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 write errors keep all state | `tests/cli.rs:69056` `loop_cruise_failed_multi_write_and_wait_write_keep_state`: with B1 and B2 running and B3 to add, a directory at B2 `run.loop-tmp` makes the command fail before any rename; B1/B2 roles and engine bytes, queue and roster are unchanged and B3 has no roles or run; the same command changes B1/B2 and adds B3 after removing the blocker. Blocking `engine.loop-tmp` on a profile change leaves roles, run and engine bytes unchanged; unblocked change succeeds. Code: `src/loop/session_state.rs:541` stages all temp files, snapshots old files and restores earlier renames on error; wait bytes are in the same write list (`src/loop/engine.rs:260`). |
| D2 one state change for choice, table, profile and limits | `src/loop/session_state.rs:471,541,594` builds one combined file and writes it with a temp file and rename; `src/loop/session_state.rs:720-760` readers use that file only, with old-run fallback. `tests/cli.rs:67490` `loop_cruise_issue_rounds_sessions_restart_and_profile_change`: profile change keeps `limit=5` and `audits=5`, sets `sessions={"codex":2}`, and a kill/restart keeps them. `tests/cli.rs:68793` `loop_cruise_failed_profile_write_keeps_state`: roles and run bytes stay equal before and after restart. A dedicated kill between command renames was not run; profile change writes the one state file before the engine wait file. |
| D3 plan add and change from the locked queue | `tests/cli.rs:69221` `loop_cruise_stop_race_adds_live_issue`: stop B2 while a change of B1 and B2 waits for B1 lock; the command rechecks the queue under both issue locks, adds B2 with the role option, prints `Changed: B1` and `Added: B2`, and the queue and B2 roles match. `tests/cli.rs:68696` `loop_cruise_add_race_does_not_reset_live_issue` still passes and keeps B2 sessions and other roles. Code: `src/loop/cruise.rs:629`. |
| D4 mandatory role rows | `tests/cli.rs:69306` `loop_cruise_role_change_refuses_missing_required_role_row`: removing the `lead` row makes `--role dev=b` refuse with `not valid` and unchanged bytes; restoring the full table without gate or extras succeeds. `src/loop/session.rs:452` requires `designer`, `architect`, `dev`, `lead` and `closer`. |
| D5 profile name as data | `tests/cli.rs:69365` `loop_cruise_profile_name_with_line_break_stays_data`: profile `two\nnight` is selected, no line `night` appears in the roles file, the row reads it back after engine kill/restart, and `--role lead=b` keeps it and the selected roles. `src/loop/session_state.rs:333,354` escapes and decodes names; `src/loop/session.rs:288,310` stores and reads choice profile names encoded. |
| D6 saved run default in choice rows | `tests/cli.rs:69425` `loop_cruise_default_change_marks_add_and_change_with_saved_default`: after changing the loop default from `one` to `two`, add of B3 and live change of B1 with `--profile two` both show `; profile two`; `--profile one` with no role clears the choice marker and reads current entries of `one` (`dev codex`). Code: `src/loop/cruise.rs:629` compares with `defaults.profile` and `defaults.has_default`. |
| Old loop files and old runs | Full suite includes old loop file tests and `loop_engine_cruise_driver_drives_run_without_kind`; `SessionState::settings` and `run_value` fall back to the separate `run` file when `roles` has no combined marker. |
| Contract notes | None. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 75 + 838 passed (1 ignored) and 23 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; the same counts.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 8245f35f28dc untracked e69de29bb2d1

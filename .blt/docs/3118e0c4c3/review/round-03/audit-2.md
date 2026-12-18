# Audit: B192, round 03 (2)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff d94580a1187b untracked e69de29bb2d1). `blt-loop fingerprint` gives the same value after the audit. Mutants and probes ran in copies in the ignored `tmp/` of the worktree; the copies are deleted. The worktree is unchanged.

## Findings

None.

## Verified claims

- Round-02 decision D1 (lead-1): done. `tests/cli.rs:57646` `loop_engine_session_limit_keeps_busy_agent_for_round` and `:57724` `loop_engine_session_limit_no_agent_left_after_all_used_with_sessions` read and run; both pass alone and in the full suite. Read in code: `process_completed` marks only the entry that ran with `used-{role}-{round}-{entry}` on a usage limit (`src/loop/engine/driver.rs:740`) and stops only when every entry is in `used_entries` (`:747-764`); `pick_role_setting` (`:1625`) skips `used` entries, takes the first free unused entry, and returns `Wait` for the first unused busy agent; `note_waiting_agent` (`:1365`) dedups the wait line.
- D1 mutants, each in a new copy and run only for its test:
  - never return `Wait` (delete the `busy = Some(...)` block in `pick_role_setting`): `keeps_busy_agent_for_round` fails with `Stop: B2 round 01: no agent left`. Caught.
  - change the all-used check `.all(...)` to `.any(...)` (`:748-751`): `keeps_busy_agent_for_round` fails with the same false stop. Caught.
  - stop when every entry that has a `sessions` limit is used: `no_agent_left_after_all_used_with_sessions` fails with `Stop: B1 round 01: no agent left` and `Agents tried: claude` after claude only (codex not tried). Caught.
  - remove the wait-line dedup guard in `note_waiting_agent` (`if true`): `keeps_busy_agent_for_round` fails at `tests/cli.rs:57694` with 22 wait lines instead of 1. Caught.
- D1 probe: after `no agent left` with both entries used (`dev` list claude, codex, `"sessions": {"claude": 1}`, `CRUISE_LIMIT=dev:claude dev:codex`), `blt-loop answer ID again` cleared the used marks. The running driver still had the limit in its environment, so it started session 03 `dev claude` and session 04 `dev codex` again and stopped with `no agent left` again; the `engine` file ends with `used-dev-01-0=1` and `used-dev-01-1=1`. Read in code: `process_answer` clears the used prefix for `failed` and `no agent left` answers (`driver.rs:509-517`). Not a contract point; no mutant.
- Round-02 decision D2 (lead-2): done. `tests/cli.rs:57757` `loop_engine_session_limit_waiting_closer_does_not_hold_close_lock` and `:57803` `loop_engine_session_limit_manual_closer_closes_while_cruise_waits` read and run; both pass alone and in the full suite.
- D2 mutant (round 02 behavior: remove the `pick_role_setting` wait check before `close_lock::acquire_run` and the `release_run` calls on `Ok(false)`/`Err`): `waiting_closer_does_not_hold_close_lock` fails with `loop ["close", "B3"] failed: blt-loop: B2 holds the close lock; the wait timed out.`; `manual_closer_closes_while_cruise_waits` fails at `tests/cli.rs:57835` with status `review` not `closed`. Both caught.
- D2 code read: the close step (`driver.rs:1174-1221`) checks `pick_role_setting` for the closer before `acquire_run` and prints the wait line without the lock; `start_named_role` is called only in the `Acquire::Taken` arm, and `Ok(false)`/`Err` release the run lock; `note_close_wait` (`:1389`) uses the first closer entry not in `used_entries`. `loop_engine_closer_waits_for_close_lock` passes in the full suite.
- Contract points with no change in this round (read in the diff and the handoff; tests pass in the full suite): `loop_engine_session_limit_config_show_and_problems`, `loop_engine_session_limit_waits_then_starts`, `loop_engine_session_limit_work_waits_then_starts`, `loop_engine_session_limit_takes_next_agent`, `loop_engine_session_limit_waiting_takes_no_parallel_place`, `loop_engine_session_limit_started_issue_waiting_frees_place`, `loop_engine_session_limit_counts_manual_session_start`, `loop_engine_session_limit_applies_to_an_added_cruise_issue`, `loop_engine_session_limit_above_one_runs_two_then_waits`, `loop_engine_session_limit_keeps_unreadable_session_counted`, `loop_engine_parallel_profile_key_and_config_show`. `loop/README.md` `## Supervisor` (`:96-107`) and `## Navigator` (`:701-709`) describe the key in Basic English; text and configuration points: no mutant. `Agents tried:` is a text line: no mutant.
- Gates in the worktree, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 after a clean rebuild: unit tests 14 and 63 passed, `tests/cli.rs` 752 passed with 1 ignored, doc tests 23 passed, 0 failed. The first full run failed once in `loop_lookup_refuses_when_show_toplevel_fails` (`Text file busy (os error 26)` on its git shim); the test passed alone.
- `Contract notes`: the header gives no `Contract notes:` IDs and `blt show B192` has no `Contract notes:` section; no missing ID.

## Not verified

- The handoff's claim that `keeps_busy_agent_for_round` and the two closer tests fail with a copy of the round 02 source was not rerun with that source: the round 02 source is not kept in the repository. Mutants that restore the round 02 D1 and D2 failure modes make the tests fail (see above). A copy of the round 02 `driver.rs` (fingerprint `diff 39cb36a4cf2a`) would confirm the exact outputs in the handoff.
- The first full test run had one unrelated failure (`loop_lookup_refuses_when_show_toplevel_fails`, `Text file busy`); it passed alone and the full suite passed on the next run. Loaded-machine flakiness of older tests is as round 02 noted.
- Windows was not run. `File::lock` and `pid_running` behavior on Windows is not checked here.

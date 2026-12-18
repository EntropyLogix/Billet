# Handoff: B192, round 03

## Summary

Fixed D1 and D2 from round 02. Entries that were only busy are not marked
used; a usage limit marks only the entry that ran, and a role waits for
the first unused busy entry instead of stopping with `no agent left`.
`Agents tried:` lists only entries with a usage limit. A closer waits for
its agent before taking the close lock; a failed or waited closer start
releases the lock. Closes still take the lock one at a time and launch
the closer only while holding it.

## Changes

- `src/loop/engine/driver.rs:1600`: `RolePick`, used-entry helpers
  (`used_prefix`, `used_key`, `used_entries`) and `pick_role_setting`
  pick the first entry without a usage limit that is free, wait for the
  first unused busy entry, and report used entries only when every entry
  has a usage limit.
- `src/loop/engine/driver.rs:1446`: `start_named_role` uses
  `pick_role_setting`, returns whether it started a session, prints the
  wait line through `note_waiting_agent`, and stops with
  `no_agent_left_stop` only when all entries are used.
- `src/loop/engine/driver.rs:740`, `:760`: the usage limit part of
  `process_completed` marks the started entry with `used-{role}-{round}-{entry}`
  and writes `no agent left` only when every entry is marked used, with
  `Agents tried:` built from those entries. `process_answer` (`:512`)
  clears the used marks for `again`.
- `src/loop/engine/driver.rs:1174-1223`: the close step checks
  `pick_role_setting` before `close_lock::acquire_run`; if the closer
  waits for an agent it prints the wait line without the lock. If
  `start_named_role` does not start a session after the lock is taken,
  the close step releases the run lock. `note_close_wait` (`:1389`) uses
  the first unused closer entry for the wait line.
- `tests/cli.rs:57646`, `:57724`, `:57757`, `:57803`: four new tests for
  D1 and D2.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: busy agent stays available after a usage limit of the chosen agent | `tests/cli.rs:57646` `loop_engine_session_limit_keeps_busy_agent_for_round`: `dev` list `claude`, `codex`, `"sessions": {"claude": 1}`, two issues at `--parallel 2`, `CRUISE_LIMIT=dev:codex`, `CRUISE_SLEEP=dev:3`. First issue starts `claude`; second starts `codex`, gets usage limit, prints `Step: dev B2, agent claude, round 01, waits for agent claude` once (no `no agent left`), then starts with `claude`; both issues close. Pass. |
| D1: test fails with round 02 code | In a copy in `tmp/` using round 02 `src/loop/engine/driver.rs`, the same test fails at `:57683`: output has `Stop: B2 round 01: no agent left`, `Agents tried: claude, codex`, and only `dev claude B1` and `dev codex B2` calls. Copy deleted. |
| D1: `no agent left` only when each entry had a usage limit with `sessions` set | `tests/cli.rs:57724` `loop_engine_session_limit_no_agent_left_after_all_used_with_sessions`: `dev` list `claude`, `codex`, `"sessions": {"claude": 1}`, `CRUISE_LIMIT=dev:claude dev:codex`. Both entries use a session and get `usage limit`; then `Stop: B1 round 01: no agent left` and `Agents tried: claude, codex`. Pass. |
| D1: `Agents tried:` names only started agents | `src/loop/engine/driver.rs:753-760` builds the list from entries marked used by a usage limit; the test above shows both entries were started before the stop. The busy-agent test has no `no agent left` stop and `claude` is not marked used when `codex` gets a usage limit (`:740`). |
| D1: no `sessions` key behavior does not change | `pick_role_setting` (`src/loop/engine/driver.rs:1625`) checks room only when `limits` is not empty and otherwise takes the first unused entry in list order; `loop_cruise_uses_the_next_agent_after_a_usage_limit`, `loop_cruise_stops_when_all_agents_are_limited` and `loop_modes_same_steps_and_stops` pass. |
| D2: waiting closer does not hold the close lock | `tests/cli.rs:57757` `loop_engine_session_limit_waiting_closer_does_not_hold_close_lock`: a running `claude` session holds the limit; the cruise issue waiting at `close` prints `Step: closer B2, agent claude, round 01, waits for agent claude` and the table shows `waits for agent claude`; `blt-loop close B3` with `BLT_LOOP_CLOSE_WAIT=2` starts with `Role:  closer` at once. Pass. |
| D2: test fails with round 02 code | In the same round 02 copy, `loop_engine_session_limit_waiting_closer_does_not_hold_close_lock` fails: `loop ["close", "B3"] failed: blt-loop: B2 holds the close lock; the wait timed out.` Copy deleted. |
| D2: manual closer closes while cruise closer waits for the agent | `tests/cli.rs:57803` `loop_engine_session_limit_manual_closer_closes_while_cruise_waits`: manual closer session for B1 holds the only `claude` session (`CRUISE_SLEEP=closer:3`, `BLT_LOOP_CLOSE_WAIT=2`); cruise B2 waits for agent `claude`; B1's session closes B1 (status `closed`, session `01-closer: ended, exit code 0`); then cruise B2 closes (`Step: closer B2, agent claude, round 01, closed`). Pass. |
| D2: test fails with round 02 code | In the round 02 copy the same test fails at `:57835` after `session wait B1`: B1 status is `review` instead of `closed`. Copy deleted. |
| D2: closer starts only with the lock and closes one at a time | `src/loop/engine/driver.rs:1190-1223`: `pick_role_setting` wait returns before `acquire_run`; `start_named_role` is called only in the `Acquire::Taken` arm; `Ok(false)`/`Err` release the run lock at `:1209-1218`. The existing `loop_engine_closer_waits_for_close_lock` test passes in the full suite. |
| Contract: profile key, `config --show`, bad values | `loop_engine_session_limit_config_show_and_problems` passes in the full suite. |
| Contract: two issues, one agent with limit 1, second waits then starts | `loop_engine_session_limit_waits_then_starts` (cruise) and `loop_engine_session_limit_work_waits_then_starts` (work) pass in the full suite. |
| Contract: next free agent of the role list | `loop_engine_session_limit_takes_next_agent` passes in the full suite. |
| Contract: waiting issue takes no cruise place | `loop_engine_session_limit_waiting_takes_no_parallel_place` and `loop_engine_session_limit_started_issue_waiting_frees_place` pass in the full suite. |
| Contract: limit counts manual `session start`, both ways | `loop_engine_session_limit_waiting_takes_no_parallel_place` and `loop_engine_session_limit_counts_manual_session_start` pass in the full suite. |
| Contract: limits kept for an issue added to running cruise | `loop_engine_session_limit_applies_to_an_added_cruise_issue` passes in the full suite. |
| Contract: default no limit | `loop_engine_parallel_profile_key_and_config_show` passes in the full suite. |
| Contract: README Supervisor and Navigator describe the key in Basic English | Text unchanged from round 02 at `loop/README.md:99-107` and `:701-707`; full suite passes. |

## Contract notes

No contract note IDs in the header.

## Checks run

In `/config/workspace/Billet-b192`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --locked --quiet`: exit 0; unit tests 14 and 63 passed; `tests/cli.rs` 752 passed with 1 ignored; doc tests 23 passed; 0 failed. A first full run failed once in `loop_modes_same_steps_and_stops` (round limit printed a duplicate preparation stop under load); the test passed alone and on the rerun, and the round 02 audit noted this test as flaky on a loaded machine.
- `blt-loop fingerprint`: `HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff d94580a1187b untracked e69de29bb2d1`; no untracked file warning.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b192
Branch: b192-limit-sessions-of-one-agent-at-the-same-time-in-a-loop-run
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff d94580a1187b untracked e69de29bb2d1

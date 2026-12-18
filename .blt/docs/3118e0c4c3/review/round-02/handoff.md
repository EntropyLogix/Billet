# Handoff: B192, round 02

## Summary

Fixed D1 and D2 from round 01. Added a behavior test with a
`sessions` limit above 1 and made missing or unreadable session state
keep the limit: a missing or unreadable `pid` counts as an active session
(agreeing with `session_running`), and an active session whose `info` is
unreadable or missing an agent counts as unknown and takes a place.
Unreadable project or session state gives no room. The contract and the
profile key did not change.

## Changes

- `src/loop/session_state.rs:57`: `session_active` calls `session_running`,
  so both treat a missing or unreadable `pid` as active.
- `src/loop/session_state.rs:61`, `:78`, `:85`, `:135`: `session_agent`,
  `dir_has_files`, `active_agent_sessions` (returns `Option<usize>`) and
  `agent_has_room`: an active session with unreadable `info` or no agent
  counts against the limit; an unreadable project or session folder gives
  no room; an empty session folder is skipped.
- `tests/cli.rs:57054`: `loop_engine_session_limit_above_one_runs_two_then_waits`
  covers `sessions: {"claude": 2}` with three issues at `--parallel 3`.
- `tests/cli.rs:57149`: `loop_engine_session_limit_keeps_unreadable_session_counted`
  covers a running limited session with its `pid` removed and with its
  `info` unreadable.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: test with a `sessions` limit above 1; third issue waits and starts after one frees | `tests/cli.rs:57054` `loop_engine_session_limit_above_one_runs_two_then_waits`: `sessions: {"claude": 2}`, three issues, `--parallel 3`, dev sleeps 3 s. First two start `dev claude`; table shows both `dev, round 01, running (claude)`; third prints the wait line once, later starts, all close. Pass. |
| D1: test fails when `agent_has_room` treats every limit as 1 | In a copy outside the worktree, changed `Some(count) => count < max` to `Some(count) => count < max.min(1)` in `src/loop/session_state.rs`; `loop_engine_session_limit_above_one_runs_two_then_waits` fails: `Step: dev B2 ... waits for agent claude`. Copy removed. |
| D2: removed `pid` does not let a second session start | `tests/cli.rs:57149` `loop_engine_session_limit_keeps_unreadable_session_counted`: removes `pid` of the running `dev` session of the first issue; `navigate cruise` prints no started line for the second issue and shows `waits for agent claude`. Pass. |
| D2: removed `pid` test fails with round 01 code | In a copy with round 01 `src/loop/session_state.rs`, the same test fails at the removed `pid` step: `Step: dev B2, agent claude, round 01, started`. |
| D2: unreadable `info` does not let a second session start | Same test restores `pid` and sets mode `000` on the running session `info`; `navigate cruise` prints no started line for the second issue and shows `waits for agent claude`. Pass. |
| D2: unreadable `info` test fails when only the `pid` check is fixed | In a copy where `session_active` called `session_running` but `active_agent_sessions` kept the round 01 `info` check, the same test fails at the unreadable `info` step: `Step: dev B2, agent claude, round 01, started`; the first part passes. |
| D2: `session_active` and `session_running` agree on a missing `pid` | `src/loop/session_state.rs:57` `session_active` returns `session_running(dir)`; `session_running` returns true when `pid` is missing or unreadable (`:184`, `:188`). Read in code; test above removes `pid`. |
| Contract: profile key, `config --show`, bad values | `tests/cli.rs:57584` `loop_engine_session_limit_config_show_and_problems`: passes in the full suite. |
| Contract: two issues, one agent with limit 1, second waits then starts | `loop_engine_session_limit_waits_then_starts` (cruise) and `loop_engine_session_limit_work_waits_then_starts` (work): pass. |
| Contract: next free agent of the role list | `loop_engine_session_limit_takes_next_agent`: pass. |
| Contract: waiting issue takes no cruise place | `loop_engine_session_limit_waiting_takes_no_parallel_place` and `loop_engine_session_limit_started_issue_waiting_frees_place`: pass. |
| Contract: limit counts manual `session start`, both ways | `loop_engine_session_limit_waiting_takes_no_parallel_place` and `loop_engine_session_limit_counts_manual_session_start`: pass. |
| Contract: limits kept for an issue added to running cruise | `loop_engine_session_limit_applies_to_an_added_cruise_issue`: pass. |
| Contract: default no limit | `loop_engine_parallel_profile_key_and_config_show` (same pattern in the previous round) runs two `claude` dev sessions with no `sessions` key; pass in the full suite. |
| Contract: README Supervisor and Navigator describe the key in Basic English | Text unchanged from round 01 at `loop/README.md:99-107` and `:701-707`; the full suite including `loop_shows_people_only_the_usage_forms` passes. |

## Contract notes

No contract note IDs in the header.

## Checks run

In `/config/workspace/Billet-b192`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --locked --quiet`: exit 0; `tests/cli.rs`: 748 passed with
  1 ignored; doc tests: 23 passed; 0 failed.
- `blt-loop fingerprint`: `HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 39cb36a4cf2a untracked e69de29bb2d1`; no untracked file warning.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b192
Branch: b192-limit-sessions-of-one-agent-at-the-same-time-in-a-loop-run
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 39cb36a4cf2a untracked e69de29bb2d1

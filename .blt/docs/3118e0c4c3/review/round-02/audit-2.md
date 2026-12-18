# Audit: B192, round 02 (2)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 39cb36a4cf2a untracked e69de29bb2d1). Worktree `/config/workspace/Billet-b192`; `git status --short` lists only the 8 changed files of the handoff (`loop/README.md`, `src/loop/config.rs`, `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/session.rs`, `src/loop/session_state.rs`, `tests/cli.rs`). No other auditor reports (`blt-loop status B192` shows only the lead report in round 02); the sources are `handoff.md`, `round-01/decision.md`, `round-01/audit-lead.md` and this audit. Worktree unchanged by the audit.

## Findings

None.

## Verified claims

- Round 01 decision D1: `loop_engine_session_limit_above_one_runs_two_then_waits` (`tests/cli.rs:57054`) read and run: `sessions: {"claude": 2}`, three issues at `--parallel 3`, dev sleep 3 s; first two start `dev claude`, both show `running (claude)`, third prints the wait line once, shows `waits for agent claude`, does not start before one frees, later starts; all three close. Pass. Mutant in a copy: `Some(count) => count < max.min(1)` in `agent_has_room` (`src/loop/session_state.rs:139`) makes the test fail with `Step: dev B2, agent claude, round 01, waits for agent claude` (`tests/cli.rs:57088`). Caught.
- Round 01 decision D2: `loop_engine_session_limit_keeps_unreadable_session_counted` (`tests/cli.rs:57149`) read and run (as user `abc`, so mode `000` is unreadable): removes the running dev session `pid`, `navigate cruise` starts no second dev and shows `B2  waits for agent claude`; restores `pid`, sets `info` mode `000`, same result. Pass. Mutant in a copy with the round 01 `session_active` (returns false when `pid` is missing or unreadable): the test fails at the removed `pid` step with `Step: dev B2, agent claude, round 01, started` (`tests/cli.rs:57187`). Mutant with `session_active` calling `session_running` but skipping sessions with unknown agent (`Some(None)` and `None` not counted): the test fails at the unreadable `info` step with `Step: dev B2, agent claude, round 01, started` (`tests/cli.rs:57200`). Both caught.
- Handoff Changes: `src/loop/session_state.rs:57-59` `session_active` returns `session_running`; `:61-76` `session_agent` returns `Some(Some(agent))`, `Some(None)` for readable `info` with no agent or unreadable `info`, `None` for missing `info`; `:78-83` `dir_has_files`; `:85-133` `active_agent_sessions` returns `Option<usize>` (`None` on unreadable project, issue, `sessions` or entry state; empty session folders skipped); `:135-143` `agent_has_room` gives no room on `None`. Read in code. `session_running` (`:184-200`) returns true when `exit` is absent and `pid` is missing or unreadable, so `session_active` and `session_running` agree on a missing `pid`. Handoff line numbers for `tests/cli.rs:57054` and `:57149` match the file.
- Probes beyond the handoff (copy of the repository, modified test only): removing the running session `info` file keeps the second issue waiting; rewriting `info` without an `agent=` line keeps it waiting; making the issue `sessions` directory mode `000` keeps it waiting. All three pass, confirming the "counts as unknown" and "unreadable state gives no room" claims.
- Contract point "profile key, `config --show`, bad values": `loop_engine_session_limit_config_show_and_problems` (`tests/cli.rs:57584`) passes in the targeted run and full suite. Text/configuration point; no mutant.
- Contract points "two issues, one agent with limit 1, second waits then starts" (`loop_engine_session_limit_waits_then_starts`, `loop_engine_session_limit_work_waits_then_starts`), "next free agent of the role list" (`..._takes_next_agent`), "waiting issue takes no cruise place" (`..._waiting_takes_no_parallel_place`, `..._started_issue_waiting_frees_place`), "limit counts manual `session start`, both ways" (`..._waiting_takes_no_parallel_place`, `..._counts_manual_session_start`), "limits kept for an issue added to a running cruise" (`..._applies_to_an_added_cruise_issue`) and "default no limit" (`loop_engine_parallel_profile_key_and_config_show`): all unchanged from round 01, pass in the targeted run (10 `loop_engine_session_limit_*` tests) and the clean full suite; their round 01 mutants stand.
- Contract point "README Supervisor and Navigator describe the key in Basic English": read `loop/README.md:82-110` in `## Supervisor` and `:688-712` in `## Navigator`; both describe `sessions`, the default no limit and the wait rules in Basic English. Text point; no mutant.
- Contract notes: the handoff says there are no contract note IDs in the header; `blt show B192` has no `Contract notes:` section or IDs (only one architect note). No missing-ID finding.
- Gates in `/config/workspace/Billet-b192`, default `TMPDIR`: `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` on a clean run exit 0: 14 passed, 63 passed, `tests/cli.rs` 748 passed with 1 ignored, doc tests 23 passed, 0 failed. `blt-loop fingerprint` unchanged: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 39cb36a4cf2a untracked e69de29bb2d1.

## Not verified

- Two earlier full-suite runs on a loaded machine (another loop audit ran at the same time) failed one unrelated existing test each: `loop_engine_answer_reads_issue_again_under_lock` and `loop_modes_same_steps_and_stops` (scenario `round_limit`, the work output repeats the preparation `Stop:` block). Both tests and `wait_work` are unchanged by this diff, and the outputs match the base race where `wait_work` sees the stop file before `stop_issue` appends the event block. Both pass alone and the third full-suite run passed; running those tests on the base commit under the same load would confirm the race pre-dates B192.
- Windows behavior of `std::fs::File::lock` and `pid_running` was not run; no Windows environment was available.

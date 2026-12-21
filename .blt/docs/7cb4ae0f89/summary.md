# Archive: B229

## Work

No product code changed. Three of the four test gaps were already closed by earlier tests. One gap was open and was closed in round 01:

- `tests/cli.rs` (`loop_cruise_end_retry_and_second_reader`): added the `scruise-end-retry-output` case. It points stdout to a closed Unix socket, checks the call fails, checks `end` stays and `events.offset` does not move, then checks the retry prints the end report and issue ID, rings once, and removes the run. Moving `write_offset` before `write_cruise_end_output` in a copy made the test fail.

## Decisions

- Navigator, under Adam's decision of 2026-12-20 (`general.release 366`): prepare lead only (no designer, architect, or contract audit).

## Rejected points

- Point 1 (B226 round 04 lead-4): already closed in B226 round 05. `loop_cruise_gate_off_while_running_and_gate_on_without_profile_gate` passed and caught a mutant removing `role_present`.
- Point 2 (B226 round 04 lead-5): already closed in B226 round 05. `loop_cruise_choice_restart_and_leave_run` passed and caught a mutant keeping `# choice role dev b`.
- Point 3 (B228 round 05 lead-2): already closed by B236 tests. `loop_cruise_two_fresh_starts_join_one_run` and `loop_cruise_fresh_start_joins_live_run_on_shared_issue` passed and caught removing the `run-id` write.

## Commits

`ab7bfc3fe29894c89b3df77a0dbafd6fb6bf82ec` Close the test gaps that audits found in cruise and roles

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/7cb4ae0f89/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/7cb4ae0f89/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/7cb4ae0f89/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/7cb4ae0f89/sessions.jsonl'

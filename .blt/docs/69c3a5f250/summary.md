# Archive: B237

## Work

Fixed two cruise tests that failed on macOS (`billet-mac`).

- `loop_cruise_role_lists_usage_limit_and_agent_identity`: the fault was in the test. Replaced the `CRUISE_WAIT_BEFORE_LIMIT` sleep with a gate file (`identity-limit-open`) so the usage limit runs only after the test sees the running identity line (`tests/cli.rs`).
- `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`: the fault was in the code. On Unix, concurrent state writers shared fixed temporary paths (`run.loop-tmp` and `roles.loop-link`). Serialized state writes with a per-directory lock in `src/loop/session_state.rs` and `src/loop/engine.rs`. Windows code stays under the non-Unix branch.
- Round 02 added `engine_state_write_race` and `Supervised::command_at` in `tests/cli.rs` to run 8 gated `session stop` writers against a 4 MiB state file so the test fails deterministically without the lock.

## Decisions

- Preparation (navigator, under the work contract): no designer, architect, or contract audit; lead auditor only, because the test fault had a clear contract.
- Round 01 rework (navigator, under the work contract): approved D1 to make the concurrent state-write test fail without the lock, as the lead advised, and nothing more.

## Rejected points

None.

## Commits

c4672f3 Make two cruise tests pass on macOS

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/69c3a5f250/sessions.jsonl'

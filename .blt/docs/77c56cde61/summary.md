# Archive: B230

## Work

Both faults were already fixed in `main` (commit `3f09d6b`). No product code changed. Two tests were extended in round 01:

- `tests/cli.rs` (`loop_work_attach_uses_the_combined_run_without_the_roles_link`): checks restart attachment from the combined `run` file without the `roles` link, and checks that the old split `roles` and `run` state still attaches and keeps `dev codex m-b`.
- `src/loop/session_state.rs` (`failed_link_stage_removes_the_earlier_temp_file`): writes `old run\n` before a failed `roles.loop-link` stage and checks that the saved `run` stays unchanged while `run.loop-tmp` is removed.

Both tests failed when the corresponding guard or cleanup was broken in a copy.

## Decisions

- Navigator, under Adam's decision of 2026-12-20 (`general.release 366`): prepare lead only (no designer, architect, or contract audit).

## Rejected points

None.

## Commits

`cddf904c2710fa58c47bd7e4423fa3e27be1258a` Extend tests for the saved-run restart and failed roles link

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/77c56cde61/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/77c56cde61/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/77c56cde61/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/77c56cde61/sessions.jsonl'

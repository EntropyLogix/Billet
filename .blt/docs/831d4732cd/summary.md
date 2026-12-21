# Archive: B244

## Work

Fixed the flaky and slow test `loop_cruise_peak_hours_close_wait_releases_the_close_lock` in `tests/cli.rs`:
- `cruise_wait_until_parts` now forwards `BLT_LOOP_TEST_NOW` to every follow-up `navigate cruise` poll call. Before, polls dropped it and fell back to real wall time, printing `waits for a free place` instead of `waits until 2026-12-21 04:00 UTC (codex)`.
- The test now passes `BLT_LOOP_TEST_NOW` to `env`, `added`, and `rest`.
- The test skips the `rest` wait loop when `added` already contains `second_closed`, removing the ~120s extra wait.

Accepted in round 01.

## Decisions

None.

## Rejected points

None.

## Commits

41e8936 Fix flaky close wait test
a4601e3 Close Fix flaky loop_cruise_peak_hours_close_wait_releases_the_close_lock test

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/831d4732cd/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/831d4732cd/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/831d4732cd/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/831d4732cd/sessions.jsonl'

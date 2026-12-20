# Archive: B199

## Work

Fixed two loop engine races found by `loop_engine_repeated_stop_block_appended_and_printed_once`:

- `src/loop/engine.rs`, `src/loop/cruise.rs`: wait commands (`wait_work`, `wait_cruise_issue`, `wait_cruise`) now read the stop block with `settled_stop` under the issue lock before reading events, so a stop block is shown once and an answered stop is not shown again.
- `src/loop/engine/driver.rs`: `issue_terminal` checks only a written `kind` against the other mode, and `tick_work` exits without writing work end state or events when a cruise run owns the issue.
- `tests/cli.rs`: replaced fixed waits with state waits (`wait_until`, `work_wait_until`, `cruise_wait_until`, `CRUISE_GATE`, `LONG_WAIT`) and added `loop_engine_work_driver_leaves_a_cruise_run` and `loop_engine_cruise_driver_drives_run_without_kind`.

## Decisions

None.

## Rejected points

None.

## Commits

db885ff3928fa234f3a1f3bdba335f54580fc3f4 Make the repeated stop block test stable under load

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-02/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/24024e69da/review/round-02/handoff.md'

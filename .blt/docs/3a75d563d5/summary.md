# Archive: B204

## Work

On macOS, `root_hash` spawned `git hash-object` many times and slow process start made cruise print `waits for a free place` in 18 tests. This change adds a per-process `root_hash` cache in `src/loop/session_state.rs`, checks macOS zombie processes with `sysctl` (`KERN_PROC_PID`, `SZOMB`) in `src/hold.rs`, and updates macOS test helpers and waits in `tests/cli.rs`. It adds the macOS-only test `mac_pid_running_ignores_zombie_child` and nine `root_hash_follows_*` tests so the cache follows store replacement, in-place config changes, `GIT_COMMON_DIR`, Git files in `GIT_DIR` (including trailing spaces and non-UTF-8 bytes), parent-store fallback, bare stores inside worktrees, and Git config files and includes. Unreadable config files or unresolved include paths skip the cache. Accepted in round 09 after two full macOS runs and all four Linux README gates passed.

## Decisions

- Round 01: Allow a shared same-value `root_hash` cache on all systems, require two full macOS runs in a row with worktree changes and no `CLEAN=1`, add a macOS-only zombie test, and list all four Linux README gates in the handoff.
- After round 08 (navigator note, 2026-12-19): Bound the `root_hash` cache to one process; out-of-process or in-process Git setting/store changes are out of scope for new cache keys. Keep the round-09 config key and test only if all gates pass, and add no more cache cases.

## Rejected points

- Round 01 `lead-3` (ban shared cache): The person allowed a shared same-value cache on all systems.
- Round 02, 05, 06, 08 report 2 `accepted`: Rejected because the lead's probes found stale-hash cases outside what report 2 checked.
- Round 09 removing the config key and test as out of scope: The navigator note allowed keeping them because all Linux README gates and both macOS runs passed.

## Commits

c4a1eac Fix cruise on macOS process checks and root hash cache

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-02/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-04/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-05/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-05/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-05/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-05/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-06/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-06/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-06/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-06/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-07/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-07/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-07/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-08/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-08/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-08/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-08/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-09/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-09/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/3a75d563d5/review/round-09/handoff.md'

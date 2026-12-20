# Archive: B126

## Work

Added a registry number hold file (`.blt/.hold.tmp-hold`) in `src/hold.rs` so `blt-loop receive`, `sync`, and `contribute` hold issue numbers while they run.

- `blt-loop receive`, `sync`, and `contribute` write the hold file with command, start time, and PID, refuse when a hold is active, and remove the hold on exit or stop.
- `blt add` and `blt update --number` refuse while a hold is active with `Next: wait for it to end`, without calling Git. Other commands still work.
- `blt` and `blt check` report a hold whose process is gone as left behind with a `Next:` line to remove it. On Unix, `pid_running` counts `EPERM` from `kill(pid, 0)` as running.
- `blt-loop receive` checks for a leftover temporary worktree from a stopped run at start.
- Tests cover active-hold refusal (with no Git on PATH), other commands working, left-behind holds, `EPERM` live processes of another user, a second `sync`/`receive`/`contribute` refusing, removal on stop, and leftover worktree handling.

## Decisions

- Navigator (for the person, who moved the issue out of 1.5.0 to 1.5.2): do this in Rust after the port (B129, 1.5.1).
- Round 01 (navigator, for the person): rework for `lead-1` (`EPERM` treated as gone) and `lead-2` (missing test for active hold at acquire); record `lead-3` as a proposal (B187) with a note on B126.

## Rejected points

- `lead-3` (round 01): `hold::acquire` check-then-write is not atomic. Not reproduced; `sync` has `ForkLock` and `receive` has its own lock. Proposed as B187.

## Commits

fcd65b70c62eadba4e3dc960a0837caf3b17e87a Hold issue numbers while receive, sync or contribute runs

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7aa4b7751f/review/round-02/handoff.md'

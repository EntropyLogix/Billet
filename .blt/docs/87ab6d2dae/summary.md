# Archive: B181

## Work

Fixed `output_with_limit` cleanup in `tests/cli.rs` so `output_with_limit_stops_child_that_keeps_stdout_open` stops new-group children on billet-mac (macOS 26.6.2). Commands now start in a new session with `setsid` in `pre_exec` instead of only a process group, and `stop_processes` adds PIDs found by `getsid` (`session_pids`) before `SIGTERM` and `SIGKILL`. Cause: on billet-mac, the new-group child was reparented to PID 1 with no visible `BLT_TEST_PROC_TAG` or `KERN_PROCARGS2` environment, so neither `descendant_pids` nor `tagged_processes` found it.

## Decisions

None.

## Rejected points

- `lead-1` (P3): on Linux, the test still passes without `add_session` because the env tag finds the child there. Reason: not a defect of the fix; the failure only reproduces on macOS, where 5 of 5 runs pass.

## Commits

a3c68bd Stop new-group test children by session on macOS

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/87ab6d2dae/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/87ab6d2dae/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/87ab6d2dae/review/round-01/handoff.md'

# Archive: B207

## Work

Test-only fix in `tests/cli.rs` so three loop engine tests wait for the state they check instead of a fixed time:

- `loop_engine_session_limit_again_clears_used_marks` waits for both `Stop: B1 round 01: no agent left` lines with `cruise_wait_until` and removes the 10 second deadline.
- `loop_engine_worktree_preparation_runs_one_at_a_time` waits until both handoffs record `Worktree:` (as an existing directory) and `Branch:`.
- `loop_engine_invalid_stop_file_is_treated_as_missing` waits for the rewritten stop block through a second `navigate cruise` with `LONG_WAIT` and consumes it before the answer.

Passed under CPU load (16 busy loops on 22 cores in audit, 8 in dev), plus `fmt`, `clippy`, and `cargo test`.

## Decisions

None.

## Rejected points

None.

## Commits

82fd060ef1d09981598a0c3fbd50de7001cac971 Fix flaky loop engine timing tests under load

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/36e2bce9c6/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/36e2bce9c6/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/36e2bce9c6/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/36e2bce9c6/sessions.jsonl'

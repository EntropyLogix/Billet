# Handoff: B207, round 01

## Summary

Fix the three loop engine tests so each waits for the state it checks, not a fixed time. All three pass under load.

## Changes

- `tests/cli.rs`: `loop_engine_session_limit_again_clears_used_marks` waits for both `no agent left` stops with `cruise_wait_until` and removes the 10 second deadline.
- `tests/cli.rs`: `loop_engine_worktree_preparation_runs_one_at_a_time` waits until both handoffs record `Worktree:` and `Branch:` and the worktree directory exists.
- `tests/cli.rs`: `loop_engine_invalid_stop_file_is_treated_as_missing` waits for the rewritten stop block through `navigate cruise` and consumes it before the answer.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| B207: session limit again test waits for stop state | `tests/cli.rs:61977-62025`: `cruise_wait_until` waits for `Stop: B1 round 01: no agent left`; calls claude and codex twice; `cargo test --locked --quiet --test cli loop_engine_session_limit_again_clears_used_marks -- --exact`: 1 passed |
| B207: worktree preparation test waits for recorded Worktree line | `tests/cli.rs:64526-64578`: `worktree_ready` checks `Worktree: PATH` directory and `Branch:` line; `cargo test --locked --quiet --test cli loop_engine_worktree_preparation_runs_one_at_a_time -- --exact`: 1 passed |
| B207: invalid stop file test waits for rewritten stop block | `tests/cli.rs:64973-65014`: second `navigate cruise` waits for `Stop: B1 round 00: preparation` and stop file nonempty; `cargo test --locked --quiet --test cli loop_engine_invalid_stop_file_is_treated_as_missing -- --exact`: 1 passed |
| All three pass under CPU load | 8 background `yes` processes on 22 cores; the three tests above passed in one run |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: 922 passed, 1 ignored, 0 failed (14 lib, 83 bin, 802 cli, 23 loop_prompts).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b207
Branch: b207-fix-flaky-loop-engine-timing-tests-under-load-on-macos
Fingerprint: HEAD aa4c1fb06a51c2f858bf8af47009979ca021299c diff 2f3777f90ab6 untracked e69de29bb2d1
Change: 804d9cedae4268316511a51b8159ecf0f927f2ae
Change base: aa4c1fb06a51c2f858bf8af47009979ca021299c
Change tree: 520b9d46a923bd6f89db191fef739893893a8a59

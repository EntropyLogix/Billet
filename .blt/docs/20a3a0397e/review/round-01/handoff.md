# Handoff: B294, round 01

## Summary

When a role waits for an agent under a `sessions` limit, `cruise --wait` now checks the live run and returns a reason if the wait is not normal.

Decisions:
- Cases that count: a `waiting-agent` role whose agent has a session limit, when the count succeeds and no active session of that agent exists, or when a session read fails or an active session has no readable agent. A wait with at least one readable active session of that agent stays quiet. Time waits, close waits and external role waits do not change.
- Message alone is enough: the wait return gets the reason line only. No stop is written, the issue stays waiting, and the navigator checks the issue and its agent session limit, then stops the issue if it cannot move.

## Changes

- `src/loop/session_state.rs`: split the session scan from the count and add `agent_sessions` with `Running`, `NoRunning` and `Uncountable`. `active_agent_sessions` keeps the old count rules, including unreadable issues and unknown-agent sessions.
- `src/loop/cruise.rs`: add `agent_wait_reasons` to scan the issue state dirs of the current run without extra `blt` calls, and include its reasons in `--wait` returns and polling. New reasons: `no running session of agent AGENT` and `cannot count the sessions of agent AGENT`.
- `loop/README.md` and `loop/roles/navigator.md`: describe the new wait reasons and the quiet busy wait. Update the two navigator snapshots.
- `tests/cli.rs`: add CLI tests for cannot-count, no-running-session and busy-quiet cases. `src/loop/session_state.rs`: add unit tests for the scan states.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Wait with no running session returns a reason | `tests/cli.rs:87921`; `cargo test --locked --test cli loop_cruise_wait_returns_when_waiting_agent_has_no_running_session --quiet` passed; without `src/loop/cruise.rs` changes it failed with `Reason: wake. Nothing needs an answer...`. Unit case at `src/loop/session_state.rs:1508`. |
| Cannot count sessions returns a reason | `tests/cli.rs:87888`; `cargo test --locked --test cli loop_cruise_wait_returns_when_waiting_agent_sessions_cannot_be_counted --quiet` passed; without `src/loop/cruise.rs` changes it failed with `Reason: wake...`. Unit cases at `src/loop/session_state.rs:1492` and `:1530`. |
| Busy agent wait stays quiet | `tests/cli.rs:87955`; `cargo test --locked --test cli loop_cruise_wait_stays_quiet_for_a_busy_agent --quiet` passed and returned `Reason: wake`, not an agent reason. |
| Message alone, no stop | `tests/cli.rs:87888` and `:87921` assert `!out.contains("Stop: ")`; both passed. Code adds only a return reason. |
| Existing session limit behavior kept | `cargo test --locked --bin blt-loop --quiet` passed 164 tests, including `session_limit_counts_running_issue_sessions_with_a_navigator_sessions_file` and `session_limit_gives_no_room_for_an_issue_with_a_sessions_file`. |
| Wait polling adds no `blt` calls | Existing `loop_cruise_wait_without_a_stop_calls_blt_only_a_few_times` passed in `cargo test --locked --quiet`. |
| Docs and snapshots | `cargo test --locked --test loop_prompts --quiet` passed 23 tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14 lib tests, 164 blt-loop tests, 1080 CLI tests (1 ignored), 23 prompt tests; 1281 passed, 1 ignored.
- New CLI tests and unit tests passed as listed above.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b294
Branch: b294-tell-the-navigator-when-a-role-waits-for-an-agent-that-nobody-uses
Fingerprint: HEAD dae83066aabdb7133a518343d9084425408d1176 diff f6e974b32aa9 untracked e69de29bb2d1

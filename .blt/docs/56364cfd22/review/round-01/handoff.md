# Handoff: B272, round 01

## Summary

`blt-loop navigate cruise --wait [--wake MINUTES|off]` added. It waits with no 9 minute limit and returns only for a reason. Other steps stay unread and print once, in order, at the next return.

## Changes

- `src/loop/cruise.rs`: options `--wait` and `--wake`; `wait_cruise` takes a `WaitMode`. In wait mode there is no `BLT_LOOP_WAIT` limit. The reasons are: `Stop:` line, closed issue, end of the run, `usage limit` step, `waits until` step, channel message. A return starts with `Reason: ...`. A wake returns the one line `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake N again` and consumes no event. Test hook: `BLT_LOOP_TEST_WAKE_SECONDS`.
- A waiter that finds its events taken by another waiter goes on waiting (no reason in what it took).
- `--wake` without `--wait`, a bad value, or a repeated option is refused.
- Usage in `src/loop/help.rs`, `src/loop/text.rs`; `README.md` (which variable belongs to which command); `loop/README.md`; `loop/roles/navigator.md` (background wait, `--wake` below the cache time).
- Snapshots: `tests/snapshots/usage.json`, `loop/navigate/place`, `loop/navigate/start`. Old usage strings in `tests/cli.rs` updated.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Return for a stop; other steps printed in order; none after | `loop_cruise_wait_returns_for_a_stop_and_prints_other_steps_in_order` |
| Return for a closed issue and the end | `loop_cruise_wait_returns_when_the_issue_closes_and_the_run_ends` |
| Return for a usage limit | `loop_cruise_wait_returns_for_a_usage_limit` |
| Return for a wait for a reset or peak hours | `loop_cruise_wait_returns_when_a_role_waits_for_the_end_of_peak_hours` |
| Return for a message | `loop_cruise_wait_returns_for_a_message_in_the_channel` |
| No return for other steps; wake is one line; steps once, in order | `loop_cruise_wake_returns_one_line_and_other_steps_come_once_at_the_next_return` |
| `--wake` number, default, `off` | same test (7); `loop_cruise_wake_defaults_to_fifty_minutes`; `loop_cruise_wake_off_and_the_wait_variable_do_not_end_a_wait` |
| `BLT_LOOP_WAIT` no effect with `--wait`; works without | `..._wake_off_and_the_wait_variable...`; `loop_cruise_without_wait_keeps_the_wait_variable` |
| Bad value, `--wake` without `--wait`, repeats | `loop_cruise_refuses_a_bad_wake_and_wake_without_wait` |
| Two waits at the same time lose no event | `loop_cruise_two_waits_at_the_same_time_lose_no_event` (each step once in the union) |
| Help, docs, role text, snapshots | `tests/loop_prompts` pass; usage tests updated |
| README gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`: all pass. Windows clippy target not run. |

## Contract notes

None.

## Checks run

Full `cargo test --locked`: 983 + 23 + others pass. One run had a failure of `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` under load; it passes alone (twice) and in the next full run. It does not use cruise `--wait`. Not investigated.

## Disputed

None. No fault fix: the work is a new feature, so no "fails without the fix" proof.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b272
Branch: b272-let-cruise-wait-in-the-background-until-there-is-a-reason-to-return
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7d51f07e7a63 untracked e69de29bb2d1

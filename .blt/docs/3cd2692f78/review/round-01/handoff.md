# Handoff: B249, round 01

## Summary

Recognized the usage-limit messages found for all six supported agents. Added compact reset parsing for messages such as `Resets in 2h23m12s`. Added unit coverage for the message catalog, reset timestamps, normal failures and quoted agent prose. Added a cruise test that runs the next role entry after the real AGY quota message and records its reset timestamp.

## Changes

- `src/loop/usage.rs` recognizes Codex spend caps, spend limits, workspace credits, plan quota errors and curly-apostrophe usage messages.
- `src/loop/usage.rs` recognizes AGY `Individual quota reached`, OpenCode free and Go quota messages, Devin weekly quota messages and the existing Claude and Pi forms.
- `src/loop/usage.rs` parses compact hour, minute and second reset durations after `reset` or `resets` markers.
- `tests/cli.rs` makes the cruise agent shim emit the AGY quota message and checks that the next role starts with the computed reset timestamp.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Message catalog and sources | `src/loop/usage.rs:1080` (`usage_limit_matches_the_agent_message_catalog`) covers these observed forms. Claude `You've hit your 5-hour limit ... out of usage credits` came from local `~/.local/state/blt-loop/*/*/sessions/*/log` files and `/config/.claude/cache/changelog.md`. Codex workspace credit, quota, spend-limit and plan messages came from local logs and `https://github.com/openai/codex/blob/main/codex-rs/protocol/src/error.rs`. AGY `Individual quota reached ... Resets in ...` came from `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/07/log` and `https://github.com/google-antigravity/antigravity-cli/issues/1018`. OpenCode free, workspace, model and Go limits came from `https://github.com/anomalyco/opencode/blob/dev/packages/core/src/session/to-session-error.ts` and `https://github.com/anomalyco/opencode/issues/59387`. Devin free-model and weekly quota messages came from local logs and `https://github.com/code-yeongyu/senpi/issues/2660`. Pi rate-limit JSON came from `src/loop/usage.rs:917` and `https://github.com/earendil-works/pi/issues/983`. |
| Reset time | `src/loop/usage.rs:1102` (`usage_limit_reads_compact_reset_durations`) checks `2h23m12s` and `41m42s` against fixed Unix times. Existing Devin reset tests remain at `src/loop/usage.rs:1116`. |
| Next role after AGY limit | `tests/cli.rs:14910` (`loop_cruise_uses_the_next_agent_after_an_agy_usage_limit`) checks the AGY usage-limit step, the Codex handoff, the closer, and `used2-dev-01-...=1797784092`. |
| Plain failures stay failures | Existing `src/loop/usage.rs:1143` (`usage_limit_ignores_quoted_prose_tool_output_and_other_errors`) rejects invalid API keys, invalid AGY errors, unrelated compiler errors, Pi 401 and Pi 529. `tests/cli.rs` `loop_modes_same_steps_and_stops` keeps the ordinary non-zero failure path at `failed`. |
| Fault fix without the change | In `tmp/verify-b249` with the base `src/loop/usage.rs` and the new tests, `cargo test --locked --bin blt-loop usage_limit_matches_the_agent_message_catalog -- --nocapture` failed on `Error: Your API key has reached its spend limit.` The same copy failed `loop_cruise_uses_the_next_agent_after_an_agy_usage_limit` with `used2-dev-01-...=1`, proving that the reset was previously lost. The probe worktree was removed after the run. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked -- --quiet` passed. The run had 14 library tests, 82 `blt-loop` tests, 889 CLI tests with 1 ignored, 23 prompt tests and no failures.
- `cargo test --locked --bin blt-loop usage_limit -- --nocapture` passed.
- `cargo test --locked --test cli loop_cruise_uses_the_next_agent_after_an_agy_usage_limit -- --exact --nocapture` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 2fb366bcddde untracked e69de29bb2d1

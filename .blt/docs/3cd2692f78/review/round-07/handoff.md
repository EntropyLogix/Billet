# Handoff: B249, round 07

## Summary

Fixed D1 and D2 from round 06. `named_zone_clock_reset_unix` now keeps the stated day when a `Europe/Warsaw` reset time equals the saved session end, so Claude is not blocked into the next day. Added AGY `A3` (`Third-party quota reached`) to the message catalog with all three local B247 logs (`sessions/19/log`, `sessions/21/log`, `sessions/22/log`) and added CLI tests for both its truncated and plain forms. All gates and the full test suite pass.

## Changes

- `src/loop/usage.rs:623`: changed `find(|&reset| reset > recorded_at)` to `find(|&reset| reset >= recorded_at)` in `named_zone_clock_reset_unix`. A normal future clock stays on the same day, an exact match at session end stays on the same day and does not block Claude, 1 second after reset moves to the next day, true overnight resets move to the next day, and named zones remain limited to `Europe/Warsaw`.
- `src/loop/usage.rs:1775`: added Warsaw boundary cases to `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`: CET exact session end (`1_797_757_800 -> Some(1_797_757_800)`), 1 second past reset (`1_797_757_801 -> Some(1_797_844_200)`), CEST exact session end (`1_784_103_000 -> Some(1_784_103_000)`), and DST fallback exact matches (`1_792_889_400`, `1_792_893_000`).
- `tests/cli.rs:15137`: added `loop_cruise_does_not_block_claude_when_reset_matches_session_end`, running Claude then Codex with `BLT_LOOP_TEST_NOW=2026-12-20T09:10:00Z` and `CRUISE_LIMIT_ONCE=dev:claude`. Checks `ended=2026-12-20T09:10:00Z`, mark `1797757800`, no `waits until`, 2 Claude dev calls, and 0 Codex dev calls.
- `tests/cli.rs:15225`: added `cat-agy-a3-third-party-quota-truncated` (`2026-12-22T04:54:36Z`, exit `3`, `Resets in 160h47m1s. (response may be truncated)`, mark `1798494097`) and `cat-agy-a3-third-party-quota` (`2026-12-22T07:02:24Z`, exit `3`, `Resets in 158h39m14s.`, mark `1798494098`) to `loop_cruise_handles_agy_usage_limit_catalog`. No engine change was needed for `A3`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`lead-1`) | Cause: `named_zone_clock_reset_unix` at `src/loop/usage.rs:623` required `reset > recorded_at`, so a Warsaw reset equal to the saved session end rolled to the next day (`1797844200` instead of `1797757800`) and blocked Claude. Case group: `Europe/Warsaw` `C1` clock resets at session end (CET, CEST, and DST fallback occurrences), plus normal future clock, 1 second past reset, and overnight reset. Before fix: `cargo test --offline --locked --bin blt-loop usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones -- --nocapture` failed at `src/loop/usage.rs:1852:13` with `left: Some(1797844200)`, `right: Some(1797757800)`; `cargo test --offline --locked --test cli loop_cruise_does_not_block_claude_when_reset_matches_session_end -- --nocapture` failed at `tests/cli.rs:15165:5` because `claude` was blocked and `codex` ran (`Step: dev B1, agent codex, round 01, started`). After fix: both pass (`1 passed; 0 failed`). |
| D2 (`lead-2`) and navigator note (2026-12-22 07:43:05 UTC) | Added `A3` row below with `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/19/log` (truncated, `ended=2026-12-22T04:54:36Z`, exit `3`), `sessions/21/log` (`ended=2026-12-22T07:02:21Z`, exit `3`), and `sessions/22/log` (`ended=2026-12-22T07:02:24Z`, exit `3`). `cargo test --offline --locked --test cli loop_cruise_handles_agy_usage_limit_catalog -- --nocapture` passed (`1 passed; 0 failed`), checking both `A3` marks (`1798494097`, `1798494098`) and next entry `codex`. |
| Local log scan | Python scan of completed nonzero-exit logs under `~/.local/state/blt-loop/*/*/sessions/*/log` found `C1: 14`, `X1: 31`, `X2: 16`, `A1: 2`, `A2: 2`, `A3: 3`, `D1: 9`, `D2: 22`, `OTHER: 0`. |
| Contract checks | Full suite `cargo test --offline --locked --quiet` passed (`1025` passed, `0` failed, `1` ignored, including `900` CLI tests). All catalog tests and `loop_cruise_keeps_non_limit_errors_as_failed` pass. |

Message catalog (narrowed scope):

| ID | Agent | Message or template | Source and log shape | Reset form | Test |
| --- | --- | --- | --- | --- | --- |
| C1 | claude | `You've hit your 5-hour limit · resets <H[:MM]><am|pm> (Europe/Warsaw)` (optional ` · out of usage credits`) | All 14 local exit-1 logs under `~/.local/state/blt-loop/fc14cbbffd74533b/`: `127da3/sessions/02/log`, `18a22b/sessions/01/log`, `1d3cfa/sessions/06/log`, `3d08b5/sessions/07/log`, `518fd9/sessions/03/log`, `5256a1/sessions/02/log`, `567a78/sessions/03/log`, `743b65/sessions/11/log`, `743b65/sessions/22/log`, `81a820ec55/sessions/04/log`, `81a820ec55/sessions/05/log`, `892f59/sessions/03/log`, `8b19495caf/sessions/02/log`, `8bddbf6bfd/sessions/02/log`; plain exit-1 line | `resets <H[:MM]><am|pm> (Europe/Warsaw)` | `tests/cli.rs:15052` (`loop_cruise_handles_claude_usage_limit_catalog`), `tests/cli.rs:15137` (`loop_cruise_does_not_block_claude_when_reset_matches_session_end`), `src/loop/usage.rs:1775` (`usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`) |
| X1 | codex | `Your workspace is out of credits. Add credits to continue.` | 31 local exit-1 logs (examples: `~/.local/state/blt-loop/8bdba6ed9cee99b6/0ce781ad20/sessions/02/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/0ce781ad20/sessions/05/log`); JSONL `error` and `turn.failed` | none | `tests/cli.rs:15196` (`loop_cruise_handles_codex_usage_limit_catalog`, `cat-codex-x1-owner`) |
| X2 | codex | `Your workspace is out of credits. Ask your workspace owner to refill in order to continue.` | 16 local exit-1 logs (examples: `~/.local/state/blt-loop/8bdba6ed9cee99b6/25deb8f56e/sessions/02/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/25deb8f56e/sessions/05/log`); JSONL `error` and `turn.failed` | none | `tests/cli.rs:15196` (`loop_cruise_handles_codex_usage_limit_catalog`, `cat-codex-x2-member`) |
| A1 | agy | `Individual quota reached. Please upgrade your subscription to increase your limits. Resets in <duration>.` | All 2 local exit-3 logs: `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/06/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/07/log`; plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `tests/cli.rs:15225` (`loop_cruise_handles_agy_usage_limit_catalog`, `cat-agy-a1-individual`), `tests/cli.rs:14922` (`loop_cruise_uses_the_next_agent_after_an_agy_usage_limit`) |
| A2 | agy | `5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in <duration>.` (optional ` (response may be truncated)`) | All 2 local exit-3 logs: `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/17/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/18/log`; plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `tests/cli.rs:15225` (`loop_cruise_handles_agy_usage_limit_catalog`, `cat-agy-a2-third-party-truncated`, `cat-agy-a2-third-party`) |
| A3 | agy | `Third-party quota reached. Please switch to Gemini models or upgrade your subscription to increase your limits. Resets in <duration>.` (optional ` (response may be truncated)`) | All 3 local exit-3 logs under `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/`: `19/log` (`ended=2026-12-22T04:54:36Z`, `Resets in 160h47m1s. (response may be truncated)`), `21/log` (`ended=2026-12-22T07:02:21Z`, `Resets in 158h39m17s.`), `22/log` (`ended=2026-12-22T07:02:24Z`, `Resets in 158h39m14s.`); plain `error:`, `AGY_ERROR:` (`RESOURCE_EXHAUSTED (code 429): ...`), and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `tests/cli.rs:15225` (`loop_cruise_handles_agy_usage_limit_catalog`, `cat-agy-a3-third-party-quota-truncated`, `cat-agy-a3-third-party-quota`) |
| D1 | devin | `Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in <N> <minutes|seconds> (at <HH:MM> UTC).` (optional ` (trace ID: <id>)`) | All 9 local exit-1 logs: `~/.local/state/blt-loop/1b2408948e7efc00/522ec9414e/sessions/11/log`, `~/.local/state/blt-loop/1b2408948e7efc00/522ec9414e/sessions/12/log`, `~/.local/state/blt-loop/1b2408948e7efc00/81c27c2243/sessions/01/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/133d8c453c/sessions/14/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/133d8c453c/sessions/15/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/77c56cde61/sessions/03/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/77c56cde61/sessions/04/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/7cb4ae0f89/sessions/03/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/7cb4ae0f89/sessions/04/log`; plain exit-1 line | `(at <HH:MM> UTC)` when present after the duration; otherwise `in <N> <minutes|seconds>` or `at <HH:MM> UTC` | `tests/cli.rs:15382` (`loop_cruise_handles_devin_usage_limit_catalog`), `src/loop/usage.rs:1970` (`usage_limit_reads_the_devin_reset_time`) |
| D2 | devin | `Error: Agent error: Your weekly usage quota has been exhausted. Visit https://app.devin.ai/settings/usage to purchase on-demand usage or turn on auto-reload.` | 22 local exit-1 logs (examples: `~/.local/state/blt-loop/fc14cbbffd74533b/04f156025b/sessions/02/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/0701b4aa3e/sessions/02/log`); plain exit-1 line | none | `tests/cli.rs:15382` (`loop_cruise_handles_devin_usage_limit_catalog`, `cat-devin-d2-weekly`) |
| O1 | opencode | `{"type":"error","error":{"type":"provider.rate-limit","message":"...","status":429,"retryAfterMs":36000}}` (optional `status` and `retryAfterMs`) | No local logs. One documented form: type mapping [to-session-error.ts#L43-L67](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L43-L67), `status`/`retryAfterMs` fields [to-session-error.ts#L159-L168](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L159-L168), JSON log emission [noninteractive.ts#L466-L470](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L466-L470), example Anthropic message [LiteLLM rate-limit-error](https://docs.litellm.ai/docs/errors/anthropic/rate-limit-error) | `retryAfterMs` (ms, rounded up to seconds) | `tests/cli.rs:15306` (`loop_cruise_handles_opencode_usage_limit_catalog`), `tests/cli.rs:15335` (`loop_cruise_retries_opencode_after_zero_wait`), `src/loop/usage.rs:1862` (`usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access`) |
| P1 | pi | `Error: {"error":{"message":"<JSON-encoded Google error with details:[{retryDelay:\"36s\"}]>","code":429,"status":"Too Many Requests"}}` | No local limit logs. One documented form: [Pi issue #983](https://github.com/earendil-works/pi/issues/983) (`message_end` JSON) | `details[].retryDelay` | `tests/cli.rs:15436` (`loop_cruise_handles_pi_usage_limit_catalog`, `cat-pi-p3-double-encoded-retry`), `src/loop/usage.rs:1891` (`usage_limit_reads_pi_retry_delay_through_both_json_layers`) |

Existing regression fixtures (unchanged from round 05): `cat-claude-429-existing` (`tests/cli.rs:15052`), `cat-pi-p1-message-end`, `cat-pi-p2-auto-retry`, `cat-pi-p3-direct-retry` (`tests/cli.rs:15436`).

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `git diff --check`: passed (exit 0).
- `cargo test --offline --locked --bin blt-loop usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones --quiet`: passed (1 passed, 0 failed).
- `cargo test --offline --locked --test cli loop_cruise_does_not_block_claude_when_reset_matches_session_end --quiet`: passed (1 passed, 0 failed).
- `cargo test --offline --locked --test cli loop_cruise_handles_agy_usage_limit_catalog -- --nocapture`: passed (1 passed, 0 failed).
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo clippy --offline --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo check --offline --locked --target x86_64-pc-windows-msvc --bin blt-loop --quiet`: passed (exit 0).
- `cargo +1.89 check --offline --locked --all-targets --quiet`: passed (exit 0).
- `cargo test --offline --locked --quiet`: passed (14 passed, 0 failed; 0 passed, 0 failed; 88 passed, 0 failed; 900 passed, 0 failed, 1 ignored; 23 passed, 0 failed; 0 passed, 0 failed; 0 passed, 0 failed).
- `blt-loop fingerprint` in `/config/workspace/Billet-b249`: no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

`B253` (`proposed`): extra usage limit forms, date formats, and named zones outside the narrowed B249 catalog.

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 881f9f79b755 untracked e69de29bb2d1
Change: 8ab39c97de816bd299acb0d42388203d8ced211e
Change base: da586d9b846cfa53ed25834b064d792d78bd98fd
Change tree: a9618d2c90783627ed61aaeee6c0f1b92905c1fc

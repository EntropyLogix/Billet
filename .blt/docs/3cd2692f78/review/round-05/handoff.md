# Handoff: B249, round 05

## Summary

Fixed all five round-04 findings (`D1`-`D5`) inside the narrowed B249 contract:
kept expired timed deadlines distinct from no-reset limits on replay (`D1`),
preferred the stated parenthesized UTC reset in Devin `D1` messages (`D2`),
checked the trailing text after limit statements so failed quota checks stay on
the failure path (`D3`), saved the limit mark before marking the session done
(`D4`), and verified every catalog source path, link, and regression fixture
label (`D5`). All README, Windows, and MSRV check gates pass.

## Changes

- `src/loop/usage.rs`:
  - `D1` (`usage_limit_result` at line 938, `usage_limit_scan_bytes_at` at line 1489, `usage_limit` at line 1592): removed `reset_at.filter(|&reset| reset > now)` and the unused `now` parameter from `usage_limit_result`. An expired timed limit now keeps its original Unix deadline instead of turning into `None` (which `driver.rs` saved as `1`, blocking the entry for the whole round). `setting_used` in `src/loop/engine/driver.rs:2019-2030` already compares `*until > now`, so an expired deadline lets the entry run while a future deadline keeps the same wait and a no-reset limit (`"1"`) still blocks the entry for the round.
  - `D2` (`parenthesized_utc_clock_reset_unix` at line 185, `duration_reset_unix` at line 191): after parsing `<N> <unit>`, read `(at <HH:MM> UTC)` when present right after the unit and return that UTC reset instead of `recorded_at + duration`. Duration-only messages and non-UTC parenthesized text (such as `(trace ID: ...)`) still use the relative wait; clock-only messages still use `utc_clock_reset_unix`.
  - `D3` (`devin_rate_limit_statement_rest` at line 1078, `is_limit_statement_tail` at line 1083, `error_message_is_usage_limit` at line 1093): returned the remaining text from `devin_rate_limit_statement_rest` and `limit_statement_rest`, removed the unused `starts_with_limit_statement` wrapper, and required `is_limit_statement_tail` (empty, line break, statement/clause punctuation, word `for`, or a continuation hint). This blocks errors that start with a limit statement followed by words such as `check failed: permission denied.` across plain `Error:`, `API Error:`, `AGY_ERROR:`, and JSON error paths.
  - Updated unit tests: `usage_limit_keeps_recorded_deadline_on_replay` (line 1984), `usage_limit_reads_the_devin_reset_time` (line 2047), and `usage_limit_rejects_quota_and_spend_mentions_in_failures` (line 2089).
- `src/loop/engine/driver.rs`:
  - `D4` (`process_completed` at lines 925-950): moved `engine::progress_set(&state, &used_key(&role, &round, &used_setting), &mark)?;` before `self.append_events(...)`, `self.mark_done(&dir)?;`, and `close_lock::release_run(...)`, matching the existing retry path at lines 966-981. If saving the limit mark fails, the completed session stays unread without `engine_done`, a limit mark, or a `usage limit` event. No other engine writes were changed.
- `tests/cli.rs`:
  - `D2`: updated `loop_cruise_handles_devin_usage_limit_catalog` (line 15246) so `cat-devin-d1-seconds` uses `2026-12-20T14:19:26Z` and expects `1797776460`, `cat-devin-d1-minutes` uses `2026-12-20T21:48:46Z` and expects `1797804060`, `cat-devin-d1-minutes-trace` uses `2026-12-20T21:23:35Z` and expects `1797804060`, and added `cat-devin-d1-duration-only` (`1797776160`) alongside `cat-devin-d1-clock` (`1797776160`) and `cat-devin-d2-weekly` (`1`).
  - `D3`: added `fail-quota-check-prefix`, `fail-quota-check-prefix-turn-failed`, and `fail-devin-rate-limit-check-prefix` to `loop_cruise_keeps_non_limit_errors_as_failed` (line 15351).
  - `D1`: added `loop_cruise_replays_unread_devin_limit_with_original_deadline` (line 15581), covering resume before `14:16 UTC` (`14:10:00Z`), exact boundary (`14:16:00Z`), after `14:16 UTC` (`14:17:00Z`), and a no-reset weekly limit stopping with `no agent left`.
  - `D4`: added `loop_cruise_keeps_unread_agy_limit_when_progress_write_fails` (line 15747), blocking `engine.loop-tmp` with a directory while AGY waits on a gate, verifying `sessions/01/engine_done` and `used2-dev-01-*` and `usage limit` are absent after driver exit, then removing the directory and resuming at `14:10:00Z` to verify the original deadline `1797784092` is saved once, `usage limit` is logged once, and `codex` runs and closes the issue.
- `src/clock.rs`: unchanged from round 04 (`pub fn parse_unix`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`lead-1`) | Cause: `usage_limit_result` discarded deadlines `<= now`, so `driver.rs` saved `1` (round-long block) when first reading an expired session log. Case group: timed limits from completed unread logs read before, at, or after their deadline, plus no-reset limits. Tests: `src/loop/usage.rs:1984` (`usage_limit_keeps_recorded_deadline_on_replay`) and `tests/cli.rs:15581` (`loop_cruise_replays_unread_devin_limit_with_original_deadline`, checks `14:10:00Z` keeps `14:16 UTC`, `14:16:00Z` and `14:17:00Z` save `1797776160` and run Devin without `no agent left` or a new wait, and `D2` weekly quota saves `1` and stops with `no agent left`). |
| D2 (`lead-2`) | Cause: `duration_reset_unix` returned `recorded_at + duration` without checking `(at <HH:MM> UTC)` in the same Devin message. Case group: Devin `D1` messages with relative wait plus parenthesized UTC clock, duration-only, duration with non-UTC parens, midnight rollover, and clock-only. Tests: `src/loop/usage.rs:2047` (`usage_limit_reads_the_devin_reset_time`, checks `lead-2` line at `1_797_776_366` returns `Some(1_797_776_460)`, rollover at `1_797_810_480` returns `Some(1_797_811_260)`, duration-only, trace-ID parens, clock-only, and no-reset) and `tests/cli.rs:15246` (`loop_cruise_handles_devin_usage_limit_catalog`, checks `cat-devin-d1-seconds` saves `1797776460` at `2026-12-20T14:19:26Z`). |
| D3 (`lead-3`) | Cause: `error_message_is_usage_limit` checked only the start of the text and ignored trailing words such as `check failed: permission denied.`. Case group: plain `Error:`, `Agent error:`, `turn.failed`, and AGY `result` errors starting with a limit statement or Devin free-model rate limit followed by non-limit words. Tests: `src/loop/usage.rs:2089` (`usage_limit_rejects_quota_and_spend_mentions_in_failures`, covers `Quota exceeded`, `Usage limit reached`, `Rate limit exceeded`, `Reached free model rate limit`, `Your weekly usage quota has been exhausted`, `Out of credits`, `RESOURCE_EXHAUSTED`, `turn.failed`, and AGY `result` prefix cases) and `tests/cli.rs:15351` (`loop_cruise_keeps_non_limit_errors_as_failed`, covers `fail-quota-check-prefix`, `fail-quota-check-prefix-turn-failed`, and `fail-devin-rate-limit-check-prefix`). |
| D4 (`lead-4`) | Cause: `driver.rs` wrote `engine_done` before `engine::progress_set`, so a write failure on `engine.loop-tmp` marked the session done without saving its limit mark. Case group: write failure while saving a usage limit mark. Test: `tests/cli.rs:15747` (`loop_cruise_keeps_unread_agy_limit_when_progress_write_fails`). |
| D5 (`lead-5`) | Verified 30 cited local log paths on disk with Python (`checked=30 missing=0 []`). All 14 `C1` paths include `/sessions/`, all 2 `A1`, 2 `A2`, and 9 `D1` paths are listed in full, `X1` (31 completed exit-1 logs; includes `fc14cbbffd74533b/3cd2692f78/sessions/08/log` from B249 itself), `X2` (16), and `D2` (22) mark printed paths as examples, `O1` includes direct source links from round-03 `audit-lead.md`, `P1` lists only Pi #983, and existing regression fixtures are in a separate table. |

Message catalog (narrowed scope):

| ID | Agent | Message or template | Source and log shape | Reset form | Test |
| --- | --- | --- | --- | --- | --- |
| C1 | claude | `You've hit your 5-hour limit · resets <H[:MM]><am|pm> (Europe/Warsaw)` (optional ` · out of usage credits`) | All 14 local exit-1 logs under `~/.local/state/blt-loop/fc14cbbffd74533b/`: `127da3/sessions/02/log`, `18a22b/sessions/01/log`, `1d3cfa/sessions/06/log`, `3d08b5/sessions/07/log`, `518fd9/sessions/03/log`, `5256a1/sessions/02/log`, `567a78/sessions/03/log`, `743b65/sessions/11/log`, `743b65/sessions/22/log`, `81a820ec55/sessions/04/log`, `81a820ec55/sessions/05/log`, `892f59/sessions/03/log`, `8b19495caf/sessions/02/log`, `8bddbf6bfd/sessions/02/log`; plain exit-1 line | `resets <H[:MM]><am|pm> (Europe/Warsaw)` | `tests/cli.rs:15052` (`loop_cruise_handles_claude_usage_limit_catalog`, `cat-claude-c1-*`), `src/loop/usage.rs` (`usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`) |
| X1 | codex | `Your workspace is out of credits. Add credits to continue.` | 31 local exit-1 logs (examples: `~/.local/state/blt-loop/8bdba6ed9cee99b6/0ce781ad20/sessions/02/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/0ce781ad20/sessions/05/log`); JSONL `error` and `turn.failed` | none | `tests/cli.rs:15137` (`loop_cruise_handles_codex_usage_limit_catalog`, `cat-codex-x1-owner`) |
| X2 | codex | `Your workspace is out of credits. Ask your workspace owner to refill in order to continue.` | 16 local exit-1 logs (examples: `~/.local/state/blt-loop/8bdba6ed9cee99b6/25deb8f56e/sessions/02/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/25deb8f56e/sessions/05/log`); JSONL `error` and `turn.failed` | none | `tests/cli.rs:15137` (`loop_cruise_handles_codex_usage_limit_catalog`, `cat-codex-x2-member`) |
| A1 | agy | `Individual quota reached. Please upgrade your subscription to increase your limits. Resets in <duration>.` | All 2 local exit-3 logs: `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/06/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/07/log`; plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `tests/cli.rs:15166` (`loop_cruise_handles_agy_usage_limit_catalog`, `cat-agy-a1-individual`), `loop_cruise_uses_the_next_agent_after_an_agy_usage_limit` |
| A2 | agy | `5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in <duration>.` (optional ` (response may be truncated)`) | All 2 local exit-3 logs: `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/17/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/18/log`; plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `tests/cli.rs:15166` (`loop_cruise_handles_agy_usage_limit_catalog`, `cat-agy-a2-third-party-truncated`, `cat-agy-a2-third-party`) |
| D1 | devin | `Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in <N> <minutes|seconds> (at <HH:MM> UTC).` (optional ` (trace ID: <id>)`) | All 9 local exit-1 logs: `~/.local/state/blt-loop/1b2408948e7efc00/522ec9414e/sessions/11/log`, `~/.local/state/blt-loop/1b2408948e7efc00/522ec9414e/sessions/12/log`, `~/.local/state/blt-loop/1b2408948e7efc00/81c27c2243/sessions/01/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/133d8c453c/sessions/14/log`, `~/.local/state/blt-loop/8bdba6ed9cee99b6/133d8c453c/sessions/15/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/77c56cde61/sessions/03/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/77c56cde61/sessions/04/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/7cb4ae0f89/sessions/03/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/7cb4ae0f89/sessions/04/log`; plain exit-1 line | `(at <HH:MM> UTC)` when present after the duration; otherwise `in <N> <minutes|seconds>` or `at <HH:MM> UTC` | `tests/cli.rs:15246` (`loop_cruise_handles_devin_usage_limit_catalog`, `cat-devin-d1-*`), `src/loop/usage.rs:2047` (`usage_limit_reads_the_devin_reset_time`) |
| D2 | devin | `Error: Agent error: Your weekly usage quota has been exhausted. Visit https://app.devin.ai/settings/usage to purchase on-demand usage or turn on auto-reload.` | 22 local exit-1 logs (examples: `~/.local/state/blt-loop/fc14cbbffd74533b/04f156025b/sessions/02/log`, `~/.local/state/blt-loop/fc14cbbffd74533b/0701b4aa3e/sessions/02/log`); plain exit-1 line | none | `tests/cli.rs:15246` (`loop_cruise_handles_devin_usage_limit_catalog`, `cat-devin-d2-weekly`) |
| O1 | opencode | `{"type":"error","error":{"type":"provider.rate-limit","message":"...","status":429,"retryAfterMs":36000}}` (optional `status` and `retryAfterMs`) | No local logs. One documented form: type mapping [to-session-error.ts#L43-L67](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L43-L67), `status`/`retryAfterMs` fields [to-session-error.ts#L159-L168](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L159-L168), JSON log emission [noninteractive.ts#L466-L470](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L466-L470), example Anthropic message [LiteLLM rate-limit-error](https://docs.litellm.ai/docs/errors/anthropic/rate-limit-error) | `retryAfterMs` (ms, rounded up to seconds) | `tests/cli.rs:15217` (`loop_cruise_handles_opencode_usage_limit_catalog`, `cat-opencode-o1-*`), `src/loop/usage.rs` (`usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access`) |
| P1 | pi | `Error: {"error":{"message":"<JSON-encoded Google error with details:[{retryDelay:\"36s\"}]>","code":429,"status":"Too Many Requests"}}` | No local limit logs. One documented form: [Pi issue #983](https://github.com/earendil-works/pi/issues/983) (`message_end` JSON) | `details[].retryDelay` | `tests/cli.rs:15300` (`loop_cruise_handles_pi_usage_limit_catalog`, `cat-pi-p3-double-encoded-retry`), `src/loop/usage.rs` (`usage_limit_reads_pi_retry_delay_through_both_json_layers`) |

Existing regression fixtures (not part of the documented Pi form or new catalog forms):

| Test case | Agent | Purpose |
| --- | --- | --- |
| `cat-claude-429-existing` (`tests/cli.rs:15052`) | claude | Existing Anthropic `API Error: 429` JSON fixture |
| `cat-pi-p1-message-end` (`tests/cli.rs:15300`) | pi | Existing `429: {"message":"You've hit your 5-hour limit",...}` `message_end` fixture |
| `cat-pi-p2-auto-retry` (`tests/cli.rs:15300`) | pi | Existing `auto_retry_end` `429: rate_limit_error` fixture |
| `cat-pi-p3-direct-retry` (`tests/cli.rs:15300`) | pi | Existing direct (non-double-encoded) `429: {... retryDelay:"36s" ...}` fixture |

Mutant checks (run in temporary copy `tmp/b249-mutants`, deleted automatically by `trap EXIT`):

- `D1-drop-expired-deadline`: restored `let now = billet::clock::unix_now(); UsageLimit { reset_at: reset_at.filter(|&reset| reset > now) }` in `src/loop/usage.rs`; `cargo test --offline --locked --test cli loop_cruise_replays_unread_devin_limit_with_original_deadline` exited `101`, panicked at `tests/cli.rs:15693:9` with `Stop: B1 round 01: no agent left`.
- `D2-ignore-parenthesized-utc`: replaced `parenthesized_utc_clock_reset_unix` call with `let _ = after_unit;` in `src/loop/usage.rs`; `cargo test --offline --locked --bin blt-loop usage::tests::usage_limit_reads_the_devin_reset_time` exited `101`, panicked at `src/loop/usage.rs:2048:9` with `left: Some(1797776399), right: Some(1797776460)`.
- `D3-ignore-limit-tail`: replaced `.is_some_and(is_limit_statement_tail)` with `.is_some()` in `src/loop/usage.rs`; `cargo test --offline --locked --bin blt-loop usage::tests::usage_limit_rejects_quota_and_spend_mentions_in_failures` exited `101`, panicked at `src/loop/usage.rs:2109:13` with `Error: Quota exceeded check failed: permission denied.`.
- `D4-mark-done-before-progress-set`: moved `engine::progress_set` back after `self.mark_done(&dir)?;` in `src/loop/engine/driver.rs`; `cargo test --offline --locked --test cli loop_cruise_keeps_unread_agy_limit_when_progress_write_fails` exited `101`, panicked at `tests/cli.rs:15791:5` with `session was marked done before its limit mark was saved`.

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0; after running `cargo fmt --all`).
- `git diff --check`: passed (exit 0).
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop --quiet`: passed (exit 0).
- `cargo +1.89 check --locked --all-targets --quiet`: passed (exit 0).
- `cargo test --locked --quiet`: passed (exit 0; 14 passed, 0 failed; 0 passed, 0 failed; 88 passed, 0 failed; 898 passed, 0 failed, 1 ignored; 23 passed, 0 failed; 0 passed, 0 failed; 0 passed, 0 failed).
- Note on untracked files: `git status --short --untracked-files=all` shows only the existing `.blt/docs/3cd2692f78/review/round-03/handoff.md` (not touched; ignored by `blt-loop fingerprint`).

## Disputed

None.

## Unrelated problems recorded

- `B253` (`proposed`): extra usage limit forms, date formats, and named zone fallbacks dropped from B249 after the contract was narrowed (recorded in round 04).

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 3743f8cdb571 untracked e69de29bb2d1
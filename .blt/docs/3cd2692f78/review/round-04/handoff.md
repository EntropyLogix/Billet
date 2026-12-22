# Handoff: B249, round 04

## Summary

Pruned `src/loop/usage.rs` to the narrowed B249 contract (local log forms in
`~/.local/state/blt-loop/*/*/sessions/*/log` plus at most one documented form
per agent with no local limit log: OpenCode and Pi). Fixed the in-scope
round-03 items (D2 `provider.rate-limit` and `retryAfterMs`, D3 double-encoded
Pi #983 `retryDelay`, D6 `Europe/Warsaw` fallback rule fix, D7 replay deadline
retention and expiry, D8 HTTP 529 overload kept as failure, D9 anchored
matching so quota checks and denials stay failures, D10 catalog and tests for
the narrowed scope). Moved all dropped forms, date formats, and non-Warsaw
named-zone fallbacks into proposal `B253`.

## Changes

- `src/clock.rs`: made `parse_unix` `pub` alongside `days_in_month`,
  `civil_from_days`, and `days_from_civil` so `src/loop/usage.rs` reuses it
  with no duplicate date code.
- `src/loop/usage.rs`: reduced from 2837 lines to 2177 lines (dropped extra
  doc-only forms, weekday/date parsers, ISO offset parsers, Windows
  `GetTimeZoneInformation` FFI, and non-Warsaw built-in zone fallbacks).
  - Fixed `builtin_zone("Europe/Warsaw")` from `CET-1CEST,M3.5.0,M10.5.0` to
    `CET-1CEST,M3.5.0,M10.5.0/3` (verified against
    `/usr/share/zoneinfo/Europe/Warsaw`) and kept `local_unix_candidates` for
    DST repeated hours in `Europe/Warsaw`.
  - Added `provider.rate-limit` recognition and `retryAfterMs` wait parsing
    (positive integer ms rounded up to seconds) for OpenCode v2.5.1.
  - Added `Error:` prefix stripping in `pi_error_message_kind`, numeric
    `code: 429` matching, and bounded JSON-string `message` recursion
    (`MAX_JSON_DEPTH = 6`) so Pi #983 keeps `details[].retryDelay` through
    both JSON layers.
  - Added `recorded_time(log, now)` reading sibling `info` `ended=` (via
    `billet::clock::parse_unix`), falling back to log `mtime`, clamped to
    `now`. Computed resets from `recorded_at`, then filtered `reset > now` so
    replaying a finished log keeps its original deadline before expiry and
    drops expired waits (`driver.rs` writes `1`, no new wait).
  - Removed HTTP `529`, `overloaded_error`, `is overloaded`, `at capacity`,
    and `over capacity` from limit matching (aligned with `PI_529` and D8).
  - Replaced unanchored `has_phrase` scanning in
    `error_message_is_usage_limit` with anchored statement matching (with
    optional `agent error:` prefix) so quota/spend checks and denials stay
    failures.
  - Added `your weekly ` / `usage quota has been exhausted` for Devin's local
    logs, `5-hour third-party ` for AGY's local logs, and
    `your workspace ` / `is out of credits` for Codex's local logs.
- `tests/cli.rs`: updated `loop_cruise_handles_*_usage_limit_catalog` and
  `loop_cruise_keeps_non_limit_errors_as_failed` to cover every narrowed
  catalog form, `API Error: 529 Overloaded` and repeated 529, Pi 529,
  `provider.go-access`, Devin cyber policy refusal, and D9 quota check/denial
  errors.
- Created `B253` (`--proposed`) in `/config/workspace/Billet` listing every
  out-of-scope form, date format, and zone fallback dropped from rounds 01-03.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Local log scan | Scanned all 635 logs under `~/.local/state/blt-loop/*/*/sessions/*/log`: `agy` 54 (4 exit 3 limits), `claude` 284 (14 exit 1 limits, 1 stopped), `codex` 79 (46 exit 1 limits), `devin` 109 (31 exit 1 limits, 2 exit 1 cyber refusals), `pi` 109 (0 limit errors; 1 `terminated: read ECONNRESET` auto-retry that succeeded), `opencode` 0 logs. |
| D1 (narrowed out) | Dropped extra Claude Code doc lines (local logs already have Claude form C1). Listed in `B253`. |
| D2 (`provider.rate-limit`) | `usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access` and `loop_cruise_handles_opencode_usage_limit_catalog` (`cat-opencode-o1-retry-after` saves `1797753636` at `2026-12-20T08:00:00Z`; `cat-opencode-o1-no-wait` saves `1`). `fail-opencode-go-access` in `loop_cruise_keeps_non_limit_errors_as_failed` stays `failed`. Extra OpenCode forms (`provider.go-active`, `AI.Error.QuotaExceeded`, Go 5-hour, free-messages, subscribe-to-Go) moved to `B253`. |
| D3 (Pi #983) | `usage_limit_reads_pi_retry_delay_through_both_json_layers` and `loop_cruise_handles_pi_usage_limit_catalog` (`cat-pi-p3-double-encoded-retry` and `cat-pi-p3-direct-retry` both save `1797775536` at `2026-12-20T14:05:00Z`; `cat-pi-p1-message-end` and `cat-pi-p2-auto-retry` save `1`). `fail-pi-529` stays `failed`. |
| D4 (narrowed out) | Dropped Claude weekly weekday and date-only gateway resets. Listed in `B253`. |
| D5 (narrowed out) | Dropped OpenCode dotted date (`Oct 28. 2026, 8:00 p.m.`) and other extra date formats. Listed in `B253`. |
| D6 (Warsaw only) | `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` verifies `Europe/Warsaw` DST (`1792889999 -> 7200`, `1792890000 -> 3600`), repeated 2:50am (`1792893000`), unknown zone gives `None`, and `builtin_zone("America/Toronto")` is `None`. Non-Warsaw zone fallbacks and Windows native local zone moved to `B253`. |
| D7 (replay deadline) | `usage_limit_keeps_recorded_deadline_on_replay_and_drops_expired_wait` verifies AGY (`1797762192` kept at `+600s`, `None` at `+86400s`), Claude (`1797757800` kept at `+600s`, `None` at `+86400s`), sibling `info` `ended=` lookup, and `touch -d @1797753600` mtime fallback clamped to `now`. `driver.rs` writes `1` when `reset_at` is `None` (`setting_used` marks it used with no wait). |
| D8 (HTTP 529) | `usage_limit_matches_real_agent_limit_messages` asserts `!usage_limit_bytes` for both `API Error: 529 Overloaded` and `API Error: Repeated 529 Overloaded errors...` (changed from the old `main` assertion for D8). `fail-claude-529`, `fail-claude-529-repeated`, and `fail-pi-529` in `loop_cruise_keeps_non_limit_errors_as_failed` stay `failed`. `cat-claude-429-existing` still starts the next entry. |
| D9 (quota checks/denials) | `usage_limit_rejects_quota_and_spend_mentions_in_failures` and `loop_cruise_keeps_non_limit_errors_as_failed` (`fail-quota-check`, `fail-quota-denial`, `fail-spend-perm`, `fail-spend-cap-check`, `fail-spend-limit-denial`) stay `failed` with no fallback. |
| D10 (catalog & tests) | All listed forms below map directly to local logs or one doc source each for OpenCode and Pi, and each has an engine test in `tests/cli.rs` checking fallback and reset mark. |

Message catalog (narrowed scope):

| ID | Agent | Message or template | Source and log shape | Reset form | Test |
| --- | --- | --- | --- | --- | --- |
| C1 | claude | `You've hit your 5-hour limit · resets <H[:MM]><am|pm> (Europe/Warsaw)` (optional ` · out of usage credits`) | 14 local exit-1 logs under `~/.local/state/blt-loop/fc14cbbffd74533b/{127da3/sessions/02,518fd9/03,81a820ec55/04,892f59/03,8bddbf6bfd/02,3d08b5/07,743b65/11,18a22b/01,743b65/22,1d3cfa/06}/log`; plain exit-1 line | `resets <H[:MM]><am|pm> (Europe/Warsaw)` | `loop_cruise_handles_claude_usage_limit_catalog` (`cat-claude-c1-*`), `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` |
| X1 | codex | `Your workspace is out of credits. Add credits to continue.` | 30 local exit-1 logs (e.g. `~/.local/state/blt-loop/8bdba6ed9cee99b6/0ce781ad20/sessions/02/log`); JSONL `error` and `turn.failed` | none | `loop_cruise_handles_codex_usage_limit_catalog` (`cat-codex-x1-owner`) |
| X2 | codex | `Your workspace is out of credits. Ask your workspace owner to refill in order to continue.` | 16 local exit-1 logs (e.g. `~/.local/state/blt-loop/8bdba6ed9cee99b6/25deb8f56e/sessions/02/log`); JSONL `error` and `turn.failed` | none | `loop_cruise_handles_codex_usage_limit_catalog` (`cat-codex-x2-member`) |
| A1 | agy | `Individual quota reached. Please upgrade your subscription to increase your limits. Resets in <duration>.` | 2 local exit-3 logs (`~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/{06,07}/log`); plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `loop_cruise_uses_the_next_agent_after_an_agy_usage_limit`, `loop_cruise_handles_agy_usage_limit_catalog` (`cat-agy-a1-individual`) |
| A2 | agy | `5-hour third-party usage limit reached. Switch to Gemini models or wait for your limit to reset. Resets in <duration>.` (optional ` (response may be truncated)`) | 2 local exit-3 logs (`~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/{17,18}/log`); plain `error:`, `AGY_ERROR:`, and final JSON `event: result` (`status: ERROR`) | `Resets in <Nh><Nm><Ns>` | `loop_cruise_handles_agy_usage_limit_catalog` (`cat-agy-a2-third-party-truncated`, `cat-agy-a2-third-party`) |
| D1 | devin | `Error: Agent error: Reached free model rate limit. Upgrade to Max for higher limits, or switch to a different model. Your limit will reset in <N> <minutes|seconds> (at <HH:MM> UTC).` (optional ` (trace ID: <id>)`) | 9 local exit-1 logs (e.g. `~/.local/state/blt-loop/1b2408948e7efc00/{522ec9414e/sessions/11,81c27c2243/sessions/01}/log`, `fc14cbbffd74533b/7cb4ae0f89/sessions/04/log`); plain exit-1 line | `in <N> <minutes|seconds>` or `at <HH:MM> UTC` | `loop_cruise_handles_devin_usage_limit_catalog` (`cat-devin-d1-*`), `usage_limit_reads_the_devin_reset_time` |
| D2 | devin | `Error: Agent error: Your weekly usage quota has been exhausted. Visit https://app.devin.ai/settings/usage to purchase on-demand usage or turn on auto-reload.` | 22 local exit-1 logs (e.g. `~/.local/state/blt-loop/fc14cbbffd74533b/04f156025b/sessions/02/log`); plain exit-1 line | none | `loop_cruise_handles_devin_usage_limit_catalog` (`cat-devin-d2-weekly`) |
| O1 | opencode | `{"type":"error","error":{"type":"provider.rate-limit","message":"...","status":429,"retryAfterMs":36000}}` (optional `status` and `retryAfterMs`) | No local logs. One doc form: OpenCode v2.5.1 `to-session-error.ts` and `noninteractive.ts` (Anthropic message example from round-03 `lead-2`) | `retryAfterMs` (ms, rounded up to seconds) | `loop_cruise_handles_opencode_usage_limit_catalog` (`cat-opencode-o1-*`), `usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access` |
| P1 | pi | `Error: {"error":{"message":"<JSON-encoded Google error with details:[{retryDelay:\"36s\"}]>","code":429,"status":"Too Many Requests"}}` (plus existing `429: {...}` and `auto_retry_end`) | No local limit logs (109 logs, only `terminated: read ECONNRESET`). One doc form: `https://github.com/earendil-works/pi/issues/983` (`message_end` JSON) | `details[].retryDelay` | `loop_cruise_handles_pi_usage_limit_catalog` (`cat-pi-p3-*`, `cat-pi-p1-message-end`, `cat-pi-p2-auto-retry`), `usage_limit_reads_pi_retry_delay_through_both_json_layers` |

Mutant checks (temporary copy of repo sources with `cargo test --offline --locked --bin blt-loop <test> -- --nocapture`, copy deleted afterward):

- `D2-retryAfterMs` (removed `retry_after_ms_from_json` return): exit `101`, `usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access` failed with `left: None, right: Some(1797753636)`.
- `D2-provider-rate-limit-type` (removed `"provider.rate-limit"` match): exit `101`, `usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access` failed with `left: None, right: Some(None)`.
- `D3-double-encoded-retryDelay` (removed `parse_embedded_object` branch in `retry_delay_from_json`): exit `101`, `usage_limit_reads_pi_retry_delay_through_both_json_layers` failed with `left: None, right: Some(1797775536)`.
- `D6-warsaw-builtin` (returned `None` from `builtin_zone("Europe/Warsaw")`): exit `101`, `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` panicked at `builtin_zone("Europe/Warsaw").expect("warsaw builtin")`.
- `D7-replay-uses-now` (passed `now` instead of `recorded_at` in `usage_limit_scan_bytes_at`): exit `101`, `usage_limit_keeps_recorded_deadline_on_replay_and_drops_expired_wait` failed with `left: Some(1797762792), right: Some(1797762192)`.
- `D8-http-529` (restored `matches!(code, 429 | 529)` in `classify_api_error_tail`): exit `101`, `usage_limit_matches_real_agent_limit_messages` failed `assertion failed: !usage_limit_bytes(b"API Error: 529 Overloaded\n", false)`.
- `D9-unanchored-quota` (appended `|| has_phrase(lower, "quota exceeded")` in `error_message_is_usage_limit`): exit `101`, `usage_limit_rejects_quota_and_spend_mentions_in_failures` failed at `src/loop/usage.rs:2088:13`.

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop --quiet`: passed (exit 0).
- `cargo +1.89 check --locked --all-targets --quiet`: passed (exit 0).
- `git diff --check`: passed (exit 0).
- `cargo test --locked --bin blt-loop usage::tests`: passed (15 passed, 0 failed).
- `cargo test --locked --test cli loop_cruise_ -- --test-threads=4`: passed (103 passed, 0 failed).
- `cargo test --locked --quiet`: passed (14 passed, 0 failed; 88 passed, 0 failed; 896 passed, 0 failed, 1 ignored; 23 passed, 0 failed).

## Disputed

None.

## Unrelated problems recorded

- `B253` (`proposed`): extra usage limit forms, date formats, and named zone fallbacks dropped from B249 after the contract was narrowed.

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 7915f9a67a9e untracked e69de29bb2d1

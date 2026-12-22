# Handoff: B249, round 03

## Summary

Fixed the eight round-02 findings. The usage scanner now rejects malformed
ASCII fields without panicking, reads OpenCode's year-first reset date, uses
the final AGY result as the decision, rejects spend-limit checks and denials,
keeps Pi's nested Google retry delay, reads built-in IANA zones and the native
Windows local zone, handles repeated clock hours, and does not roll a past
Codex same-day reset into tomorrow.

## Changes

- `src/loop/usage.rs` validates every ISO date and numeric zone field before
  slicing, parses `YYYY/MM/DD HH:MM`, and rejects malformed numeric offsets.
- AGY `event: result` errors stop the reverse scan when the final error is not
  a usage limit. `retryDelay` values in nested `details` arrays become reset
  hints for Pi errors.
- Spend-limit phrases are accepted only as direct limit statements. Mentions
  in checks, denials, and invalid-key reports remain ordinary failures.
- `Europe/Warsaw`, `America/New_York`, `America/Los_Angeles`, and
  `Europe/London` have POSIX fallbacks when zone files are unavailable.
  Windows uses `GetTimeZoneInformation` for its local zone.
- Clock-only parsing checks all valid UTC candidates on the local date. The
  `try again` form keeps a past same-day value so the saved log is not treated
  as a new wait.
- `tests/cli.rs` now uses Codex's public named-limit and generic templates,
  tests the OpenCode year-first form, the Pi retry delay, final AGY errors,
  spend-limit denials, and all catalog fallbacks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `usage_limit_rejects_unreadable_reset_fields_without_panicking` covers malformed ISO digits and a malformed numeric offset. Both remain `UsageLimit { reset_at: None }`; the test passed with `cargo test --locked --bin blt-loop usage_limit`. `parse_iso_date` and `parse_optional_zone` now check ASCII boundaries before each string slice. |
| D2 | `usage_limit_reads_year_first_opencode_dates` stores `1793174400` for `They reset at 2026/10/28 9:00.` at `2026-10-26T08:00:00Z` in `Europe/Warsaw`. `loop_cruise_handles_opencode_usage_limit_catalog` runs the same fixture through the engine and starts the next entry. The past explicit-date case still stores `1`. |
| D3 | `usage_limit_keeps_an_agy_final_error_as_the_decision` scans an earlier quota line followed by a final ordinary AGY error and returns no limit. `loop_cruise_keeps_non_limit_errors_as_failed` verifies the next agent is not started. Existing result-only and real B247 limit cases still save their reset and start the next entry. |
| D4 | `usage_limit_rejects_spend_limit_mentions_in_failures` covers a failed spend-cap check, an invalid-key denial, and a JSON check failure. `loop_cruise_keeps_non_limit_errors_as_failed` runs the plain forms through the engine. Direct API-key, project, organization, account, workspace, and workspace-cap templates remain in `loop_cruise_handles_codex_usage_limit_catalog`. |
| D5 | `usage_limit_reads_pi_retry_delay_from_nested_provider_error` reads the Google `RetryInfo.retryDelay: "36s"` nested in Pi's assistant error and stores `1797775536` at `1797775500`. `loop_cruise_handles_pi_usage_limit_catalog` starts the next entry for this fixture. Existing no-wait Pi and ordinary Pi error cases still pass. |
| D6 | `builtin_zones_work_without_zoneinfo_files` verifies the Warsaw fallback and rejects an unknown zone. The Windows target passed `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop`. The native Windows path uses `GetTimeZoneInformation`, while Unix still reads `/etc/localtime`. |
| D7 | `usage_limit_uses_the_second_repeated_clock_match` stores `1793515800` for the second `1:50am` match on the 2026 fall-back day. `usage_limit_does_not_roll_a_past_codex_clock_to_tomorrow` returns no reset after the same-day 9:10 AM reset has passed. Existing future same-day clock tests still pass. |
| D8 | The catalog below ties each row to a local log, a public provider source, or a Billet-only fixture. The Codex tests use the exact named-limit, workspace-member, generic retry, and spend-cap templates from `openai/codex` revision `896e6a6ae9598853d033d4287d74fb355c984bfb`. OpenCode's year-first report is from issue #59455. The full catalog engine tests passed. |

Each new fault test was checked against a temporary copy with its fix removed.
The focused commands and failures were as follows.

- `cargo test --locked --bin blt-loop usage_limit_rejects_unreadable_reset_fields_without_panicking -- --nocapture` panicked at `parse_iso_date` with `end byte index 10 is not a char boundary` after the D1 ASCII guard was removed.
- `cargo test --locked --bin blt-loop usage_limit_reads_year_first_opencode_dates -- --nocapture` failed with `left: Some(None), right: Some(Some(1793174400))` after the D2 parser call was removed.
- `cargo test --locked --bin blt-loop usage_limit_keeps_an_agy_final_error_as_the_decision -- --nocapture` failed its `is_none()` assertion after the D3 terminal-result check was removed.
- `cargo test --locked --bin blt-loop usage_limit_rejects_spend_limit_mentions_in_failures -- --nocapture` classified the spend-cap check as a limit after the D4 generic phrase was restored.
- `cargo test --locked --bin blt-loop usage_limit_reads_pi_retry_delay_from_nested_provider_error -- --nocapture` failed with `left: None, right: Some(1797775536)` after D5 `retryDelay` collection was removed.
- `cargo test --locked --bin blt-loop builtin_zones_work_without_zoneinfo_files -- --nocapture` failed with `left: None, right: Some(3600)` after D6's fallback table was disabled.
- `cargo test --locked --bin blt-loop usage_limit_uses_the_second_repeated_clock_match -- --nocapture` returned `1793602200` instead of `1793515800` after D7 candidate enumeration was replaced by the old single-candidate path.

The probe copies were deleted and the worktree status was checked afterward.

## Message catalog and sources

| ID | Agent | Message or template | Source and log shape | Reset form | Test |
| --- | --- | --- | --- | --- | --- |
| C1 | claude | `You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits`, plus local clock variants | Local logs under `~/.local/state/blt-loop/fc14cbbffd74533b/{127da3/sessions/02,518fd9/03,81a820ec55/04,892f59/03,8bddbf6bfd/02,3d08b5/07,743b65/11,18a22b/01,743b65/22,1d3cfa/06}/log`, plain exit-1 line | `resets <clock> (<IANA zone>)` | `loop_cruise_handles_claude_usage_limit_catalog`, `usage_limit_reads_named_zone_and_local_clock_resets` |
| C2-C5 | claude | 429 rate-limit JSON, 529 overloaded, Claude result quota, and `Claude AI usage limit reached|1765900000` | Billet fixtures in `src/loop/usage.rs`; no local provider log was found. C5 is marked as a Billet-only fixture | no reset | `loop_cruise_handles_claude_usage_limit_catalog` |
| X1-X2 | codex | `Your workspace is out of credits...` owner and member forms | Local logs under `~/.local/state/blt-loop/{8bdba6ed9cee99b6,fc14cbbffd74533b}/.../log`, JSONL `error` and `turn.failed` events | no reset | `loop_cruise_handles_codex_usage_limit_catalog` |
| X3 | codex | `You’ve hit your usage limit for gpt-5. Switch to another model now, or try again later.` | `openai/codex` `codex-rs/protocol/src/error.rs`, revision `896e6a6ae9598853d033d4287d74fb355c984bfb`, JSONL `turn.failed` | no reset | `cat-codex-x3` |
| X4 | codex | Named-limit form with `or try again at 9:10 AM.` | Same Codex source and `format_retry_timestamp`, JSONL `turn.failed` | same-day local clock | `cat-codex-x4-time`, `usage_limit_reads_named_zone_and_local_clock_resets` |
| X5-X6 | codex | `You’ve hit your usage limit. Try again later.` and `Try again at Dec 21st, 2026 9:10 AM.` | Same Codex source, JSONL `turn.failed` | no reset or local date and clock | `cat-codex-x5-generic`, `cat-codex-x6-date` |
| X7 | codex | `You hit your spend cap set in your workspace. Increase your spend cap to continue.` | Same Codex source, workspace-owner template, JSONL `turn.failed` | no reset | `cat-codex-x7-cap` |
| X8-X10 | codex | API quota, model spend, and ChatGPT-plan upgrade forms | Billet fixtures from round 01; no provider log or exact public template was found. They are marked as Billet-only fixtures | no reset | `cat-codex-x8-quota`, `cat-codex-x9-model-spend`, `cat-codex-x10-upgrade` |
| A1-A3 | agy | Individual quota and third-party quota streams, including final `event: result` | Local B247 logs `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/{06,07,17,18}/log` and `google-antigravity/antigravity-cli#1018`, plain stream plus JSON result | `Resets in <duration>` in final `result.error` | `loop_cruise_uses_the_next_agent_after_an_agy_usage_limit`, `loop_cruise_handles_agy_usage_limit_catalog` |
| O1-O3 | opencode | Quota, Go usage, and `They reset at 21:00.` forms | OpenCode `to-session-error.ts` and issue #59387, JSONL `error.data.message` with `statusCode: 429`; no local provider log was found | local clock where present | `loop_cruise_handles_opencode_usage_limit_catalog` |
| O4 | opencode | `You've used today's free messages. They reset at 2026/10/28 9:00.` and the sourced month/day variant | Public OpenCode issue #59455 and issue #59387 comment `6430961246`, JSONL `error.data.message` with `statusCode: 429` | explicit local date and clock | `cat-opencode-o4-year-date`, `cat-opencode-o4-date`, `usage_limit_reads_year_first_opencode_dates` |
| O5 | opencode | `Free usage exceeded, subscribe to Go` | Issue #59387, JSONL `error.data.message` with `statusCode: 429`; no local provider log was found | no reset | `cat-opencode-o5-subscribe` |
| D1-D2 | devin | Free model rate limit with minute, second, and UTC clock resets, plus weekly quota exhausted | Local logs under `~/.local/state/blt-loop/{1b2408948e7efc00,fc14cbbffd74533b,8bdba6ed9cee99b6}/.../log` and `code-yeongyu/senpi#2660`, plain exit-1 line | duration or UTC clock | `loop_cruise_handles_devin_usage_limit_catalog`, `usage_limit_reads_the_devin_reset_time` |
| P1-P2 | pi | 429 assistant error and failed auto-retry | Billet fixtures and `earendil-works/pi#983`, JSONL lifecycle events | no reset | `loop_cruise_handles_pi_usage_limit_catalog` |
| P3 | pi | Google provider error with `RetryInfo.retryDelay: "36s"` | `earendil-works/pi#983`, outer Pi `message_end` JSON with nested provider error | retry delay | `cat-pi-p3-provider-retry`, `usage_limit_reads_pi_retry_delay_from_nested_provider_error` |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed, 896 CLI tests and 14, 93, and 23 tests in the other suites, with 1 ignored.
- `cargo +1.89 test --locked --quiet`: passed, 896 CLI tests and 14, 93, and 23 tests in the other suites, with 1 ignored.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings`: passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 16f7740a908b untracked e69de29bb2d1

# Handoff: B196, round 02

## Summary

Fixed round 01 decision items D1, D2 and D3: pi JSON assistant errors now classify usage limits, non-limit pi assistant errors fail the role run so the engine retries once, and `blt-loop report` reads the pi `sessionDir` setting for supervisor tokens.

## Changes

- `src/loop/usage.rs`: pi `message_end` / `turn_end` assistant errors with `stopReason: "error"` classify by `errorMessage`; pi 429/limit messages are `usage limit`, pi 401/529 errors are `ErrorOther`. Trailing pi `agent_end` / `agent_settled` events are skipped by the limit scan, and `pi_role_failed` finds a final non-limit assistant error.
- `src/loop/session/worker.rs`: a pi session with a final non-limit assistant error and process exit 0 records exit code 1, so the engine's existing retry path runs once and then stops with `failed`.
- `src/loop/report/transcript.rs`, `src/loop/report.rs`: when `PI_CODING_AGENT_SESSION_DIR` is unset, read `sessionDir` from `<agent dir>/settings.json`; resolve relative paths against the issue root, expand `~`, and keep the `<agent dir>/sessions` default.
- `loop/README.md`: name the pi `sessionDir` setting and relative path rule.
- `tests/cli.rs`: pi JSON error output in the fake agents; `loop_sessions_run_pi` covers 401 JSON failure with exit 0 and 529 engine retry then failed; new `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit`; new `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting`.
- `src/loop/usage.rs` tests: pi JSON usage-limit and non-limit classifications, and `pi_role_failed` cases.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: pi 429 JSON assistant error gives `usage limit`, and the role list starts the next entry | `src/loop/usage.rs:348` (`pi_error_message_kind`), `src/loop/usage.rs:365` (`pi_final_event_kind`), `src/loop/usage.rs:748` (`PI_LIMIT` case in `usage_limit_matches_real_agent_limit_messages`); `tests/cli.rs:14326` `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit` passed and asserts `Step: dev ... agent pi ... usage limit`, then `Step: dev ... agent claude ... started` and `handoff written`. |
| D2: pi assistant error with exit 0 fails the role run, retries once, then stops with `failed` | `src/loop/session/worker.rs:113` sets exit code 1 with `pi_role_failed`; `src/loop/usage.rs:677` `pi_role_failed`, `src/loop/usage.rs:348` (`529` and `401` are `ErrorOther`), `src/loop/usage.rs:822` `pi_role_failed_flags_only_non_limit_assistant_errors` passed; `tests/cli.rs:18362` `loop_sessions_run_pi` passed: `pi_401` real JSON `message_end`/`turn_end`/`agent_end`/`agent_settled` with exit 0 gives `01-dev: ended, exit code 1` and a log with `"stopReason":"error"` and `"errorMessage":"401:"`; `pi_529` on an engine issue gives `retry after exit code 1`, two `started` steps, `not done` and `Stop: ... failed` with two pi calls. Fake pi error arms exit 0 at `tests/cli.rs:12828-12845`. |
| D3: report shows supervisor pi tokens from the configured `sessionDir` | `src/loop/report/transcript.rs:69` reads `<agent dir>/settings.json` `sessionDir` when the env var is unset, resolves relative paths to the root at `:45`; `src/loop/report.rs:919` passes the issue root; `tests/cli.rs:36178` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed and asserts the supervisor cells `pi provider/sup-model high - 3 4 5 6` from a relative `pi-sessions` directory; `loop/README.md:401-408` documents the setting. |
| Gates from README | `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 73, 795 passed with 1 ignored, 23 passed); `git diff --check` exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 73 + 795 + 23 passed; 1 ignored)
- `git diff --check`: exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 10a278688c19 untracked e69de29bb2d1

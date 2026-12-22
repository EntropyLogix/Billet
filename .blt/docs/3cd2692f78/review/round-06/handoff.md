# Handoff: B249, round 06

## Summary

Fixed D1-D4 from round 05. Devin reset clocks now use the relative wait to choose the correct day at session end. OpenCode accepts a zero `retryAfterMs` and saves the report time. A colon after a quota statement is accepted only when it starts another limit statement, so a false quota flag stays a failure. Named clocks are limited to the catalog entry for Europe/Warsaw.

## Changes

- `src/loop/usage.rs` chooses the UTC clock candidate nearest to the relative Devin deadline. This keeps the same date when the session ends at the stated reset and keeps the next date when a wait crosses midnight.
- `src/loop/usage.rs` accepts `retryAfterMs` values from zero upward. Positive values still round up to seconds and a missing field still has no reset.
- `src/loop/usage.rs` rejects a limit statement followed by a colon and non-limit text. It still accepts `RESOURCE_EXHAUSTED: quota exceeded` and the catalog statements.
- `src/loop/usage.rs` resolves named clocks from the built-in Europe/Warsaw catalog only. UTC clock parsing and limit detection remain available.
- `src/loop/usage.rs` adds unit coverage for the session-end reset, zero wait, false quota flag, and Toronto out-of-scope zone.
- `tests/cli.rs` adds the zero-wait retry case and the false quota flag failure case.

## Evidence

### Contract

- The catalog remains in the issue documents from the previous handoff. The catalog CLI tests cover each listed form, its next-agent handoff, and its reset mark. `loop_cruise_retries_opencode_after_zero_wait` covers the zero OpenCode form and saves `1797753600` without a wait. `cargo test --locked --test cli opencode -- --nocapture` passed.
- Plain failures remain failures. `loop_cruise_keeps_non_limit_errors_as_failed` covers the false quota flag and checks no next agent. The unit test covers the same JSON event. The targeted CLI test passed.
- `cargo test --locked --quiet` passed with 899 tests passed and 1 ignored.

### D1

- Case group is Devin relative waits with a parenthesized UTC clock, including a session ending at the reset and a wait crossing midnight.
- Before the fix, `cargo test --locked --bin blt-loop usage_limit_reads_the_devin_reset_time -- --nocapture` failed with `left: Some(1797862860), right: Some(1797776460)` for the session-end case.
- The new clock candidate logic uses the relative deadline. `usage_limit_reads_the_devin_reset_time` passes the session-end and midnight cases. `loop_cruise_handles_devin_usage_limit_catalog` and `loop_cruise_replays_unread_devin_limit_with_original_deadline` pass and cover reset marks and the next agent.

### D2

- Case group is OpenCode `retryAfterMs` with zero, a positive value, or no field.
- Before the fix, `cargo test --locked --bin blt-loop usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access -- --nocapture` failed with `left: None, right: Some(1797753600)` for zero.
- Zero now saves the recorded time, positive values round up, and a missing wait stays a no-reset limit. `usage_limit_reads_opencode_retry_after_ms_and_rejects_go_access` and `loop_cruise_retries_opencode_after_zero_wait` pass. The latter runs OpenCode again immediately after the one-time limit and finds no wait event.

### D3

- Case group is a plain or JSON error whose limit words are followed by a failed check or a false quota flag.
- Before the fix, `cargo test --locked --bin blt-loop usage_limit_rejects_quota_and_spend_mentions_in_failures -- --nocapture` failed for `Quota exceeded: false; startup failed: permission denied.`
- The tail check now requires another known limit statement after a colon. `usage_limit_rejects_quota_and_spend_mentions_in_failures` and `loop_cruise_keeps_non_limit_errors_as_failed` pass. The CLI test confirms exit code 1, no usage mark, no usage-limit event, and no next agent.

### D4

- Case group is named reset clocks outside the catalog, with Europe/Warsaw retained.
- Before the fix, `cargo test --locked --bin blt-loop usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones -- --nocapture` failed for Toronto with `left: Some(1797779400), right: None`.
- `zone_by_name` now uses only the built-in Europe/Warsaw rule. The unit test keeps all Warsaw deadlines and rejects Toronto and unknown zones. No system zone file is read, so the result does not depend on host zone files.

## Checks

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop --quiet` passed.
- `cargo +1.89 check --locked --all-targets --quiet` passed.
- `git diff --check` passed.

## Contract notes

None.

## Disputed

None.

## Unrelated problems recorded

B253 covers usage forms, date formats, and named zones outside the narrowed B249 catalog.

Worktree: /config/workspace/Billet-b249
Branch: b249-treat-agy-quota-errors-as-a-usage-limit
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 94b9e0b15e15 untracked e69de29bb2d1

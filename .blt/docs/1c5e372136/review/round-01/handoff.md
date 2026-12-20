# Handoff: B233, round 01

## Summary

The Devin free model rate limit message is now a usage limit. Its reset time
is read from "in N minutes" or seconds, or from "at HH:MM UTC". A limited
entry stays used until that time, then can start again in the same round.
When no entry of a role list can start, the engine waits for the first reset
instead of stopping while a reset is still in the future. Normal prose about
rate limits still does not count.

## Changes

- `src/loop/usage.rs`: `devin_rate_limit_statement` recognizes the Devin
  error message. `UsageLimit` carries an optional reset time from
  `duration_reset_unix` and `utc_clock_reset_unix`. `usage_limit` returns
  `Option<UsageLimit>`.
- `src/loop/engine/driver.rs`: a usage limit stores its reset time as the
  used-entry mark, or `1` when there is no reset time. `setting_used` checks
  the mark against the current time. `pick_role` takes the next entry, or
  waits until the first future reset with `WaitUntil`.
- `tests/cli.rs`: fake Devin prints the real message, `CRUISE_LIMIT_ONCE`
  limits one start, and two new tests cover taking the next entry and
  waiting for the reset.
- `loop/README.md`, `loop/roles/config.md`, `loop/roles/navigator.md`: say
  that a reset time limits an entry until that time, and that cruise waits
  for the first reset when every entry is limited and a reset is in the
  future.
- `tests/snapshots/loop/config/forms/expected.json`,
  `tests/snapshots/loop/navigate/place/expected.json`,
  `tests/snapshots/loop/navigate/start/expected.json`: snapshots match the
  changed role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change: recognize the Devin message as a usage limit | `src/loop/usage.rs:286-293` matches `agent error: reached free model rate limit` after the `Error:` prefix, used by `src/loop/usage.rs:290-293`. `usage::tests::usage_limit_matches_real_agent_limit_messages` at `src/loop/usage.rs:982-985` asserts the full message is a usage limit. |
| Change: read reset time from "in N minutes", "in N seconds", "at HH:MM UTC" | `src/loop/usage.rs:100-168` parses duration and clock forms; `src/loop/usage.rs:769-792` returns the result from a log. `usage::tests::usage_limit_reads_the_devin_reset_time` at `src/loop/usage.rs:989-1010` asserts `14:05 + 11 min = 1797776160`, `+31 s`, clock `14:16 UTC = 1797776160`, and no reset time gives `None`. |
| Done when: this message marks the entry limited until the reset time | `src/loop/engine/driver.rs:850-875` writes the reset timestamp to the `used2-` key; `src/loop/engine/driver.rs:1919-1946` treats a mark as used while `until > now`. `tests/cli.rs:14848` (`loop_cruise_uses_the_next_agent_after_a_devin_usage_limit`) asserts the progress key ends with `=1797776160`. |
| Done when: the engine takes the next entry of the list | `src/loop/engine/driver.rs:1575-1610` filters used entries with `setting_used` and picks the first remaining one. `tests/cli.rs:14848` supplies Devin then Codex, and asserts the usage limit for Devin and the handoff written by Codex at `tests/cli.rs:14864-14883`. |
| Done when: normal text about rate limits does not count | `src/loop/usage.rs:1013-1056` and `src/loop/usage.rs:1059-1071` assert prose, quotes, tool output, and the sentence about a free model rate limit resets in 11 minutes at 14:16 UTC are not usage limits. |
| Entry can start again after the reset time; wait for a future reset | `src/loop/engine/driver.rs:1582-1603` waits for the earliest future reset; `src/loop/engine/driver.rs:1540-1564` records one wait event. `tests/cli.rs:14895` (`loop_cruise_waits_for_a_devin_usage_limit_reset`) asserts the 14:16 wait line, no `no agent left`, then Devin starts at 14:16, writes the handoff, and closes; Devin runs twice at `tests/cli.rs:14960-14965`. |
| README gates | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q`, and `git diff --check` all passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed.
- `cargo test --locked -q`: passed.
- `cargo +1.89 test --locked -q`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b233
Branch: b233-recognize-the-devin-rate-limit-message-as-a-usage-limit
Fingerprint: HEAD d40a43faf9ae74a1271ad53c2c51b9b4de33fd98 diff 68f13f86948a untracked e69de29bb2d1
Change: 50dde42ad576e642d3784796453fbedbb4f48992
Change base: d40a43faf9ae74a1271ad53c2c51b9b4de33fd98
Change tree: a9d01086f17308d7a57a0eadccd26798c5adf30d

# Handoff: B265, round 01

## Summary

`builtin_zone` now reads a source table of all 598 IANA names: 447 zones and 151 links, including `UTC`, `US/Pacific` and `Asia/Calcutta`. Each name maps to a POSIX TZ string read by the existing `parse_posix_tz`.

The table comes from the system IANA tzdata 2026e release (`/usr/share/zoneinfo/tzdata.zi`, rearguard data form). A probe read every `Z` zone name and `L` link name, followed each link to its TZif file, and copied the POSIX TZ text from the TZif footer into the sorted table.

`Asia/Gaza` and `Asia/Hebron` do not fit one POSIX rule. IANA has irregular Palestine changes through 2086. Their table entry is the TZif footer `EET-2EEST,M3.4.4/50,M10.4.4/50`. It matches the current years but not all later changes. For example, IANA starts standard time on 2036-10-18 at 00:00 UTC, while that rule predicts a later date.

A probe compared every table rule with `/usr/share/zoneinfo` through Python `zoneinfo` every 6 hours from 2026-12-22 to 2045. Only `Asia/Gaza` and `Asia/Hebron` differed.

## Changes

- `src/loop/usage.rs`: `builtin_zone` does a binary search in `zones::ZONES` and calls `parse_posix_tz` on the rule text. New tests cover the table, parser forms, seasons and change days.
- `src/loop/usage/zones.rs` (new): 598 sorted `(name, rule)` entries.
- `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`: all Warsaw cases are unchanged. One unknown-zone case now uses `America/Nowhere` instead of `America/Toronto`, because `America/Toronto` is a known zone now.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Every IANA name, link and `UTC` gives its POSIX rule from source, with no dependency | `src/loop/usage/zones.rs` has 598 sorted entries; `builtin_zones_parse_every_rule` in `src/loop/usage.rs` asserts count 598, strictly sorted names, `parse_posix_tz(rule).is_some()` and `builtin_zone(name).is_some()` for every entry; it checks `US/Pacific` = `America/Los_Angeles`, `Asia/Calcutta` = `Asia/Kolkata`, `UTC` = `Etc/UTC` |
| Parser reads every table rule, `<>` names, minute offsets, no-summer-time zones, southern zones, negative and over-24-hour change times | `builtin_zones_parse_every_rule` calls `parse_posix_tz` on all 598 rules; `parse_posix_tz_reads_all_footer_forms` asserts offsets for `<+0545>-5:45`, `IST-5:30`, `UTC0`, southern `AEST-10AEDT,M10.1.0,M4.1.0/3`, `<-02>2<-01>,M3.5.0/-1,M10.5.0/0` and `IST-2IDT,M3.4.4/26,M10.5.0` |
| Reset time for `America/New_York`, `America/Los_Angeles`, `Europe/London`, `Asia/Kolkata`, `Asia/Kathmandu`, `Australia/Sydney`, `America/Sao_Paulo` and `UTC` in winter and summer | `usage_limit_reads_reset_clocks_in_multiple_zones_and_seasons` checks each zone on 2027-01-15 and 2027-07-15 with exact `reset_at` timestamps |
| Reset time on a clock change day in one northern and one southern zone | `usage_limit_reads_reset_clock_on_zone_change_days` checks `America/New_York` on 2027-03-14 and 2027-11-07 and `Australia/Sydney` on 2027-04-04 and 2027-10-03 |
| `Europe/Warsaw` tests pass with no change | `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` passes all Warsaw cases with the same expected timestamps |
| An unknown zone still gives a limit with no reset time | `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` expects `None` for `America/Nowhere` and `No/SuchZone`; `builtin_zones_parse_every_rule` asserts `builtin_zone("No/SuchZone").is_none()` |
| Handoff names IANA release, table method and zones that do not fit one POSIX rule | See `Summary`: IANA tzdata 2026e, TZif footer method, `Asia/Gaza` and `Asia/Hebron` |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings` exit 0.
- `cargo test --locked --quiet` exit 0.
- `cargo +1.89 test --locked --quiet` exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b265
Branch: b265-read-the-reset-time-of-a-usage-limit-in-every-time-zone
Fingerprint: HEAD b59f435513ce699762fcd202385312bf0ac616bb diff 2d91b7e4595f untracked 994df3cb49f9

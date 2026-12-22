# Handoff: B265, round 02

## Summary

`builtin_zone` now reads a source table of all 598 IANA names: 447 zones and 151 links, including `UTC`, `US/Pacific` and `Asia/Calcutta`. Each name maps to a POSIX TZ string read by the existing `parse_posix_tz`.

The table comes from the system IANA tzdata 2026e release (`/usr/share/zoneinfo/tzdata.zi`, rearguard data form). A probe read every `Z` zone name and `L` link name, followed each link to its TZif file, and copied the POSIX TZ text from the TZif footer into the sorted table.

`Asia/Gaza` and `Asia/Hebron` do not fit one POSIX rule. IANA has irregular Palestine changes through 2086. Their table entry is the TZif footer `EET-2EEST,M3.4.4/50,M10.4.4/50`. It matches the current years but not all later changes. For example, IANA starts standard time on 2036-10-17 at 23:00 UTC (2036-10-18 02:00 local summer time), while that rule predicts a later date.

A probe compared every table rule with `/usr/share/zoneinfo` through Python `zoneinfo` every 6 hours from 2026-12-22 to 2045. Only `Asia/Gaza` and `Asia/Hebron` differed.

## Changes

- Round 02: `src/loop/usage.rs` test `builtin_zones_read_written_summer_offsets` reads the offsets of `Australia/Lord_Howe` (11:00 in January, 10:30 in July) and `Antarctica/Troll` (0:00 in January, 2:00 in July) through `builtin_zone`. No product code change.
- `src/loop/usage.rs`: `builtin_zone` does a binary search in `zones::ZONES` and calls `parse_posix_tz` on the rule text. New tests cover the table, parser forms, seasons and change days.
- `src/loop/usage/zones.rs` (new): 598 sorted `(name, rule)` entries.
- `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`: all Warsaw cases are unchanged. One unknown-zone case now uses `America/Nowhere` instead of `America/Toronto`, because `America/Toronto` is a known zone now.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Every IANA name, link and `UTC` gives its POSIX rule from source, with no dependency | `src/loop/usage/zones.rs` has 598 sorted entries; `builtin_zones_parse_every_rule` (`src/loop/usage.rs:1864`) asserts count 598, strictly sorted names, `parse_posix_tz(rule).is_some()` and `builtin_zone(name).is_some()` for every entry; it checks `US/Pacific` = `America/Los_Angeles`, `Asia/Calcutta` = `Asia/Kolkata`, `UTC` = `Etc/UTC` |
| Parser reads every table rule, `<>` names, minute offsets, no-summer-time zones, southern zones, negative and over-24-hour change times | `builtin_zones_parse_every_rule` calls `parse_posix_tz` on all 598 rules; `parse_posix_tz_reads_all_footer_forms` (`src/loop/usage.rs:1885`) asserts offsets for `<+0545>-5:45`, `IST-5:30`, `UTC0`, southern `AEST-10AEDT,M10.1.0,M4.1.0/3`, `<-02>2<-01>,M3.5.0/-1,M10.5.0/0` and `IST-2IDT,M3.4.4/26,M10.5.0` |
| Reset time for `America/New_York`, `America/Los_Angeles`, `Europe/London`, `Asia/Kolkata`, `Asia/Kathmandu`, `Australia/Sydney`, `America/Sao_Paulo` and `UTC` in winter and summer | `usage_limit_reads_reset_clocks_in_multiple_zones_and_seasons` (`src/loop/usage.rs:1916`) checks each zone on 2027-01-15 and 2027-07-15 with exact `reset_at` timestamps |
| Reset time on a clock change day in one northern and one southern zone | `usage_limit_reads_reset_clock_on_zone_change_days` (`src/loop/usage.rs:1944`) checks `America/New_York` on 2027-03-14 and 2027-11-07 and `Australia/Sydney` on 2027-04-04 and 2027-10-03 |
| `Europe/Warsaw` tests pass with no change | `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` (`src/loop/usage.rs:1777`) passes all Warsaw cases with the same expected timestamps |
| An unknown zone still gives a limit with no reset time | `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` expects `None` for `America/Nowhere` and `No/SuchZone`; `builtin_zones_parse_every_rule` asserts `builtin_zone("No/SuchZone").is_none()` |
| Handoff names IANA release, table method and zones that do not fit one POSIX rule | See `Summary`: IANA tzdata 2026e, TZif footer method, `Asia/Gaza` and `Asia/Hebron` |
| D1 (P3), case group a: written summer offset | `builtin_zones_read_written_summer_offsets` (`src/loop/usage.rs:1904`) asserts through `builtin_zone` that `Australia/Lord_Howe` gives 39,600 (11:00) at 1,800,000,000 and 37,800 (10:30) at 1,815,600,000, and `Antarctica/Troll` gives 0 at 1,800,000,000 and 7,200 (2:00) at 1,815,600,000. `cargo test --locked --quiet` exit 0, 20 `usage::` tests passed. Mutant in a copy of the worktree at `tmp/mutant-check` (deleted after the run): replace `parse_posix_offset(rest)?` with `(std_offset + 3600, parse_posix_offset(rest)?.1)` in the summer branch of `parse_posix_tz`; `CARGO_TARGET_DIR=/config/workspace/Billet-b265/target cargo test --locked --quiet --bin blt-loop usage::` exit 101, `builtin_zones_read_written_summer_offsets` failed with `Australia/Lord_Howe January left: 41400 right: 39600`, 19 passed and 1 failed |
| D2 (P3): 2036 Gaza change time in the handoff | `Summary` gives 2036-10-17 23:00 UTC. `zdump -v -c 2036,2037 /usr/share/zoneinfo/Asia/Gaza` shows `Fri Oct 17 23:00:00 2036 UT = Sat Oct 18 01:00:00 2036 EET`; Python `zoneinfo` gives local 2036-10-18T01:00:00+02:00 at 2036-10-17T23:00:00+00:00 |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings` exit 0.
- `cargo test --locked --quiet` exit 0.
- `cargo +1.89 test --locked --quiet` exit 0.
- `cargo package --locked --target-dir target/package-check --allow-dirty --quiet` exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b265
Branch: b265-read-the-reset-time-of-a-usage-limit-in-every-time-zone
Fingerprint: HEAD b59f435513ce699762fcd202385312bf0ac616bb diff 7aed38750a52 untracked 994df3cb49f9
Change: 0f4bb6cfc26ef02342213990b62ede20802ff0ce
Change base: b59f435513ce699762fcd202385312bf0ac616bb
Change tree: 6150c15b915a8ad2244e5da25000277b2d5aa8be

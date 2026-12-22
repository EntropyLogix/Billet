# Audit: B265, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD b59f435513ce699762fcd202385312bf0ac616bb diff 2d91b7e4595f untracked 994df3cb49f9).

## Findings

### lead-1 (P3) Tests check that a rule parses, not what it gives

- Kind: normal use
- Where: `src/loop/usage.rs`, `builtin_zones_parse_every_rule` and `parse_posix_tz_reads_all_footer_forms`
- Problem: the product gives correct results, but two mutants pass all 19 `usage::` tests. The test of the whole table asserts only `is_some()`. Cases:
  - a: `parse_posix_tz` ignores the written summer offset and uses standard time plus 1 hour. Three names have such a rule: `Antarctica/Troll` (plus 2 hours), `Australia/Lord_Howe` and `Australia/LHI` (plus 30 minutes). No test reads the offset of one of them.
  - b: a wrong rule for a zone that no test names (`Asia/Tokyo` with `JST-8`).
- Reproduce: in a copy, a: replace `parse_posix_offset(rest)?` in the summer branch of `parse_posix_tz` with `(std_offset + 3600, parse_posix_offset(rest)?.1)`; b: change the `Asia/Tokyo` rule. Run `cargo test --locked --bin blt-loop usage::`. It passes.
- Expected: the tests fail for a wrong summer offset. For b see the decision.

### lead-2 (P3) The handoff gives a wrong time for the 2036 change in Gaza

- Kind: normal use
- Where: `handoff.md`, Summary
- Problem: it says IANA starts standard time "on 2036-10-18 at 00:00 UTC". The 2026e data changes at 2036-10-17 23:00 UTC (2036-10-18 02:00 local summer time).
- Reproduce: read `Asia/Gaza` with Python `zoneinfo` in October 2036, in steps of 30 minutes.
- Expected: the handoff gives the correct time.

## Verified claims

Contract:

- Table: 447 zones and 151 links in `tzdata.zi` 2026e; the table has the same 598 names, none missing, none extra. Each rule is the same as the TZif footer of its zone (links followed in `tzdata.zi`). Checked by a probe.
- Offsets: the Rust `offset_at` for all 598 names, every 15 minutes from 2026-12-22 to 2037-01-01, against Python `zoneinfo`. Only `Asia/Gaza` and `Asia/Hebron` differ; the first wrong change is in October 2036. Checked by a probe.
- Reset times: 179400 random messages (300 for each name, 4 years) through `usage_limit_scan_bytes`, against `zoneinfo`. 10 differ: the clock does not exist on that day (spring change) and the result is no reset time. This code is not in the diff.
- Expected values in the season tests (16 rows) and change day tests (4 rows): computed again with `zoneinfo`, all correct.
- `Europe/Warsaw` cases have no change in the diff. `America/Toronto` had to leave the unknown zone cases, because it is known now.
- No new dependency, no zone files read, no comments in code.
- Handoff names the release, the method and the two zones that do not fit one rule.

Gates, all exit 0: `cargo fmt --all -- --check`, `cargo clippy` (host and `x86_64-pc-windows-msvc`), `cargo test --locked`, `cargo +1.89 test --locked`, `cargo package --locked --allow-dirty`, `cargo run --locked -- check`. The handoff does not list `cargo package`; it passes.

Cases past the handoff:

- files: not used here, because the table is in the source and no file is read.
- a tool failing in the middle: not used here, because the code only computes a value.
- parallel work: checked by a command; `main` has no newer change in `src/loop/usage.rs`.
- the repository: not used here, because no git code changed.
- the system: Windows clippy passes; no system zone data is used. Tests did not run on macOS or Windows.
- a run started again: not used here, because there is no state.

Mutants (control passes):

- Caught: `<>` names, minutes in offsets, southern zones, negative time, time over 24 hours, zone with no summer time, unknown zone, offset on the change day, a missing link name, a wrong `Asia/Kolkata` rule.
- Not caught: written summer offset, wrong rule of a zone no test names (lead-1).
- No mutant: the handoff text and "no new dependency", because they are not behavior.

## Not verified

- Tests on macOS and Windows. A `ci` run would confirm them.

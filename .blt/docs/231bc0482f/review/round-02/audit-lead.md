# Audit: B265, round 02 (lead)

## Verdict

no findings

## Code state

Matches the handoff (HEAD b59f435513ce699762fcd202385312bf0ac616bb diff 7aed38750a52 untracked 994df3cb49f9).

## Findings

None.

## Verified claims

- D1: `builtin_zones_read_written_summer_offsets` reads `Australia/Lord_Howe` (39600 and 37800) and `Antarctica/Troll` (0 and 7200) through `builtin_zone`. Python `zoneinfo` gives the same offsets at the same times.
- D1, same case group: only three names in the table have a written summer offset. The third, `Australia/LHI`, has the same rule text as `Australia/Lord_Howe`.
- D2: `Asia/Gaza` changes to standard time at 2036-10-17 23:00 UTC in Python `zoneinfo`, as the handoff now says. The handoff repeats the release, the method and the two zones that do not fit one rule.
- The table file has the same untracked fingerprint as in round 01, so the round 01 probes of all 598 rules still hold. Against round 01 the diff has only the new test.
- Mutants, in a copy (control: 20 `usage::` tests pass): standard time plus 1 hour in place of the written summer offset, and a wrong summer offset in the `Antarctica/Troll` rule. The new test catches both.
- No mutant: D2, because it is text. Other contract points have no new or changed test in this round.
- Gates, all exit 0: `cargo fmt --all -- --check`, `cargo clippy` (host and `x86_64-pc-windows-msvc`), `cargo test --locked`, `cargo +1.89 test --locked`, `cargo package --locked --allow-dirty`.

## Not verified

- Tests on macOS and Windows. A `ci` run would confirm them.

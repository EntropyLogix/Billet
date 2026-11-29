# Handoff: B16, round 03

## Summary

D1 is done: the test of the shown crew syntax now asserts that `crew/README.md` names Antigravity (`agy`) and its explicit invocation `/blt-crew dev ID`. The README line is unchanged.

## Changes

- `tests/cli.rs`, `crew_shows_people_only_the_usage_forms`: reads `crew/README.md`, normalizes whitespace, and asserts that it contains “In Antigravity (`agy`), start a role with `/blt-crew dev ID`.” (assertion at `tests/cli.rs:6295`).
- `crew/README.md`: not changed in this round; the existing line 22 stays.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | Assertion at `tests/cli.rs:6295` in `crew_shows_people_only_the_usage_forms`. Mutant: removed “In Antigravity (`agy`), start a role with `/blt-crew dev ID`. ” from `crew/README.md`; `cargo test --locked --test cli crew_shows_people_only_the_usage_forms` → FAILED, panicked at `tests/cli.rs:6295:5` with “crew/README.md must name Antigravity (`agy`) and its explicit invocation”. Restored the file from a copy; `grep -c` finds the line once. Current tree: the same targeted test → `1 passed; 0 failed`. |

## Checks run

- `cargo fmt --all -- --check` → no output, exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` → finished without warnings.
- `cargo test --locked` → all suites ok (11, 0, 45, 0 passed; 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD d4a1af73763cf2d029c3742f3875c7c0eb0f5e68 diff 024e92b2b363 untracked e69de29bb2d1

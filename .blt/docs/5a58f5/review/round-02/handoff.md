# Handoff: B25, round 02

## Summary

Added exact priority assertions for every `ready` text row in the existing creation-date sorting test.

## Changes

- D1: `list_sort_by_creation_date` now verifies `B103` is `P0`, `B101` is `P1`, `B100` is `P3`, and `B102` is `P4`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `list_sort_by_creation_date` in `tests/cli.rs:1119-1127` asserts the exact priority for each `ready` row. `cargo test --test cli list_sort_by_creation_date -- --exact` passed. |

## Checks run

`cargo fmt --all -- --check` passed.

`cargo clippy --locked --all-targets -- -D warnings` passed.

`cargo test --locked --lib --test cli` passed: 11 unit tests and 46 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 575263d48ba0d1085bb15ada5d272c81790498ac diff a83850624761 untracked e69de29bb2d1

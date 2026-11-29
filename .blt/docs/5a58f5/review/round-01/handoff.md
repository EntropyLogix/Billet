# Handoff: B25, round 01

## Summary

Implemented blocked issue grouping, readiness details in list JSON, and P-labelled text rows.

## Changes

- Grouped `blt list` now separates not-ready `open` issues into `BLOCKED`, keeps ready issues in `OPEN`, and appends each blocked issue's readiness reason.
- `ready` and `list` JSON rows now include the same `readiness` object as `show --json`.
- Text rows from grouped and flat `list`, `ready`, and `tree` show priorities as `P0` through `P4`.
- Updated the list help description, README.md, SPEC.md, and CLI coverage for blocked, deferred, subtask-waiting, JSON, status, and priority behavior.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Group order, ready/open split, and blocked reasons | `grouped_and_flat_lists` in `tests/cli.rs:5724`, `tests/cli.rs:5755`, `tests/cli.rs:5761` |
| Open status and JSON readiness | `grouped_and_flat_lists` in `tests/cli.rs:5767`, `tests/cli.rs:5780`, `tests/cli.rs:5782` |
| `P0`–`P4` in ready and flat list rows | `list_sort_by_creation_date` in `tests/cli.rs:1110`, `tests/cli.rs:1126` |
| `P0`–`P4` in tree rows | `child_numbering_and_tree` in `tests/cli.rs:428` |
| Shared readiness behavior | `readiness_table` in `tests/cli.rs:3886` |
| List help description | `every_command_contract` in `tests/cli.rs:5621`, `tests/cli.rs:5640` |

## Checks run

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --all-targets -- -D warnings` — passed.
- `cargo test --all` — passed, 46 CLI tests and all unit and doc tests.

## Disputed

## Unrelated problems recorded

Fingerprint: HEAD 575263d48ba0d1085bb15ada5d272c81790498ac diff 0a72bebdf545 untracked e69de29bb2d1

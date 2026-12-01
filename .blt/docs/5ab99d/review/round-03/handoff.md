# Handoff: B41, round 03

## Summary

Restored project memory in every `start` interface. Added safe warnings for bad memory and memory over 2048 bytes. Updated the workflow, tests, README, and SPEC.

## Changes

- D1: `start`, JSON `start`, hook JSON `start`, and MCP `start` append valid project memory. Bad memory keeps the workflow usable and returns a warning. MCP keeps the workflow JSON valid.
- D2: The workflow says that project facts are below and keeps both memory commands.
- D3: `check` warns only when `memory.md` is larger than 2048 bytes.
- D4: README, SPEC, and regression tests describe automatic memory loading and the size warning.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:1604`, `tests/cli.rs:1987`, `tests/cli.rs:2844`, and `tests/cli.rs:2861`; `cargo test --locked` passed with 116 tests. |
| D2 | `tests/cli.rs:2701`; `cargo test --locked` passed. |
| D3 | `tests/cli.rs:1628`, `tests/cli.rs:1632`, and `tests/cli.rs:1639`; `cargo test --locked` passed. |
| D4 | `tests/cli.rs:1649` and `tests/cli.rs:1653`; `cargo test --locked` passed. |

## Checks run

- `cargo fmt --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed. 116 integration tests and 11 unit tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b41
Branch: b41-give-project-memory-in-start
Fingerprint: HEAD 7d100ede324540e7bf18be4e87f853f9113f7a2c diff 0fdf69eb22b0 untracked e69de29bb2d1

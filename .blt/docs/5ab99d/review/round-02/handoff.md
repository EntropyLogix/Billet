# Handoff: B41, round 02

## Summary

Naprawiono wynik MCP `start` przy nieczytelnej pamięci i dodano testy graniczne oraz dokumentacyjne.

## Changes

- D1: wynik MCP `start` pozostaje poprawnym JSON-em; ostrzeżenia są polem `warnings` obok workflow.
- D2: test obejmuje dokładnie 2048 bajtów oraz 2049 bajtów.
- D3: test sprawdza wymagane zapisy w `README.md` i `SPEC.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:2850-2870` `mcp_start_keeps_json_valid_when_memory_is_malformed` passed; `cargo test --locked mcp_start_keeps_json_valid_when_memory_is_malformed` passed. |
| D2 | `tests/cli.rs:1622-1640` `memory_size_warning_has_a_strict_2048_byte_limit` passed; `cargo test --locked memory_` passed. |
| D3 | `tests/cli.rs:1642-1657` `memory_documentation_describes_automatic_loading_and_size_warning` passed; `cargo test --locked memory_` passed. |

## Checks run

- `cargo fmt` — passed.
- `cargo clippy --locked -- -D warnings` — passed.
- `cargo test --locked` — passed (118 CLI tests, 11 unit tests).

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 4f2b047c215a untracked 625834dc505e

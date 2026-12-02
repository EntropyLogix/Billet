# Handoff: B64, round 01

## Summary

Added `blt forget TOPIC` to the memory rule of the workflow text (`src/instructions.rs`), updated the workflow rule list in `SPEC.md`, and updated `tests/cli.rs` to check the new text and order. `README.md` does not quote this rule and already lists `blt forget TOPIC`, so it needed no edit.

## Changes

- `/config/workspace/Billet-b64/src/instructions.rs:19`: added "; remove facts no longer true with `blt forget TOPIC`" to the memory rule in `text!`.
- `/config/workspace/Billet-b64/SPEC.md:417-420`: added ", remove facts that are no longer true with `blt forget TOPIC`" to the memory rule item in the `blt start` workflow text list.
- `/config/workspace/Billet-b64/tests/cli.rs:2847,2902`: added `"blt forget TOPIC"` to `tokens` and updated the `"- Project facts are below"` sentence check in `start_covers_workflow_rules_in_order`.
- `/config/workspace/Billet-b64/README.md`: not changed; verified it does not quote the `blt start` workflow memory rule and already documents `blt forget TOPIC` at `README.md:75` and `README.md:342`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Workflow text names `blt forget TOPIC` in the memory rule | `src/instructions.rs:19` adds "; remove facts no longer true with `blt forget TOPIC`"; `tests/cli.rs:2845-2848,2856-2862,2901-2909` (`start_covers_workflow_rules_in_order`) asserts the token order and exact sentence of `- Project facts are below` |
| `start`, `start --json`, `start --hook-json`, and MCP `initialize` carry the same workflow text | `tests/cli.rs:2815-2825` checks `start`, `start --json`, and `start --hook-json` match `WORKFLOW`; `tests/cli.rs:3072-3085` (`mcp_initialize_gives_project_memory`) checks MCP `initialize` `instructions` equals `blt start` plus `MCP_INSTRUCTIONS` |
| Simple Basic English with few tokens | `src/instructions.rs:19` adds "; remove facts no longer true with `blt forget TOPIC`" in short plain wording matching the rest of the rule |
| `SPEC.md` and `README.md` checked and updated where they quote this rule | `SPEC.md:417-420` updated; `README.md:74-76,341-343` already name `blt forget TOPIC` and do not quote the workflow memory rule |
| `cargo fmt`, `cargo clippy -D warnings`, and full test suite pass | `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q` exit 0 (11 passed + 164 passed, 0 failed) |

## Checks run

In `/config/workspace/Billet-b64`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0, no warnings.
- `cargo test -q`: exit 0; 11 passed + 0 passed + 164 passed + 0 passed, 0 failed.
- `git status --short`: only `M SPEC.md`, `M src/instructions.rs`, `M tests/cli.rs`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b64
Branch: b64-name-blt-forget-in-the-workflow-text
Fingerprint: HEAD 38468474790b0581fa7a6e1ee8df1e90bb1f03e2 diff e07c8ad091ad untracked e69de29bb2d1
Change: aff177f6220f152ab807215ca2534cf892ac2cfb

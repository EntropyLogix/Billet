# Handoff: B55, round 02

## Summary

Fix for D1 from round 01: only documentation changed. SPEC.md and README.md now say that the MCP `initialize` instructions are the full `blt start` text, so they have the `Registry:` line when `blt start` prints it (with `BLT_DIR` or in a linked worktree), before the MCP paragraph. The code from round 01 (`src/mcp.rs`, `tests/cli.rs`) is not changed in this round.

## Changes

- `SPEC.md:33-34` (`BLT_DIR` list): "text `start`, `start --hook-json`, and the MCP `initialize` instructions print the line `Registry: PATH (from BLT_DIR)`". Lines 35-36 are only rewrapped.
- `SPEC.md:51` (linked worktree list): "`start --hook-json`, and the MCP `initialize` instructions print the line `Registry: PATH (the main checkout's; this is a linked worktree)`".
- `SPEC.md:482-486` (MCP section): instructions are "the full `blt start` text for the server's working directory (the workflow, then the project memory, then the `Registry:` line when `blt start` prints it, with `BLT_DIR` or in a linked worktree) followed by one MCP-only paragraph".
- `README.md:247-251` (MCP server section): "the full `blt start` text as its instructions: the workflow, the project memory, and, with `BLT_DIR` or in a linked worktree, the `Registry:` line, before the MCP paragraph. If memory cannot be read, the warning goes to the server's stderr."

The order in the docs is the order in the code: `cmd_start` (`src/commands.rs:1764-1776`) prints context (workflow, memory), then the `redirection` line; `initialize_response` (`src/mcp.rs:82-96`) puts the MCP paragraph after the `blt start` stdout (read in this round).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: SPEC.md `BLT_DIR` list names MCP `initialize` instructions | `git diff HEAD -U0 -- SPEC.md`: hunk `@@ -33,4 +33,4 @@` |
| D1: SPEC.md linked worktree list names MCP `initialize` instructions | `git diff HEAD -U0 -- SPEC.md`: hunk `@@ -51 +51 @@` |
| D1: SPEC.md MCP section says full `blt start` text with `Registry:` line before the MCP paragraph | `git diff HEAD -U0 -- SPEC.md`: hunk `@@ -482,3 +482,5 @@` |
| D1: README.md MCP server section | `git diff HEAD -U0 -- README.md`: hunk `@@ -247 +247,5 @@` |
| Contract: `initialize` instructions have the same memory text as `blt start` | `tests/cli.rs:3018` `mcp_initialize_gives_project_memory` (from round 01, not changed), passes in `cargo test -q --locked` |
| Contract: test with non-empty and unreadable `memory.md` | same test, from round 01, passes |
| Contract: `cargo fmt`, `cargo clippy -D warnings`, full test suite | see Checks run |

## Checks run

In `/config/workspace/Billet-b55`, after the last change:

- `cargo fmt --check`: exit 0
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0, no output
- `cargo test -q --locked`: exit 0; lib 11 passed, cli 160 passed, others 0; no `FAILED`

## Disputed

- The branch `b55-mcp-memory` starts at `2587688`; `main` is now at `2fe1772` (adds `blt forget`). So `git diff main -- SPEC.md README.md` also shows the `forget` text as removed. This is not a change of this issue: `git diff HEAD` has no `forget` lines. The branch must be rebased on `main` before the merge (AGENTS.md: `git rebase main`, `git merge --ff-only`). Not done in this round: the work is not committed, and commits need the person's request.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b55
Branch: b55-mcp-memory
Fingerprint: HEAD 25876882e1116319b0c54bcf27eac241b4d461dd diff ec7984f0aff9 untracked e69de29bb2d1
Change: 63cc2238f5bfb5e2add5cd32fb4b408135f284fa

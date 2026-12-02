# Handoff: B55, round 01

## Summary

The MCP `initialize` answer now gives the `blt start` text for the server's working directory: first the workflow, then the project memory, then the MCP paragraph. When memory cannot be read, the instructions have the workflow without memory, as `blt start` does, and the server writes the `blt start` warning on its stderr. stdout still has only JSON-RPC.

## Changes

- `src/mcp.rs:82-96`: `initialize_response(id, cwd)` runs `commands::run(["start"], cwd)` and puts its stdout (trailing newlines removed) before `MCP_INSTRUCTIONS`. Warnings go to stderr as `blt: warning: ...`, the same form as `main.rs`. If `start` fails (for example, no registry), it uses `instructions::WORKFLOW`, as before.
- `src/mcp.rs:73`: `handle_message` passes `cwd` to `initialize_response`.
- `tests/cli.rs`: the new `mcp_run_output` returns stdout and stderr, and `mcp_run_bytes` wraps it. The new helper `mcp_instructions` and the new test `mcp_initialize_gives_project_memory` (`tests/cli.rs:3018`).
- `SPEC.md` (MCP section, about line 482; acceptance check, about line 726): instructions are the `blt start` text with memory; the unreadable-memory behavior; the acceptance check covers non-empty and unreadable memory.
- `README.md` (MCP server section, line 247): `initialize` gives the `blt start` text with memory; the warning goes to stderr.

Also, `blt start` adds a `Registry: ...` line when the registry comes from `BLT_DIR` or a linked worktree. Because `initialize` now uses the `blt start` output, that line is in the instructions too, before the MCP paragraph. This follows "the same form and order as `blt start`".

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `initialize` instructions have the same memory text as `blt start` for the same registry | `tests/cli.rs:3027` `assert_eq!(instructions, start + "\n\n" + paragraph)` after `blt remember build "run cargo test"`; `tests/cli.rs:3025` checks `start` has the fact |
| Non-empty `memory.md` | same test, `tests/cli.rs:3024-3031`; stderr is empty (`3031`) |
| Unreadable `memory.md`: do what `blt start` does | malformed file: `tests/cli.rs:3034-3048` (instructions = `blt start` stdout + paragraph, no memory text, stderr = `blt start` stderr, starts with `blt: warning: project memory cannot be read`). File that the OS cannot read (`memory.md` is a directory): `tests/cli.rs:3050-3066`, same assertions |
| The old test still holds (subdirectory, empty memory) | `mcp_initialize_protocol`, `tests/cli.rs:2961`, passes |
| SPEC.md and README.md updated | `git diff -- SPEC.md README.md` in the worktree: hunks at README.md:244, SPEC.md:479, SPEC.md:723 |
| `cargo fmt`, `cargo clippy -D warnings`, full test suite | see Checks run |

## Checks run

In `/config/workspace/Billet-b55`:

- `cargo fmt --check`: ok
- `cargo clippy -q --locked --all-targets -- -D warnings`: ok, no output
- `cargo test -q --locked`: all pass (lib 11, cli 160 with the new test, others 0); no `FAILED`
- `cargo test -q --test cli mcp_initialize`: 2 passed

`cargo package --locked` (from the README list) was not run: not a gate in AGENTS.md.

## Disputed

- Worktree: blt-loop recorded `/config/workspace/Billet` on `main` (no `loop` mode in `.blt/config.json`). AGENTS.md says every issue is on its own branch in `../Billet-bN`. The person chose the linked worktree in this session, so the `Worktree:` and `Branch:` lines below are changed with the person's approval.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b55
Branch: b55-mcp-memory
Fingerprint: HEAD 25876882e1116319b0c54bcf27eac241b4d461dd diff 52190aa08172 untracked e69de29bb2d1

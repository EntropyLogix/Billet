# Audit: B55, round 01 (lead)

## Verdict

changes needed: one P3 documentation finding (lead-1). The behavior, the tests and the gates are correct.

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 25876882e111, diff 52190aa08172, untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b55` (branch `b55-mcp-memory`), diff against merge base 2587688. The branch base is behind `main` by one commit (28154dd "Set loop mode to worktree"); this matters only for `git rebase main` at integration.

## Findings

### lead-1 (P3) SPEC.md and README.md do not say that the MCP instructions can carry the `Registry:` line

- Where: SPEC.md:482-483 (MCP section: "the `blt start` text for the server's working directory (the workflow, then the project memory)"); SPEC.md:32-34 and SPEC.md:50-52 (lists of outputs that print the `Registry:` line); README.md:247-249 (MCP server section).
- Problem: `initialize_response` (src/mcp.rs:83-96) uses the whole `blt start` stdout. With `BLT_DIR` or in a linked worktree that stdout ends with the `Registry: PATH (...)` line, so the instructions carry it before the MCP paragraph. The handoff says this, but SPEC.md and README.md describe the instructions as only workflow plus memory, and the SPEC lists of `Registry:` outputs name text `show`, text `check`, text `start` and `start --hook-json`, not MCP `initialize`.
- Reproduce: in a temp dir, `blt init --no-hooks; blt remember build "run cargo test"`; from another empty dir run `echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | BLT_DIR=<that>/.blt blt mcp`. The instructions end with `# Project Memory … > run cargo test`, then `Registry: <path>/.blt (from BLT_DIR)`, then the MCP paragraph (ran with `target/debug/blt` of the worktree).
- Expected: the SPEC.md MCP section and the README.md MCP paragraph say that the instructions are the full `blt start` text, with the `Registry:` line when `blt start` prints it; the SPEC.md `Registry:` lists (lines 32-34 and 50-52) name MCP `initialize` instructions too.

## Verified claims

- `initialize` instructions = `blt start` stdout + MCP paragraph, with non-empty memory: read src/mcp.rs:82-96 and tests/cli.rs:3018-3031 (`assert_eq!` against `ok(&d, &["start"])`, `start` contains `run cargo test`, stderr empty). Mutant: src/mcp.rs:88 `output.stdout` → `instructions::WORKFLOW.to_string()`; `cargo test --test cli mcp_initialize`: `mcp_initialize_gives_project_memory` FAILED (caught).
- Unreadable memory does what `blt start` does (workflow without memory, warning on stderr): tests/cli.rs:3033-3066, malformed file and `memory.md` as a directory, both compare stdout and stderr with `blt start`. Mutant: removed the `eprintln!` at src/mcp.rs:86; the same test FAILED (caught). Probe: with malformed memory, `blt mcp` stdout is one line (JSON only).
- Warning form matches the CLI: src/main.rs:21-22 prints `blt: warning: {warning}`; src/mcp.rs:86 the same.
- No registry: `commands::run` fails, fallback to `instructions::WORKFLOW` (src/mcp.rs:91), the old behavior. Probe from a directory with no `.blt`: instructions = workflow + MCP paragraph, exit ok.
- Old test `mcp_initialize_protocol` (subdirectory, empty memory) passes: part of the full run.
- SPEC.md and README.md updated: read the diff hunks (README.md:244-249, SPEC.md:479-491, SPEC.md:726-730). Correct for memory and for the warning; incomplete for the `Registry:` line (lead-1).
- Gates, run in the worktree: `cargo fmt --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0, no output; `cargo test -q --locked` exit 0 (lib 11, cli 160, others 0).
- No comments added in code: read the diff.
- Points without mutants: SPEC/README text (documents), fallback with no registry (checked by probe, old behavior), warning form (read the code).

## Not verified

- `initialize` now takes the shared registry lock and, with `Recovery::Allow`, can recover a pending `.blt/.move` (src/commands.rs:1765, src/store.rs:757-776), the same as `blt start`. If a writer holds the lock, `initialize` waits for it. Not measured; a probe holding the exclusive lock while sending `initialize` would confirm the wait time.
- When discovery fails for another reason (for example, a bad `BLT_DIR`), the fallback gives the workflow with no stderr message, while `blt start` fails with an error. This is the old behavior and is outside the contract; a probe with `BLT_DIR=/nonexistent` would show it.

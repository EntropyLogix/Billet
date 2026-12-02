# Audit: B55, round 02 (lead)

## Verdict

changes needed: one P3 finding about line wrap in SPEC.md (lead-1). D1 from round 01 is done; the behavior, the tests, the documents and the gates are correct.

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 25876882e111, diff ec7984f0aff9, untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b55` (branch `b55-mcp-memory`), diff against merge base 2587688 (`git diff HEAD`). `main` is now at 337fd0d; the branch must be rebased before the merge (see "Verified claims").

## Findings

### lead-1 (P3) Two rewrapped SPEC.md lines are longer than the paragraph's wrap

- Where: SPEC.md:36 (91 characters: "carries it in `registry` with or without `BLT_DIR`; text `show` reports document paths in"); SPEC.md:486 (83 characters: "running `blt` in the shell, each tool mirrors the command of the same name, and a").
- Problem: the round rewrapped these paragraphs, but two lines stay longer than 80 characters, while the lines around them are at most 80. Before the change no line in these two paragraphs was longer than 80 (`git show HEAD:SPEC.md | awk 'length>80'` lists lines 63, 169, 347, 360, 405, 558, 727 only).
- Reproduce: in the worktree, `git diff HEAD -U0 -- SPEC.md | grep '^+' | awk 'length>81'` prints these two lines.
- Expected: the changed paragraphs of SPEC.md are wrapped at 80 characters like the lines around them; text not changed.

## Verified claims

- D1, SPEC.md `BLT_DIR` list (SPEC.md:33-34) names MCP `initialize` instructions: read the diff hunk `@@ -30,10 +30,10 @@`. Probe: `BLT_DIR=<repo>/.blt blt mcp` from an empty directory, `initialize` instructions end with the memory, then `Registry: <repo>/.blt (from BLT_DIR)`, then the MCP paragraph (worktree `target/debug/blt`).
- D1, SPEC.md linked worktree list (SPEC.md:51): read the diff hunk `@@ -48,7 +48,7 @@`. Probe: in a linked worktree of a temp repository, `initialize` instructions end with the memory, `Registry: <main>/.blt (the main checkout's; this is a linked worktree)`, then the MCP paragraph; stderr empty; `blt start` prints the same last lines.
- D1, SPEC.md MCP section (SPEC.md:482-492): read the hunk. The order it gives (workflow, memory, `Registry:` line, MCP paragraph) is the order in the code: `cmd_start` builds `{context}\n\n{line}\n` (src/commands.rs:1764-1777), and `initialize_response` puts the MCP paragraph after that stdout (src/mcp.rs:82-96).
- D1, README.md MCP server section (README.md:247-251): read the hunk; it says the same as SPEC.md, and that the memory warning goes to the server's stderr.
- Contract, same memory text as `blt start` and test with non-empty and unreadable `memory.md`: `tests/cli.rs:3018` `mcp_initialize_gives_project_memory` (code not changed since round 01). Mutants, run in a temp clone of `main` (337fd0d) with the branch diff applied, `cargo test --test cli mcp_initialize`:
  - src/mcp.rs:88 `output.stdout` → `instructions::WORKFLOW.to_string()`: test FAILED (caught).
  - removed the `eprintln!` at src/mcp.rs:86: test FAILED (caught).
- Gates in the worktree: `cargo fmt --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0, no output; `cargo test -q --locked` exit 0 (lib 11, cli 160, others 0).
- Handoff "Disputed" (rebase needed): true. `git apply --check` of `git diff HEAD` on a clone of `main` 337fd0d: exit 0. After applying, `cargo test -q --locked`: exit 0 (lib 11, cli 163). So the rebase has no conflicts with the current `main`.
- No comments added in code: read the diff.
- Points without mutants: SPEC.md and README.md text (documents, checked by probes); the fallback with no registry (old behavior, checked by probe in round 01).

## Not verified

- Nothing new. The two "Not verified" points of round 01 (registry lock in `initialize`, silent fallback when discovery fails) were rejected in the round 01 decision as outside the contract.

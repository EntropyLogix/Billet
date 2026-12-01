# Audit: B41, round 02 (lead)

## Verdict

changes needed

## Code state

WARNING: the code changed since the handoff. The handoff fingerprint was
`HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 4f2b047c215a untracked 625834dc505e`.
The current fingerprint is
`HEAD 7d100ede324540e7bf18be4e87f853f9113f7a2c diff e69de29bb2d1 untracked e69de29bb2d1`.
The current tree is clean relative to its new HEAD, and the B41 implementation
and tests from the handoff are absent. I audited the current worktree.

## Findings

### lead-1 (P1) Project memory is absent from every start result

- Where: `src/commands.rs:1740-1775`, `src/mcp.rs:319-340`, and the current `tests/cli.rs` start tests.
- Problem: `start`, `start --json`, `start --hook-json`, and the MCP `start` tool return only the workflow after a stored fact is created. The current `cmd_start` never reads `.blt/memory.md`, and the MCP result has no memory field.
- Reproduce: initialize a registry, run `blt remember fact known`, then run all three CLI forms and an MCP `tools/call` for `start`. Each result lacks `known`; the MCP text contains only the workflow JSON.
- Expected: each start form includes the full readable `.blt/memory.md` after the workflow. The MCP text remains valid JSON.

### lead-2 (P2) The workflow does not announce automatic project facts, and its test misses the required sentence

- Where: `src/instructions.rs:19`, `tests/cli.rs:start_covers_workflow_rules_in_order`.
- Problem: the workflow says `Read facts with ...` and does not say that project facts are below. A mutant replacing the handoff sentence `Project facts are below ...` with the old sentence passed `start_covers_workflow_rules_in_order`, so the test does not protect this contract point.
- Reproduce: run `blt start` and search for `Project facts are below`; it is absent. In the temporary handoff copy, run the workflow-line mutant with `cargo test --locked --test cli start_covers_workflow_rules_in_order`; it exits 0.
- Expected: the workflow says that project facts are below, keeps the `blt remember TOPIC TEXT` recording command and the `blt recall [TOPIC]` command, and a test fails if that sentence is removed.

### lead-3 (P2) `check` has no 2048-byte memory warning

- Where: `src/commands.rs:1925-1980`, where `cmd_check` returns `warnings: Vec::new()`.
- Problem: a valid 2049-byte `.blt/memory.md` produces `registry is clean` with no warning. The current tree has no boundary test.
- Reproduce: initialize a registry, write a valid 2049-byte memory file, and run `blt check`. It exits 0 with empty stderr.
- Expected: exactly 2048 bytes produces no warning, a larger file produces the warning about `larger than 2048 bytes`, and the check remains successful.

### lead-4 (P2) Unreadable memory is not reported by `start`

- Where: `src/commands.rs:1740-1775`, current `cmd_start`.
- Problem: malformed `.blt/memory.md` is ignored. `start` returns only the workflow, with no warning that the project memory cannot be read.
- Reproduce: initialize a registry, write `not memory\n` to `.blt/memory.md`, and run `blt start`. It exits 0 with empty stderr.
- Expected: `start` keeps the workflow, emits one warning that project memory cannot be read and points to `blt check`, and never fails because of the memory.

### lead-5 (P2) Documentation and tests still describe the old memory behavior

- Where: `README.md:75-80`, `SPEC.md:334-342`, and `tests/cli.rs:1919-1945`.
- Problem: README has no automatic-loading or size-warning statement. SPEC says `start` never loads the full memory. The hook test asserts that memory must not be present. The required documentation and regression coverage are therefore absent or contradictory.
- Reproduce: inspect the cited files. `SPEC.md` contains `start never loads the full memory automatically`, and the hook test asserts that `classified` is absent from the payload.
- Expected: README and SPEC describe automatic memory loading, unreadable-memory handling, and the 2048-byte warning. Tests assert those behaviors and assert that readable memory is present in the hook.

## Verified claims

- The current gates passed: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` with 112 CLI tests and 11 unit tests.
- The direct probe reproduced missing memory in all three CLI start forms and the MCP `start` result.
- The direct probe reproduced no warning for a valid 2049-byte memory and no warning for malformed memory.
- In a temporary copy of the handed-off implementation, the MCP JSON-warning mutant failed `mcp_start_keeps_json_valid_when_memory_is_malformed`.
- In a temporary copy of the handed-off implementation, the `>= 2048` mutant failed `memory_size_warning_has_a_strict_2048_byte_limit`.
- In a temporary copy of the handed-off implementation, removing the documentation phrases failed `memory_documentation_describes_automatic_loading_and_size_warning`.
- In a temporary copy of the handed-off implementation, dropping memory from `start_context` failed `start_reads_memory_and_check_warns_when_it_is_large`.
- In a temporary copy of the handed-off implementation, suppressing malformed-memory warnings failed `start_reads_memory_and_check_warns_when_it_is_large`.
- The workflow-line mutant survived `start_covers_workflow_rules_in_order`, as reported in lead-2.
- The round 01 decision items are not present in the current tree. The MCP JSON fix, exact size-boundary test, and documentation test must be restored.

## Not verified

- A separate OS permission-denied read was not reproduced because this audit runs as a privileged user. The malformed-memory path was reproduced.

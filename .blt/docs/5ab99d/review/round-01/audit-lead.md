# Audit: B41, round 01 (lead)

## Verdict

changes needed

## Code state

WARNING: the code changed since the handoff. The handoff fingerprint was
`HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 834de40beb03 untracked 622f4c78e691`.
The current fingerprint is
`HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff a2e67a69c0b4 untracked 625834dc505e`.
I audited the current worktree.

## Findings

### lead-1 (P2) MCP start warning breaks JSON output

- Where: `src/mcp.rs:320-335`, MCP `start` with unreadable memory.
- Problem: `tool_result` appends the warning after the JSON text from `start`. The MCP result is then not valid JSON, so a client cannot read the workflow on the error path required by the contract.
- Reproduce: initialize a project, write `not memory\n` to `.blt/memory.md`, call MCP tool `start`, and parse `result.content[0].text` as JSON. The probe fails with `Extra data` because the text ends with `blt: warning: project memory cannot be read; run `blt check` to see why (memory.md missing header)`.
- Expected: MCP `start` returns valid JSON that contains the workflow and the memory-read warning.

### lead-2 (P2) The 2048-byte boundary has no test

- Where: `src/commands.rs:2024-2028` and `tests/cli.rs:1599-1619`.
- Problem: the test covers 2050 bytes only. A mutant changing `size > 2048` to `size >= 2048` passes the test suite. A direct probe with a valid 2048-byte memory shows that this mutant emits the warning, which violates the strict larger-than rule.
- Reproduce: run the mutant test `cargo test --locked --test cli start_reads_memory_and_check_warns_when_it_is_large`, then run `blt check` with a valid `.blt/memory.md` of exactly 2048 bytes. The mutant test exits 0 and the probe emits `larger than 2048 bytes`.
- Expected: the test kills this mutant and proves no warning at 2048 bytes and a warning above 2048 bytes.

### lead-3 (P2) Documentation changes have no test

- Where: `README.md:75-78` and `SPEC.md:334-342`.
- Problem: a mutant removing the B41 memory statements from both documents leaves the targeted CLI tests passing. The contract requires both documents to describe automatic memory loading and the size warning.
- Reproduce: remove those statements in a temporary copy and run `cargo test --locked --test cli`. Only the two known unrelated `crew` tests fail. No test detects the removed B41 text.
- Expected: a test fails when either document loses the required memory behavior text.

## Verified claims

- `cargo fmt --check` passed.
- `cargo clippy --locked -- -D warnings` passed.
- `cargo test --locked` ran 113 tests. 111 passed. The failures were the known unrelated `crew_shows_people_only_the_usage_forms` and `crew_review_loop` tests in changed `crew/` files.
- `start_reads_memory_and_check_warns_when_it_is_large` passed. It verifies CLI memory output, the over-limit warning, and a malformed-memory warning.
- `session_start_hook_payload_includes_memory_and_is_read_only` passed. It verifies hook memory output and no issue-body leak.
- `mcp_initialize_protocol` passed. It verifies MCP `start` memory output for valid memory.
- `start_covers_workflow_rules_in_order` passed. It verifies the workflow memory line and the `remember` and `recall` commands.
- A mutant that drops memory from `start_context` failed the memory test.
- A mutant that drops the workflow memory line failed the workflow test.
- A mutant that suppresses unreadable-memory warnings failed the malformed-memory test.
- A direct probe with exactly 2048 valid memory bytes returned exit 0 with no warning in the current code.

## Not verified

- A separate OS permission-denied read was not reproduced because this audit runs as a privileged user. The malformed-memory path and the current read-error handling were checked.

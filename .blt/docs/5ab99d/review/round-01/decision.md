# Decision: B41, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Keep MCP start output valid on memory errors

- Change: keep the MCP `start` result parseable when memory cannot be read, while returning the workflow and the warning.
- Where: `src/mcp.rs` and `tests/cli.rs`.
- Done when: a malformed `.blt/memory.md` MCP `start` call returns valid JSON in `result.content[0].text`, with the workflow and the memory-read warning, and the test covers it.

### D2 (P2) Test the exact memory size limit

- Change: add boundary coverage for the strict 2048-byte limit.
- Where: `tests/cli.rs` for a valid 2048-byte memory and a memory larger than 2048 bytes.
- Done when: 2048 bytes produces no warning, a larger file produces the warning, and the `size >= 2048` mutant fails.

### D3 (P2) Test the required documentation

- Change: add checks for the B41 memory statements in `README.md` and `SPEC.md`.
- Where: `tests/cli.rs`.
- Done when: removing either document's automatic-memory or size-warning text fails a test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other points were raised. |

## Decided by the person

None. No contract or scope decision was needed.

## Sources

- `blt show B41`
- `.blt/docs/5ab99d/review/round-01/handoff.md`
- `src/commands.rs`
- `src/instructions.rs`
- `src/mcp.rs`
- `README.md`
- `SPEC.md`
- `tests/cli.rs`
- `cargo fmt --check`
- `cargo clippy --locked -- -D warnings`
- `cargo test --locked`

# Decision: B41, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Restore project memory in all start interfaces

- Change: restore the B41 implementation that reads valid `.blt/memory.md` and appends it after the workflow for `start`, `start --json`, `start --hook-json`, and MCP `start`. Keep unreadable memory non-fatal and return the workflow with a warning. Keep MCP output valid JSON by placing warnings beside the workflow JSON.
- Where: `src/commands.rs`, `src/mcp.rs`, and `tests/cli.rs`.
- Done when: readable memory appears in all four start interfaces; malformed memory leaves each interface usable and reports the `blt check` warning; `mcp_start_keeps_json_valid_when_memory_is_malformed` and the readable-memory tests pass.

### D2 (P2) State automatic project facts in the workflow and test the exact sentence

- Change: update the workflow in `src/instructions.rs` to say that project facts are below, while keeping `blt recall [TOPIC]` and `blt remember TOPIC TEXT`.
- Where: `src/instructions.rs` and `tests/cli.rs`.
- Done when: `blt start` contains the exact automatic-loading sentence and `start_covers_workflow_rules_in_order` fails when that sentence is removed.

### D3 (P2) Warn when memory exceeds 2048 bytes

- Change: add the strict `memory.md` size warning to `check`.
- Where: `src/commands.rs` and `tests/cli.rs`.
- Done when: exactly 2048 bytes has no warning, 2049 bytes has the `larger than 2048 bytes` warning, and `memory_size_warning_has_a_strict_2048_byte_limit` fails for a `>= 2048` mutant.

### D4 (P2) Update memory documentation and regression coverage

- Change: update README and SPEC to describe automatic memory loading, non-fatal unreadable memory, and the 2048-byte warning. Replace the old hook assertion that memory must be absent with assertions that readable memory is present and issue bodies remain absent.
- Where: `README.md`, `SPEC.md`, and `tests/cli.rs`.
- Done when: `memory_documentation_describes_automatic_loading_and_size_warning` fails if either document loses its required statements, and the full test suite covers the hook memory behavior.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five findings are reproduced contract violations or missing protection. |

## Decided by the person

None. No contract or scope decision was needed.

## Sources

- `blt show B41`
- `.blt/docs/5ab99d/review/round-01/decision.md`
- `.blt/docs/5ab99d/review/round-02/handoff.md`
- `src/commands.rs`
- `src/instructions.rs`
- `src/mcp.rs`
- `README.md`
- `SPEC.md`
- `tests/cli.rs`
- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- Direct CLI and MCP probes described in this report
- Temporary mutants described in this report

# Audit: B66, round 01 (lead)

## Verdict

no findings

## Code state

Matches the handoff (`HEAD bac1dbb9777adc85cb314cba489fd2f960fd2b28 diff 3625c04d464c untracked e69de29bb2d1`) in `/config/workspace/Billet-b66` (branch `b66-show-all-project-facts-in-blt-recall-without-a-topic`).

## Findings

None.

## Verified claims

- `blt recall` without a topic prints every fact (topic and two-space-indented value, blank lines kept unindented, separated by blank lines, in `memory.md` order) — `src/commands.rs:3156-3185`, `tests/cli.rs:1625-1628` (`memory_roundtrip`), `tests/cli.rs:1649-1659` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`), `tests/cli.rs:1696`, `tests/cli.rs:1722`. Mutants caught:
  - M1 (reverse order in plain-text `blt recall`, `mem.entries.iter().rev().enumerate()` in `src/commands.rs:3166`): caught by `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` (exit 101, 1 failed).
  - M2 (indent empty lines inside a multiline value with `"  "` in `src/commands.rs:3173-3181`): caught by `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` (exit 101, 1 failed).
- Empty memory prints `No project facts.` and exits 0 — `src/commands.rs:3162-3163`, `tests/cli.rs:1618`, `tests/cli.rs:1643`, `tests/cli.rs:1710`. Mutant caught:
  - M3 (return `Err(fail("No project facts."))` on empty memory in `src/commands.rs:3163`): caught by `memory_roundtrip` and `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` (exit 101, 2 failed).
- `blt recall TOPIC` unchanged — `src/commands.rs:3187-3196`, `tests/cli.rs:1623-1624,1633-1635`, `tests/cli.rs:1673-1677`, `tests/cli.rs:1697-1699`. Mutant caught:
  - M4 (return `{topic}\n  {v}\n` instead of `{v}\n` for `Some(topic)` plain text in `src/commands.rs:3194`): caught by `memory_roundtrip` and `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` (exit 101, 2 failed).
- `blt recall --json` without a topic returns `[{topic,value},...]` in `memory.md` order (`[]` when empty) — `src/commands.rs:3149-3161`, `tests/cli.rs:1619,1629-1632`, `tests/cli.rs:1644,1660-1662`, `tests/cli.rs:1711`. Mutant caught:
  - M5 (emit `"text"` instead of `"value"` in the no-topic JSON array items in `src/commands.rs:3160`): caught by `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` (exit 101, 1 failed).
- MCP `recall` tool gives the same data as the CLI — `src/mcp.rs:193,255-257`, `tests/cli.rs:1645-1647,1664-1682`, `tests/cli.rs:3739-3743` (`mcp_cli_parity_all_tools`), and `blt mcp` `tools/list` output (`inputSchema` with optional `topic`). Mutant caught:
  - M6 (skip `--json` for `"recall"` in `build_args`, `src/mcp.rs:255`): caught by `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp` and `mcp_cli_parity_all_tools` (exit 101, 2 failed).
- Minor release note (`Cargo.toml` stays `1.3.1`, `Cargo.lock` stays `1.3.1` because B66 is not a release issue; JSON and MCP output shape change goes in the next minor release, not a patch release) — no mutant needed (release policy, not code behavior).
- Help, `SPEC.md`, and `README.md` updated — `src/commands.rs:1194,1411` verified via `blt help`, `blt help recall`, and `blt recall --help`; `SPEC.md:342-345,551-553,664`; `README.md:76-77`; `tests/cli.rs:1684-1685,1788-1802` (`memory_documentation_describes_automatic_loading_and_size_warning`) — no mutant needed (text and documents).
- Gates verified in `/config/workspace/Billet-b66` — `cargo fmt --check` (exit 0), `cargo clippy --all-targets -- -D warnings` (exit 0), `cargo test --locked -q` (11 unit tests, 165 integration tests, 0 failed, exit 0), and the 6 claimed integration tests (`memory_roundtrip`, `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`, `forget_removes_one_topic_and_keeps_the_rest`, `forget_keeps_the_order_of_the_topics_after_the_removed_one`, `mcp_cli_parity_all_tools`, `memory_documentation_describes_automatic_loading_and_size_warning` — 6 passed, 0 failed) — no mutant needed (direct gate check).
- Edge-case probes run in a temporary directory (`/config/workspace/Billet/tmp/audit-b66-probe`, deleted after) against `/config/workspace/Billet-b66/target/debug/blt` — no mutant needed (verified directly by probes):
  - Missing `memory.md`: `blt recall`, `blt recall --json` fail nonzero with empty stdout and `partial .blt registry at .blt; run \`blt init\` to repair` on stderr; MCP `recall` returns `isError: true` with the same message.
  - Corrupt `memory.md`: `blt recall`, `blt recall --json` fail nonzero with empty stdout and `memory.md: memory.md missing header` on stderr; MCP `recall` returns `isError: true` with the same message.
  - Read-only `.blt` (`chmod -R a-w`): `blt recall` and `blt recall --json` pass on both empty and populated registries.
  - Special characters (`"`, `\`, leading spaces, empty values, trailing newline), updating an existing topic in place preserves `memory.md` order, `--json` before or after `recall` gives the same valid JSON (`jq`), and MCP `tools/call` for `recall` with `{}` or omitted `arguments` matches `blt recall --json` byte for byte.
  - Invalid args (`blt recall a b`) fail with `expected at most one topic`; unknown topic (`blt recall nonexistent --json`) fails with empty stdout and `unknown topic nonexistent` on stderr.

## Not verified

None.

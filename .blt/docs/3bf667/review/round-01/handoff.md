# Handoff: B66, round 01

## Summary

Updated `blt recall` without a topic to display all project facts with their text in `memory.md` order (or `No project facts.` when empty), updated `--json` and MCP `recall` output to return an array of `{topic,value}` objects (`[]` when empty), and updated help, `SPEC.md`, `README.md`, and tests in the `Billet-b66` worktree.

## Changes

- `src/commands.rs`:
  - `cmd_recall` (`None` branch): iterates `mem.entries` in `memory.md` order instead of sorting topic names; in plain text prints `No project facts.` when empty and otherwise prints each topic line followed by two-space-indented value lines separated by blank lines; in `--json` returns `[{topic,value},...]` (`[]` when empty).
  - `COMMANDS` (`recall`): changed description to `"read one project fact, or all of them"`.
  - `command_details` (`"recall"`): added `"Without TOPIC, prints every project fact in memory.md order."`.
- `SPEC.md` and `README.md`: updated `recall` text and JSON behavior descriptions.
- `tests/cli.rs`: updated `memory_roundtrip`, `forget_removes_one_topic_and_keeps_the_rest`, and `forget_keeps_the_order_of_the_topics_after_the_removed_one`; added `recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt recall` with no topic prints every fact (topic and text) in `memory.md` order | `tests/cli.rs:1649-1659` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`), `tests/cli.rs:1625-1628` (`memory_roundtrip`), `tests/cli.rs:1696`, `tests/cli.rs:1722` |
| Empty memory prints one line and exits 0 | `tests/cli.rs:1618` (`memory_roundtrip`), `tests/cli.rs:1643` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`), `tests/cli.rs:1710` (`forget_removes_one_topic_and_keeps_the_rest`) |
| `blt recall TOPIC` unchanged | `tests/cli.rs:1623-1624,1633-1635` (`memory_roundtrip`), `tests/cli.rs:1673-1677` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`), `tests/cli.rs:1697-1699` |
| `blt recall --json` with no topic returns array of `{topic,value}` or `[]` | `tests/cli.rs:1619,1629-1632` (`memory_roundtrip`), `tests/cli.rs:1644,1660-1662` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`), `tests/cli.rs:1711` |
| MCP `recall` tool gives the same data as CLI | `tests/cli.rs:1645-1647,1664-1682` (`recall_without_topic_shows_all_facts_in_memory_order_and_matches_mcp`); `tests/cli.rs:3739-3743` (`mcp_cli_parity_all_tools`) |
| Breaking JSON/MCP change targets next minor release, not patch | `Cargo.toml` stays at `1.3.1` because B66 is not a release issue; the JSON/MCP shape change is flagged here for the next minor release (`1.4.0`), not a patch release |
| Help, `SPEC.md`, and `README.md` updated | `tests/cli.rs:1684-1685` (`blt help recall`); `SPEC.md:342-345,551-553,664`; `README.md:76-77`; `tests/cli.rs:1788-1802` (`memory_documentation_describes_automatic_loading_and_size_warning`) |
| `cargo fmt`, `cargo clippy -D warnings`, and full test suite pass | `cd /config/workspace/Billet-b66 && cargo fmt && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` exited 0 (11 unit + 165 integration tests passed) |

## Checks run

- `cd /config/workspace/Billet-b66 && cargo fmt && cargo fmt --check` — passed (exit 0).
- `cd /config/workspace/Billet-b66 && cargo clippy --all-targets -- -D warnings` — passed with no warnings (exit 0).
- `cd /config/workspace/Billet-b66 && cargo test -q` — passed: 11 unit tests, 165 integration tests (`tests/cli.rs`), 0 failed (exit 0).
- `cd /config/workspace/Billet && git status --short` — confirmed `main` has no source, test, or doc changes (only `.blt/` files).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b66
Branch: b66-show-all-project-facts-in-blt-recall-without-a-topic
Fingerprint: HEAD bac1dbb9777adc85cb314cba489fd2f960fd2b28 diff 3625c04d464c untracked e69de29bb2d1
Change: 6e220535c77da96acb722e91fce2c3979713ea19

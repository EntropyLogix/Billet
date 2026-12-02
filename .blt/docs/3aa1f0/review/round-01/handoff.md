# Handoff: B56, round 01

## Summary

Added `blt forget TOPIC`. It removes a topic and its text from `.blt/memory.md`. Other topics keep their order. An unknown topic fails with `unknown topic NAME` and changes nothing. The same command is an MCP tool.

## Changes

- src/commands.rs: `ARGS_FORGET`, `CommandSpec` `forget` (group Memory, mcp: true), example text, `handle_forget`, `cmd_forget`.
- README.md: command list and memory paragraph.
- SPEC.md: memory bullet.
- tests/cli.rs: new tests, parity case, text-field tables.
- Help, MCP tool list and completion are built from the `CommandSpec`, so they need no other change.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt forget TOPIC` removes the topic; other topics and order stay | tests/cli.rs `forget_removes_one_topic_and_keeps_the_rest`: `recall` gives `alpha\ngamma\n`, memory.md equals the exact expected text |
| Unknown topic fails with clear message, changes nothing | tests/cli.rs `forget_of_an_unknown_topic_fails_and_changes_nothing`: stderr has `unknown topic nope`, memory.md bytes equal before; also no arg, two args, invalid topic fail |
| MCP tool works as CLI | tests/cli.rs MCP parity case `("forget", {"topic":"parity"}, ["forget","parity"])`; the test also fails if a tool has no case |
| Text argument rules | tests/cli.rs `every_text_argument_by_kind`: `("forget","topic",Topic)` declared; accepted value is removed, refused values change nothing |
| Help, completion | `cargo run -q -- --help` lists `forget TOPIC`; `blt forget --help` shows examples; `blt __complete 0 f` prints `forget` |
| SPEC.md, README.md text | git diff of both files |

## Checks run

- `cargo fmt --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --quiet`: all pass (161 in tests/cli.rs, 11 others)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b56
Branch: b56-add-blt-forget-to-remove-a-memory-topic
Fingerprint: HEAD 28154dd9407afa7746fe88d0f0f29693033aae16 diff 1828a2cd66a5 untracked e69de29bb2d1

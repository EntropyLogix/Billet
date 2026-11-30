# Handoff: B33, round 01

## Summary

`blt init` in a subdirectory (no .git) of a registry now names the registry by its absolute path: `refusing to nest .blt under existing registry at /abs/path/proj/.blt`. Before, the message always said `.blt`. The contract allows the absolute path or a path relative to the current directory; I chose the absolute path, because the current directory of an MCP server is not known to the client, so a relative path would not help there.

## Changes

- `src/store.rs:555` (`init`): the message uses `path_text(&dir.join(".blt"))` in place of `path_text(diagnostic_path(&dir.join(".blt")))`. `dir` comes from `ancestors(cwd)`, and `cwd` comes from `std::env::current_dir()` (`src/main.rs:5`), so the path is absolute.
- `tests/cli.rs:1382` (`init_names_ignored_blt_dir_when_it_refuses`): the expected text now ends with the absolute registry path (`{value}` = `proj/.blt` as an absolute path), not `.blt`. It is checked for the CLI (stderr) and for the MCP `init` tool.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| CLI message names the registry | `tests/cli.rs:1392` `assert!(stderr.contains(&nested))` with `nested` from `tests/cli.rs:1382`; `cargo test` passes |
| MCP message names the registry | `tests/cli.rs:1409` `assert!(mcp_text(&init).contains(&nested))`; `cargo test` passes |
| Manual check | in a scratch dir outside the repository: `blt init --no-hooks` in `proj`, then in `proj/sub` → `blt: refusing to nest .blt under existing registry at <scratch>/b33/proj/.blt`, exit 1 |

## Checks run

- `cargo fmt --check`: no output, exit 0
- `cargo clippy --all-targets -- -D warnings`: finished with no warnings
- `cargo test`: all test results `ok` (11 + 74 passed, 0 failed), exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b33
Branch: b33-init-nesting-path
Fingerprint: HEAD e98fd892f9f7d5f4d57482cd615166530dfe67d2 diff c2918d79113c untracked e69de29bb2d1

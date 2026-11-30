# Handoff: B24, round 01

## Summary

`BLT_DIR`, when set and not empty, names the registry's `.blt` directory itself (the one accepted form; a relative value is resolved against the current directory). Every command except `init`, CLI and MCP, uses it before the linked-worktree redirection and without walking up or running Git. Invalid values are refused with a message naming `BLT_DIR` and its value, never falling back. `show`, `check` and `start` print `Registry: PATH (from BLT_DIR)`; `init` ignores the variable and warns. SPEC.md and README.md document it, including an MCP client example.

## Changes

- `src/store.rs`: `DIR_VARIABLE`, `dir_variable()` (unset or empty → `None`), `named_registry()` (lexically normalized `cwd.join(value)`; requires last component `.blt`, an existing real directory, and `validate_registry`), and `discover_raw()` checks `BLT_DIR` first (src/store.rs:469). `check`, which uses `discover_raw`, therefore also refuses a partial registry named by `BLT_DIR` instead of diagnosing it. A value naming the directory that holds a `.blt` gets the `.blt` path to use. The refusal for a linked worktree whose main checkout cannot be located now ends with `; set BLT_DIR to the registry's .blt directory to use it from here` (src/store.rs:346; from the B23 note on this issue); the `init` refusal for the same layout does not mention `BLT_DIR`, because `init` ignores it.
- `src/commands.rs`: `redirection()` returns `Registry: PATH (from BLT_DIR)` when the variable is set, without running Git (src/commands.rs:730); `show` (text and JSON), `check`, `start` (text, `--json`, `--hook-json`) reuse it, so JSON gets the `registry` field and text `show` gets absolute document paths. `handle_init` adds the warning `BLT_DIR=VALUE is ignored; \`blt init\` initializes the current directory only` (src/commands.rs:1638; on CLI stderr, in the MCP tool result text). `cmd_init` now locks `cwd/.blt` directly instead of discovering (src/commands.rs:1762), so `init` never touches the `BLT_DIR` registry.
- `tests/cli.rs`: five new tests (below); `blt_command()` (tests/cli.rs:49) replaces every direct spawn of the binary and removes `BLT_DIR`, and the crew and shell-completion spawns also remove it, so an inherited `BLT_DIR` cannot change the suite's result. `McpSession::start_with` takes a prepared command.
- `SPEC.md`: discovery contract (the "no project override" sentence now names `BLT_DIR` as the only override), precedence, refusals, identification, `init`; the cannot-be-located refusal points to `BLT_DIR`; new acceptance check.
- `README.md`: new "Registry location" section (form, precedence, refusals, `Registry:` line, `init`), a pointer in "Linked worktrees", the MCP section names `BLT_DIR` and shows a `.mcp.json` entry with `"env": {"BLT_DIR": ...}`, and the hook paragraph covers `BLT_DIR`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Valid `BLT_DIR` from an unrelated directory (absolute and relative), and from a directory holding another registry, reads and writes the named registry | `blt_dir_names_registry_from_unrelated_directory`: tests/cli.rs:1005, 1009, 1013, 1022, 1026-1028 |
| Valid `BLT_DIR` from a linked worktree and its subdirectory wins over the redirection, writes there, needs no Git, leaves main and branch `.blt` unchanged | `blt_dir_precedes_linked_worktree_redirection`: tests/cli.rs:1193, 1197-1204, 1207, 1220-1223 |
| `BLT_DIR` from a worktree whose main checkout cannot be located (`--separate-git-dir`), and the refusal pointing to `BLT_DIR` | same test: refusal via `refused_without_change` (tests/cli.rs:1250-1254), success tests/cli.rs:1256, 1261; `init` refusal without `BLT_DIR` tests/cli.rs:1263 |
| Invalid value refused naming the variable and value, no fallback (cwd holds a valid registry), registry unchanged: missing path, relative missing path, holding directory, non-`.blt` directory, partial registry, file; for `ready`, `show`, `check`, `start`, `start --hook-json`, `add` | `blt_dir_refuses_invalid_values_without_fallback`: tests/cli.rs:1154, 1159, 1160, 1163, 1164 |
| `show`/`check`/`start` name the registry (text, JSON, hook) | tests/cli.rs:1031, 1035, 1036, 1041, 1047, 1050, 1053 |
| `init` ignores `BLT_DIR` (valid, invalid), says so, initializes cwd only; empty value gives no warning | `init_ignores_blt_dir`: tests/cli.rs:1283-1295, 1301-1303, 1308-1310 |
| Unset and empty `BLT_DIR` behave as before | tests/cli.rs:1056, 1060 (no-registry error identical), 1070-1072 (`show`, `show --json`, `check`, `start`, `start --json`, `start --hook-json` identical, no registry line) |
| MCP call with `BLT_DIR` (show, note, start, init warning) and MCP refusal of an invalid value | `mcp_uses_blt_dir`: tests/cli.rs:1329-1351, 1363-1364 |
| SPEC.md and README.md document the variable, precedence, MCP client example | `git diff main -- SPEC.md README.md` in the worktree: SPEC "Installation And Project Discovery" and Acceptance Checks; README "Registry location", "Linked worktrees", "MCP server", hook paragraph. Not tested; read the diff |

## Checks run

All in /config/workspace/Billet-b24, after the last edit:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0 (lib 11 passed, cli 71 passed)
- `cargo +1.89 test --locked`: exit 0 (same counts)
- `BLT_DIR=/nonexistent/.blt cargo test --locked`: exit 0 (before isolating the crew and shell spawns, 7 tests failed this way)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b24
Branch: b24
Fingerprint: HEAD 5d66cb3a79a66b37095427013e5e15af3f9c3b1e diff 4eeaf7a80ee5 untracked e69de29bb2d1

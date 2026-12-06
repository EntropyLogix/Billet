# Handoff: B110, round 01

## Summary

The issue hash is now named Hash. `blt show` prints `Hash:` and JSON `hash`; `blt update` takes `--if-hash`. The old `--if-version`, MCP `if_version` and JSON `version` still work and are hidden.

## Changes

- `src/commands.rs`: arg `if_hash` (`--if-hash`), help text, `Hash:` line, JSON `hash` plus hidden `version`, refusal text uses "hash"; hidden `--if-version` in `parse_table` (not in help, not in completion).
- `src/mcp.rs`: hidden `if_version` argument is renamed to `if_hash` before validation; the schema lists only `if_hash`.
- `src/store.rs`: `version_of` is now `hash_of`. `src/text.rs`: `TextKind::Hash`, message "--if-hash needs the hash from blt show".
- `src/instructions.rs`, `loop/roles/{dev,architect,lead,designer}.md`, `loop/README.md`, `loop/bin/loop`, README, SPEC: new words.
- `packaging/notes/v1.4.5.md`: release notes with the new names, the old names, and that the old ones go away later.
- `tests/cli.rs`: tests renamed to the new words; new test `old_names_of_the_hash_still_work`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `Hash:` in text | tests/cli.rs:21102 `show_gives_the_hash_for_every_status` (Hash line for every status, one line, JSON `"hash"` position) |
| `hash` in JSON | same test, `show_value(..)["hash"]`; `numbers_follow_the_configured_prefix` checks the full JSON with `hash` and `version` |
| `--if-hash` write | tests/cli.rs:21168 `update_with_the_current_hash_writes` |
| `--if-hash` refusal, new words | tests/cli.rs:21224 `update_with_an_old_hash_is_refused` (`refusal()` has "is not at hash", "new hash", `Next: blt show`) |
| MCP `if_hash` | tests/cli.rs:21395 `mcp_update_checks_the_hash` |
| old names still work | tests/cli.rs:21447 `old_names_of_the_hash_still_work`: `--if-version` write and refusal, MCP `if_version`, JSON `version` equals `hash`, not in `tools/list` |
| no old word in help and roles | tests/cli.rs:21490 `help_and_texts_name_if_hash`: `help update` and `help` have no "version"/"if-version"; `blt start` has no "version"; role files have no "if-version" or "Version" |
| docs and release notes | README, SPEC, loop/README.md changed; `grep -rn "if-version\|if_version\|Version:"` outside `.blt` and tests finds only the release notes (v1.4.4, v1.4.5) and the hidden code in `src/commands.rs` and `src/mcp.rs` |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 252 passed in `cli`, 13 in unit tests, 0 failed

## Disputed

None. Choices: the MCP `if_version` is also kept hidden (the contract names the CLI option and the JSON key; this keeps old callers working). The version in Cargo.toml is not changed; a person does the release.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b110
Branch: b110-name-the-issue-hash-hash-not-version
Fingerprint: HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 72ed68135f1d untracked 561f20732d78

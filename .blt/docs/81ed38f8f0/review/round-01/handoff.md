# Handoff: B215, round 01

## Summary

Every `blt-loop` command and subcommand now prints only its own usage for `--help` and `-h`. Top-level `--help` still prints all commands. The full list of commands and subcommands comes from one table.

## Changes

- `src/loop/help.rs`: one `COMMANDS` table with the path, own usage and handler of every command, including all `navigate` and `session` subcommands. It resolves the command path and the help flag.
- `src/loop/main.rs`: checks help before command work, prints the table usage with exit code 0 and dispatches top-level commands through the table.
- `src/loop/navigate.rs`, `src/loop/session.rs`: subcommands must exist in the help table. `src/loop/navigate.rs` uses the shared navigate usage string.
- `src/loop/work.rs`, `src/loop/cruise.rs`, `src/loop/session.rs`: removed old help branches that printed all commands.
- `tests/cli.rs`: one family test covers every command and subcommand with `--help` and `-h`, checks usage, exit code 0, empty stderr and unchanged files. The old weaker help check was removed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Each `blt-loop` command and subcommand prints only its own usage for `--help` and `-h`, with exit code 0, and writes nothing. | `tests/cli.rs:13506` (`loop_help_prints_only_each_command_usage_without_writing`) loops `loop_help::COMMANDS` from `src/loop/help.rs:37` and runs each path with `--help` and `-h` (`tests/cli.rs:13562`). It asserts exit code 0 (`tests/cli.rs:13567`), stdout equal to the table usage plus newline (`tests/cli.rs:13573`), empty stderr (`tests/cli.rs:13574`) and unchanged `tree_bytes_b23` snapshots of the repository and root (`tests/cli.rs:13579`). The root snapshot includes the notes folder and loop state folder made at `tests/cli.rs:13508` and `tests/cli.rs:13511`. |
| Help works in positions after the command or subcommand: `work ID --help`, `session start --help dev`, `navigate save --help`, `navigate decide TOPIC TEXT -h` and others. | `tests/cli.rs:13589` lists these cases; `tests/cli.rs:13613` checks code 0, own usage, empty stderr and unchanged snapshots. `wants_help` at `src/loop/help.rs:420` scans arguments before `--`. |
| `blt-loop --help` still prints the usage of all commands. | `tests/cli.rs:13529` and `tests/cli.rs:13634` compare `--help` and `-h` stdout with the full usage; both check exit code 0, empty stderr and unchanged snapshots. |
| The test fails when a new command is added without its own usage. | `tests/cli.rs:13535` parses every documented command path from `blt-loop --help` and requires a table entry (`tests/cli.rs:13538`). `tests/cli.rs:13550` requires each table usage to start with `usage: blt-loop <path>` (`tests/cli.rs:13552`) and differ from the full usage (`tests/cli.rs:13560`). Top-level dispatch uses the table (`src/loop/main.rs:226`); navigate and session reject subcommands absent from the table (`src/loop/navigate.rs:1706`, `src/loop/session.rs:2042`). |
| Help writes nothing in the repository, notes or loop state folder. | Every case asserts unchanged snapshots (`tests/cli.rs:13534`, `tests/cli.rs:13579`, `tests/cli.rs:13632`, `tests/cli.rs:13640`). Help is handled before command dispatch at `src/loop/main.rs:212`; no command body runs. `cargo test --locked` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed. 803 passed and 1 ignored in `tests/cli.rs`; 23 passed in `tests/loop_prompts.rs`; other test binaries passed. Total 826 passed, 1 ignored. The full run took about 161 seconds.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b215
Branch: b215-print-only-the-command-s-own-usage-for-help-in-every-blt-loop-command
Fingerprint: HEAD 27d3c266cd86f9d1918c13381acdd31fc47c6ca0 diff 2d60da59febe untracked 5ffa49e42e24
Change: 22be3e8272c94386765a9456abd0fd3610ee1fa3
Change base: 27d3c266cd86f9d1918c13381acdd31fc47c6ca0
Change tree: 6af7d38ac115f0b12dcc46bba373d6beec34d222

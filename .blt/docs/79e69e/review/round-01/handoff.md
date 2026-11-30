# Handoff: B18, round 01

## Summary

Implemented per-command CLI help and usage hints for B18. The implementation is in branch `dev/b18-cli-help` at worktree `/tmp/Billet-B18`.

## Changes

- Added generated command pages with a synopsis, option lines, and examples.
- Added `blt help CMD`, `blt CMD --help`, and `blt CMD -h` handling with identical stdout and exit status.
- Added command synopsis and `See 'blt help CMD'.` to CLI usage errors while leaving MCP error text unchanged.
- Replaced single-letter synopsis placeholders with descriptive names and kept the grouped help compact.
- Extended the command contract tests to cover every command page and unknown help requests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Per-command help forms | `tests/cli.rs:5154-5159` checks `help CMD`, `CMD --help`, and `CMD -h` for every `COMMANDS` entry and requires options and examples. `cargo test --locked` passed. |
| Usage error hints | `src/commands.rs:1349-1359` formats the synopsis and help reference for code 2 errors. `tests/cli.rs:5122-5146` verifies the format across command refusals. |
| Self-describing synopses | `src/commands.rs:904-1112` uses descriptive placeholders. `tests/cli.rs:5336-5343` checks the general help for `PRIORITY` and rejects `-p N`. |
| Unknown command help | `tests/cli.rs:5347-5352` verifies `blt help UNKNOWN` exits 2 and reports the unknown command. |
| Compact general help | `src/commands.rs:1310-1347` keeps grouped help within 80 columns and mentions `blt help CMD`. `tests/cli.rs:5337-5345` verifies both properties. |

## Checks run

- `cargo fmt -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed with 11 library tests and 42 CLI tests.
- Manual comparison of all 21 command pages confirmed identical output for the three help forms.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 82dd4dd5db172319e4c19d066e1da8b6588a17d8 diff b1182bfb93cc untracked e69de29bb2d1

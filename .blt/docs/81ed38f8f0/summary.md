# Archive: B215

## Work

Made every `blt-loop` command and subcommand (including all `navigate` and `session` subcommands) print only its own usage for `--help` and `-h` with exit code 0 and without writing files, while keeping `blt-loop --help` as the full usage:

- Added a single `COMMANDS` table in `src/loop/help.rs` with path, usage, and handler for each command and subcommand.
- Updated `src/loop/main.rs` to check help before command work and dispatch through the table.
- Updated `src/loop/navigate.rs` and `src/loop/session.rs` to require subcommands to exist in the table, and removed old full-usage help branches in `src/loop/work.rs`, `src/loop/cruise.rs`, and `src/loop/session.rs`.
- Added `loop_help_prints_only_each_command_usage_without_writing` in `tests/cli.rs` to check every command and subcommand with `--help` and `-h`, verify unchanged repository, notes, and state files, and fail when a command is missing from the table.

## Decisions

None. Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

376d5c5 Print only each blt-loop command's own usage for help

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/81ed38f8f0/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/81ed38f8f0/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/81ed38f8f0/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/81ed38f8f0/sessions.jsonl'

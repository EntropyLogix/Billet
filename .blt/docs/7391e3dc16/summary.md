# Archive: B209

## Work

Fixed `blt-loop` help and ID argument checks so bad calls print usage or a refusal with a `Next:` line and write no files:

- `src/loop/main.rs`: `--help` or `-h` as the first argument of any command prints usage and exits 0.
- `src/loop/work.rs`: detects help before project checks, validates the ID and options before loading or writing, and adds `Next:` lines to refusals.
- `src/loop/issue.rs`: adds `id_not_option` and `valid_id`; `load_at` rejects `blt show` output without a non-empty `id` and `docs_dir`.
- `src/loop/review_role.rs`, `src/loop/contract_role.rs`, `src/loop/status.rs`, `src/loop/report.rs`, `src/loop/answer.rs`, `src/loop/session.rs`, `src/loop/close.rs`, `src/loop/cruise.rs`, `src/loop/sync/contribute.rs`: reject empty or option IDs before loading, handle `--help`/`-h` for session and cruise forms, and add `Next:` lines to the new refusals.
- `tests/cli.rs`: adds `loop_id_commands_reject_help_and_bad_ids_without_writing`.

Passed `fmt`, `clippy`, and `cargo test`.

## Decisions

None.

## Rejected points

- lead-1 (P3): `Next:` lines for older refusals (`audit ID --bogus`, `answer ID`, `status` extra args, `close --x`). Not in the contract's "Done when" (work, help, empty ID); no change. May become its own issue.

## Commits

992e81af32923c7d44fdf3eae1540086e49b9581 Print usage for help and refuse bad IDs before writing files

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7391e3dc16/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7391e3dc16/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7391e3dc16/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/7391e3dc16/sessions.jsonl'

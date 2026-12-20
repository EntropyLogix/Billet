# Archive: B101

## Work

- `src/loop/report/transcript.rs`: read Devin ATIF transcripts from `${XDG_DATA_HOME:-~/.local/share}/devin/cli/transcripts/SESSION.json` and `.../agent_logs/devin-SESSION.json` for role and supervisor sessions. Count each `step_id` once and filter supervisor windows by `timestamp`. Map `prompt_tokens` less `cached_tokens` and `extra.cache_creation_input_tokens` to Input, `completion_tokens` to Output, `cached_tokens` to Cache read, `extra.cache_creation_input_tokens` to Cache write, and `model_name` to Model.
- `loop/README.md`: describe Devin token files, fields, mapping, `model_name`, and `XDG_DATA_HOME`.
- `tests/cli.rs`, `tests/fixtures/devin-sample.json`, `tests/fixtures/devin-cache.json`: add real sample and cache fixtures and tests for role, supervisor window, and missing/invalid/empty transcripts.

## Decisions

- No contract point changed. Accepted in round 01.

## Rejected points

None.

## Commits

432e238a102bcd77a8bd1b23c36a8b72ced345c7 Count Devin tokens in blt-loop report

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5c4471/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5c4471/review/round-01/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5c4471/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5c4471/review/round-01/handoff.md'

---
id: "8e25cdfd0d"
number: 166
title: "Remove test directories after each test"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-16T04:59:44Z"
updated_at: "2026-12-20T05:02:27Z"
closed_at: "2026-12-16T21:19:35Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Test helpers remove their test directory on pass and keep it on failure

The test suite leaves its directories in `/tmp/billet-tests`. On this machine there were about 32,000 `run-*` directories (22 GB) from one week of loop rounds.

- `dir_path()` in `tests/cli.rs` calls `std::mem::forget` on its `TestDir`, so its directory is never removed, also when the test passes. `mode_project`, `Supervised` and five other places use it: about 60 directories stay after each full run.
- `TestDir` keeps its directory when a test fails. This is wanted: a person can look at it.

## Change

- `dir_path()`, `mode_project()`, `Supervised` and every other test helper keep a guard that removes the test directory when the test ends without a failure, as `TestDir` does.
- A failed test keeps its directory, as now.
- Check the other test files (for example `tests/loop_prompts/sandbox.rs` with `billet-loop-golden`) for the same fault and fix them the same way.

## Done when

- After a full passing `cargo test`, no new directory is left in `billet-tests` or `billet-loop-golden` under the temporary directory.
- A failed test still keeps its directory.
- The gates from the README pass.


## History

- 2026-12-16 04:59:44 UTC approved
- 2026-12-16 20:51:49 UTC submitted for review by dev
  summary: round 01: remove passing test directories with guards and keep failed ones
- 2026-12-16 21:19:35 UTC closed: accepted in round 01

## Notes

- 2026-12-16 21:19:35 UTC closer: code commits: 14dd1ce82be147993067543bf1cc14fd7412ced3 7a89bf66babca56d68bf62d5bbfd239a24037019
- 2026-12-20 05:02:27 UTC archivist: archive: summary written


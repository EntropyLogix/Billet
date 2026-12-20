# Archive: B166

## Work

Changed test helpers to keep a guard that removes their test directory when a test passes and keeps it when a test fails.

- `tests/cli.rs`: removed `dir_path()`. `mode_project`, `Supervised`, and `Navigator` keep a `TestDir` guard. Local shim helpers use `dir()`. Shared `looppath`, `loopblt`, and `forktools` directories use `OnceLock<TestDir>` with `atexit` cleanup on process exit.
- `tests/loop_prompts/sandbox.rs`: `Temp` keeps its directory when a test panics.
- `src/store.rs`, `src/loop/issue.rs`, `src/loop/skill.rs`: `scratch` and test `TestDir` guards remove their directories on pass and keep them on panic.

## Decisions

None.

## Rejected points

- `lead-1` (P3, no test for "failed test keeps its directory"): rejected. The contract names no such test; checking it needs a child process, and the rule is two lines in each guard.

## Commits

14dd1ce82be147993067543bf1cc14fd7412ced3 Remove test directories after each test

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8e25cdfd0d/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8e25cdfd0d/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8e25cdfd0d/review/round-01/handoff.md'

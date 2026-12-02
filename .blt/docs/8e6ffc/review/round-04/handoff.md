# Handoff: B52, round 04

## Summary

Fix for round-03 D1: tests only. New cases use `OLD extra` and `NEW extra` (old or current line with more text after it), for `\n` and `\r\n`. They show that `check`, replacement and removal match the whole line exactly. Product code has no change since round 03.

## Changes

- `tests/cli.rs:2537`: `let old = OLD_AGENTS_LINE;` moved up into the `nl` loop, so all case lists can use it.
- `tests/cli.rs:2574`: missing case `{pre}{old} extra{post}`: `check` reports the line missing; `init` appends the current line and keeps `OLD extra`.
- `tests/cli.rs:2575`: missing case `{line} extra{nl}`: `check` reports the line missing; `init` appends the current line.
- `tests/cli.rs:2595`: current-line case `{pre}{line}{nl}{old} extra{post}`: `check` clean; `init` changes nothing.
- `tests/cli.rs:2613-2616`: replacement case `{pre}{old}{nl}{old} extra{post}` gives `{pre}{line}{nl}{old} extra{post}` (only the exact old line is replaced).
- `tests/cli.rs:2645-2648`: removal case `{pre}{line}{nl}{old}{nl}{old} extra{post}` gives `{pre}{line}{nl}{old} extra{post}` (only the exact old line is removed).
- No change to `src/`, README, SPEC or AGENTS.md this round.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: current line + `OLD extra`: `check` clean, `init` changes nothing | `tests/cli.rs:2595`; assertions `:2597` (check clean, `check_unchanged` at `:2554`) and `:2598` (`init_writes` byte compare at `:2564`) |
| D1: `OLD extra` without current line: `check` missing, `init` appends, `OLD extra` kept | `tests/cli.rs:2574`; assertions `:2579-2581` (exit 1, "Billet instructions are missing") and `:2582` (exact bytes `file + appended`), `:2583-2584` (clean, second `init` same bytes) |
| D1: `NEW extra` alone: `check` missing, `init` appends | `tests/cli.rs:2575`; same assertions `:2579-2584` |
| D1: both `\n` and `\r\n` | all cases above are in `for nl in ["\n", "\r\n"]` (`tests/cli.rs:2533`) |
| D1: replacement and removal touch only the exact old line | `tests/cli.rs:2613-2616` (assertion `:2623`) and `:2645-2648` (assertion `:2655`) |
| D1 mutant M7: removal filter `!line.starts_with(OLD_LINE)` | command: applied alone to `src/instructions.rs`, `RUST_BACKTRACE=1 cargo test --locked -q --test cli agent_instruction_line_states` → FAILED, panic `tests/cli.rs:2564` called from `:2655` (removal case `:2645-2648`: `OLD extra` was removed) |
| D1 mutant M10: `has` uses `line.starts_with(wanted)` | same command → FAILED, panic `tests/cli.rs:2554` called from `:2579` (missing case `:2574`: `check` exit 0, expected 1) |
| D1 mutant M11: replacement uses `line.starts_with(OLD_LINE)` | same command → FAILED, panic `tests/cli.rs:2564` called from `:2623` (replacement case `:2613-2616`: `OLD extra` was replaced) |
| Mutants removed | command: `cmp` of the saved copy with `src/instructions.rs` → same; fingerprint below taken after |
| Round-02 D1 and contract items 1-5 | unchanged since round 03; full `cargo test --locked` passes |

## Checks run

- `cargo fmt --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → exit 0; all test results ok (11, 159 and empty suites)

## Disputed

None.

## Unrelated problems recorded

None this round.

Worktree: /config/workspace/Billet-b52
Branch: b52
Fingerprint: HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 8010463e5b3c untracked e69de29bb2d1
Change: 452b3995d2f0b69f34b7567a8a482a5a203a033d

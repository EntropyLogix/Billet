# Handoff: B52, round 03

## Summary

Fix for round-02 D1: `check`, replacement and removal now use one rule to say a line is the old (or current) line. A line ending with `\r\r\n` (or any number of trailing `\r`) now is replaced or removed by `init`, not only accepted by `check`.

## Changes

- `src/instructions.rs:30` `bare`: strips one `\n`, then all trailing `\r` (`trim_end_matches('\r')`).
- `src/instructions.rs:36` `has`: splits with `split_inclusive('\n')` and `bare`, the same as the replacement and removal paths in `update`. `str::lines()` is no longer used.
- `tests/cli.rs:2650-2675` (end of `agent_instruction_line_states_preserve_outside_bytes`): six exact-byte cases with `\r\r` endings.
- `SPEC.md:350-357, 365-367`: "trailing `\r` characters are ignored; `check` and `init` use this one rule"; removal takes "its trailing `\r` characters and `\n`, if any". README:526-529 still matches the code (no `\r` detail there); not changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `OLD\r\r\n` alone becomes `NEW\r\r\n` (rest of line ending kept) | `tests/cli.rs:2653`, assertion `tests/cli.rs:2671` |
| D1: same, with other lines around (no other bytes changed) | `tests/cli.rs:2654-2657`, assertion `:2671` |
| D1: `OLD\r\r` at end of file without `\n` | `tests/cli.rs:2658`, assertion `:2671` |
| D1: `NEW\nOLD\r\r\n` gives `NEW\n` | `tests/cli.rs:2659`, assertion `:2671` |
| D1: old line before new line, `\r\r\n` / `\r\n` | `tests/cli.rs:2660`, assertion `:2671` |
| D1: `NEW\nOLD\r\r` at end of file gives `NEW\n` | `tests/cli.rs:2661`, assertion `:2671` |
| D1: `check` clean before and after | `tests/cli.rs:2669` and `:2672` |
| D1: second `init` changes nothing | `tests/cli.rs:2673-2674` |
| D1: one rule for all three paths | code read: `has` and both `update` paths use `split_inclusive('\n')` + `bare` (`src/instructions.rs:30-62`) |
| D1: test catches the old bug | command: put back the round-02 `bare`/`has`, ran `cargo test --locked -q --test cli agent_instruction_line_states` → FAILED at `tests/cli.rs:2671`, left `OLD\r\r\n`, right `NEW\r\r\n`; code then restored |
| D1: existing `ag-*` cases still pass | `cargo test --locked` → all pass (159 in `cli`) |
| Contract items 1-5 (from round 01/02) | unchanged since round 02; covered by the same tests, `docs_state_agents_line_and_hook_memory` passes |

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
Fingerprint: HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 88d956f14438 untracked e69de29bb2d1

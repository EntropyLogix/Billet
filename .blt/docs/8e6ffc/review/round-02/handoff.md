# Handoff: B52, round 02

## Summary

D1 is done. When `AGENTS.md` has the new line and one or more old lines, `blt init` now removes each old line with its own line ending and changes no other bytes. A file with only the new line stays byte-for-byte. A file with only old lines is still replaced in place. `check` is not changed.

## Changes

- `src/instructions.rs:44` (`update`): if the new line is present and an old line is present too, return the text without the old lines (`split_inclusive('\n')` keeps each line's own ending, `\n`, `\r\n`, or none at end of file). If only the new line is present, return `None` as before.
- `tests/cli.rs:2620-2648` (`agent_instruction_line_states_preserve_outside_bytes`): the `ag-both*` cases now expect the old lines removed. Five cases, each for LF and CRLF: old line before the new line; old line after it; old lines before and after; two old lines; old line at end of file without newline.
- `README.md:526-529`: `init` removes each older line with its line ending when the file also has the current line.
- `SPEC.md:352-355` and `SPEC.md:363-367`: "a file that already has the line and no older line stays byte-for-byte"; new rule for a file with both lines, with the line endings named.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: new line + old line before it, LF and CRLF | `tests/cli.rs:2621-2624` (`ag-both0`), `init_writes` asserts exact bytes at `tests/cli.rs:2644`; `cargo test --locked` passed |
| D1: new line + old line after it | `tests/cli.rs:2625-2628` (`ag-both1`) |
| D1: old lines before and after the new line | `tests/cli.rs:2629-2632` (`ag-both2`) |
| D1: two old lines | `tests/cli.rs:2633-2636` (`ag-both3`) |
| D1: old line at end of file without newline | `tests/cli.rs:2637` (`ag-both4`): `{pre}{line}{nl}{old}` gives `{pre}{line}{nl}` |
| D1: `check` clean before and after | `tests/cli.rs:2643` and `:2645` (`check_unchanged(&d, 0)` also asserts `AGENTS.md` and `.blt` bytes unchanged by `check`) |
| D1: second `init` changes nothing | `tests/cli.rs:2646` |
| D1: file with only the new line stays byte-for-byte | `tests/cli.rs:2589-2598` (`ag-cur*`, `init_writes(&d, file)`) |
| D1: file with only old lines replaced in place | `tests/cli.rs:2600-2618` (`ag-old*`), unchanged from round 01 |
| D1: README and SPEC state the rule | `README.md:526-529`, `SPEC.md:363-367`; read with `grep -n "removes each older" README.md SPEC.md` |
| Contract "Done when" 1-4 | unchanged from round 01; see `.blt/docs/8e6ffc/review/round-01/handoff.md`; tests still pass (`agent_instruction_line_states_preserve_outside_bytes`, `docs_state_agents_line_and_hook_memory` at `tests/cli.rs:2652`) |
| Gates | see Checks run |

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: all passed (159 + 11 tests, 0 failed).

## Disputed

None.

## Unrelated problems recorded

None new. B53 (proposed in round 01) is still open.

Worktree: /config/workspace/Billet-b52
Branch: b52
Fingerprint: HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 1b55a834d271 untracked e69de29bb2d1

# Decision: B52, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Tests for exact matching of the old and current line

- Change: add tests only; product code stays as it is. The tests use a line that is the old line or the current line with more text after it (for example `OLD extra`, `NEW extra`), for `\n` and `\r\n`, and assert exact bytes:
  - the current line and `OLD extra` in the file: `check` clean; `init` changes nothing (`OLD extra` is not removed);
  - `OLD extra` with no current line: `check` reports the line missing; `init` appends the current line and keeps `OLD extra` as it is (not replaced);
  - `NEW extra` with no other line: `check` reports the line missing; `init` appends the current line.
- Where: `tests/cli.rs` (`agent_instruction_line_states_preserve_outside_bytes`). Code under test: `src/instructions.rs:36` (`has`), `:51` (removal filter), `:60` (replacement).
- Done when: each of these mutants, run alone with `cargo test --locked -q --test cli agent_instruction_line_states`, fails the tests: M7 removal filter `!line.starts_with(OLD_LINE)`; M10 `has` uses `line.starts_with(wanted)`; M11 replacement uses `line.starts_with(OLD_LINE)`. The handoff names the test line that catches each one. `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

- lead-1: the person chose "add tests in B52" over accepting without tests or a separate issue.
- Contract points changed: none.

## Sources

- `.blt/docs/8e6ffc/review/round-03/audit-lead.md` (the only report; no other auditors ran).
- `.blt/docs/8e6ffc/review/round-03/handoff.md`.
- `.blt/docs/8e6ffc/review/round-02/decision.md` (D1 checked: done).

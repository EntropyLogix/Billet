# Decision: B52, round 02

## Verdict

changes needed

## Changes

### D1 (P3) One rule for the old line in `check`, replacement and removal

- Change: `check`, the replacement path and the removal path of `update` use the same rule to say a line is the old line (or the current line). Today `has` matches `OLD\r\r\n` (via `str::lines()` and then `bare`), but the `split_inclusive('\n')` paths do not, so `init` writes the file back unchanged. After the change, for a line that `check` counts as the old line, `init` replaces it in place (no current line in the file) or removes it with its whole line ending (current line in the file), and changes no other bytes. Keep the SPEC rule "a trailing `\r` is ignored" true for all three paths. No change to the contract text.
- Where: `src/instructions.rs:30` (`bare`), `:35` (`has`), `:43` (`update`); `tests/cli.rs` (`agent_instruction_line_states_preserve_outside_bytes`); SPEC:349-367 and README:526-529 only if their text no longer matches the code.
- Done when: tests with exact bytes: `OLD\r\r\n` alone gives the current line in place of `OLD` with the rest of the line ending kept; `NEW\nOLD\r\r\n` gives `NEW\n`; `check` is clean before and after; a second `init` changes nothing; all existing `ag-*` cases still pass; `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

- lead-1: the person chose "fix in B52" over accepting without a fix or a separate issue.
- Contract points changed: none.

## Sources

- `.blt/docs/8e6ffc/review/round-02/audit-lead.md` (the only report; no other auditors ran).
- `.blt/docs/8e6ffc/review/round-02/handoff.md`.
- `.blt/docs/8e6ffc/review/round-01/decision.md` (D1 checked: done).

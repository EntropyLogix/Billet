# Decision: B52, round 01

## Verdict

changes needed

## Changes

### D1 (P2) `init` removes the old line when the new line is present

- Change: when `AGENTS.md` has the new line and one or more old lines, `blt init` removes each old line together with its own line ending (`\n`, `\r\n`, or none at end of file) and changes no other bytes. A file with only the new line stays byte-for-byte. A file with only old lines is still replaced in place, as now. `check` stays as now (both lines are accepted).
- Where: `src/instructions.rs` (`update`); `tests/cli.rs` (`agent_instruction_line_states_preserve_outside_bytes`: the `ag-both*` cases now expect the old lines removed, not the file unchanged); README:518-528 and SPEC:356-364 (say what `init` does when both lines are present).
- Done when: for LF and CRLF, tests with the new line plus one old line before it, one after it, two old lines, and an old line at end of file without newline give exact bytes with only the old lines and their line endings removed; `check` is clean before and after; a file with only the new line stays byte-for-byte after `init`; README and SPEC state the rule; `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Workflow text still says "Run `blt start`." (handoff, B53) | Outside B52; already proposed as B53. |

## Decided by the person

- lead-1: the person chose "`init` removes the old line" over keeping both lines.
- Contract points changed, with the person's approval: "Change" point 3 (new sentence about a file with both lines; "a file with only the new line stays byte-for-byte") and a new "Done when" item ("`blt init` removes the old line from a file that also has the new line."). `blt update B52` and a lead note were run.

## Sources

- `.blt/docs/8e6ffc/review/round-01/audit-lead.md` (the only report; no other auditors ran).
- `.blt/docs/8e6ffc/review/round-01/handoff.md`.

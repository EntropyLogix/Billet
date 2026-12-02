# Decision: B55, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Document the `Registry:` line in the MCP instructions (lead-1)

- Change: keep the code as it is. In SPEC.md and README.md, say that the `initialize` instructions are the full `blt start` text, so they carry the `Registry:` line when `blt start` prints it (with `BLT_DIR` or in a linked worktree), before the MCP paragraph.
- Where: SPEC.md MCP section (about line 482, "the workflow, then the project memory"); SPEC.md `Registry:` lists (about lines 32-34 for `BLT_DIR` and 50-52 for linked worktrees): add MCP `initialize` instructions; README.md MCP server section (about lines 247-249).
- Done when: `git diff -- SPEC.md README.md` shows these three places changed; `cargo fmt`, `cargo clippy -D warnings` and the full test suite pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Remove the `Registry:` line from the MCP instructions | The person chose to keep it: it follows "the same form and order as `blt start`". |
| `initialize` takes the registry lock and can recover `.blt/.move` (audit-lead "Not verified") | Same as `blt start`; not a contract point; not reproduced as a problem. |
| Silent fallback to the workflow when discovery fails (audit-lead "Not verified") | Old behavior, outside the contract. |

## Decided by the person

- lead-1: option 1, keep the `Registry:` line and document it in SPEC.md and README.md. No contract point changed.

## Sources

- .blt/docs/05900c/review/round-01/audit-lead.md (the only report of round 01)
- .blt/docs/05900c/review/round-01/handoff.md

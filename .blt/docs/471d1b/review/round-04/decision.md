# Decision: B16, round 04

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

- lead-3 (round 03): B16 is exempt from the linked-worktree rule in AGENTS.md; the work stays in the main checkout, and only the B16 files are committed when integrating.

## Sources

- `blt show B16`
- `.blt/docs/471d1b/review/round-04/handoff.md`
- `.blt/docs/471d1b/review/round-03/decision.md`
- `.blt/docs/471d1b/review/round-04/audit-lead.md`
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`
- Mutants m1a-m4c in a temporary copy of the tree

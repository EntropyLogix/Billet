# Decision: B23, round 10

## Verdict

accepted

## Changes

None. D1 and D2 of the round-09 decision are done: the new tests
`linked_worktree_ignores_submodule_only_in_main_checkout` and
`linked_worktree_ignores_nested_repositories_only_in_main_checkout` kill the
two named mutants, the gates pass (`cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test --all`: 11 + 57
passed), and each contract point has at least one killed mutant (M1–M15 in
`audit-lead.md`).

## Rejected points

| Point | Reason |
| --- | --- |
| Git 2.7 as the stated minimum | Not verifiable here (only Git 2.43); rejected in rounds 06–09. |
| `init`'s `Next:` line names the main checkout's root even when the registry lives in a subdirectory of it | The contract asks for a `Next:` line naming the main checkout; it does. No change. |
| Points rejected in round 09 (registry below a main-only nested repository, `SPEC.md`/`README.md` describing where the walk stops, M24, M23) | Reasons unchanged; see round-09 decision. |

## Decided by the person

- Round 07: linked worktrees of a `git init --separate-git-dir` checkout
  are refused with a message naming the listed Git directory (answer:
  "Odmowa OK"). Still in force.

## Sources

- `.blt/docs/38d843/review/round-10/audit-lead.md`
- `.blt/docs/38d843/review/round-10/handoff.md`
- `.blt/docs/38d843/review/round-09/decision.md`
- `blt show B23`
- `AGENTS.md`

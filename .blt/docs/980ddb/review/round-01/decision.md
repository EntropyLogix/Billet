# Decision: B75, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Name blt-loop as the one that commits at the end of the closer session

- Change: in the status paragraph, change "when a closer session is running, it says that this session commits them when it ends" so it says that blt-loop commits the files when the closer session ends (as `loop/bin/loop:1467` prints). Keep the other facts of the paragraph. Use no word `worktree`, `registry` or `release` in the section. Keep lines at most 73 characters.
- Where: `loop/README.md:46-47` (section `## The loop`). Source: lead-1.
- Done when: the sentence names blt-loop as the one that commits and the closer session as the session that ends; `blt-loop flow` prints the new text; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Step 5 does not say that `--finish` also removes the issue's worktree (`loop/bin/loop:1690-1692`) | The section may not contain `worktree` (`tests/cli.rs:7803-7813`); the person-facing loop leaves this out on purpose. |

## Decided by the person

None. No contract point changed. Reports used: `audit-lead.md` only; no extra auditor reports were in the round. This was a supervised session with no person; the change is a P3 text fix inside the contract.

## Sources

- `.blt/docs/980ddb/review/round-01/audit-lead.md`
- `.blt/docs/980ddb/review/round-01/handoff.md`

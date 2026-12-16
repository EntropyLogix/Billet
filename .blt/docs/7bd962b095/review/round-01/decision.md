# Decision: B149, round 01

## Verdict

changes needed

## Changes

### D1 (P2) lead-1: print `Proposals added:` at the end of `work`

- Change: the supervisor prints `Proposals added:` at the end of the run, after the roles ran, not only in the header at start.
- Where: `src/loop/work.rs:406`; test in `tests/cli.rs` (near `loop_work_lists_proposals_added_by_roles`).
- Done when: a test where a role adds a proposal during the run shows the line with its ID in the end output; gates pass.

### D2 (P2) lead-2: only proposals created after the loop started

- Change: `added()` takes only proposals with `created_at` after the loop started. Older proposals (from people or other loops) are not printed and not committed. No contract change.
- Where: `src/loop/proposals.rs:79`; tests in `tests/cli.rs`.
- Done when: a test with an older uncommitted proposal and a new one: only the new one is printed and committed; gates pass.

### D3 (P3) lead-4: rebase on main

- Change: rebase the branch on current `main`, solve conflicts (`close.rs` has `blt-loop accept` changes), run the gates again.
- Where: branch `b149-list-and-commit-the-proposals-that-a-loop-added`.
- Done when: `git log HEAD..main` is empty; `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` pass.

### D4 (P3) lead-5: undo the `session_report` change

- Change: restore the old one-line trimmed result in `session_report`, unless the handoff gives a need from the contract.
- Where: `src/loop/session.rs` `session_report`, `src/loop/session/worker.rs`.
- Done when: the diff has no unexplained change in `session_report`; the closer session test passes.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 | Rare case (proposal approved before close has status `open`). The person decided to keep as is. |

## Decided by the person

- Rework for lead-1, lead-2, lead-4, lead-5; keep lead-3 as is.
- No contract point is changed.

## Sources

- `.blt/docs/7bd962b095/review/round-01/audit-lead.md`
- `.blt/docs/7bd962b095/review/round-01/handoff.md`

# Decision: B136, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Accept a proven chain of receive rebases

- Change: Prove a candidate using the changes from each `receive` step.
  Do not require the old commits to rebase in one step to the final base.
  Still refuse tips that cannot be proved, and lease the exact checked tip.
- Where: `loop/bin/loop:7961-8004`. Accepts `lead-1`.
- Done when: A test uses two real `receive` pushes. Upstream renames
  a file first, then rewrites most of it. The fork syncs after each push
  without sending again between them. `contribute` updates the same PR,
  keeps the contributor's edit in the renamed file, and does not move
  upstream. Keep the unknown-tip and changed-lease tests passing.

### D2 (P2) Test a second path in a Renumber commit

- Change: Keep the extra-note test. Add a test that changes a second
  path in the first `Renumber` of two while leaving the issue file intact.
- Where: `tests/cli.rs:26070-26119`. Accepts `lead-2`.
- Done when: The test checks refusal with no push or PR edit. It fails
  in a copy when the check at `loop/bin/loop:8084` is removed.

### D3 (P2) Test retry after two empty closes

- Change: Add a case where both closes have no code and `blt close`
  fails once after cleanup on the second close.
- Where: `tests/cli.rs:25930-26004`. Accepts `lead-3`.
- Done when: The second attempt succeeds. There are exactly two
  `code commits: none` notes after the failed close and after the retry.
  The test fails in a copy when `cc_prior` is set to empty.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings need a change. |

## Decided by the person

No new decision. The contract and scope stay the same.

## Sources

- `blt show B136`
- `handoff.md`, round 03
- `decision.md`, round 02
- `audit-lead.md`, round 03 (`lead-1`, `lead-2`, `lead-3`)
- `blt-loop status B136`: only the lead report in round 03

# Decision: B151, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Accept the clean rebases that are still refused (lead-1)

- Change: the check that the commits are the accepted change gives "same" for the two cases of lead-1 (case A: the 3-way apply has a conflict where `git rebase` has none; case B: the apply finds repeated context at another offset). It may not depend on how git draws or places a diff with context. A different change still refuses.
- Where: `loop/bin/loop` `moved_tree`, `same_change` (lines 1497-1521); `tests/cli.rs`
- Done when: one closer test for case A and one for case B (files in `audit-lead.md`, lead-1): `git rebase main` is clean and `blt-loop close` reports "the accepted change of round 01, committed by the closer"; both tests fail with `loop/bin/loop` of round 01.

### D2 (P2) Test the forward check (lead-2)

- Change: a test where a wrong change is refused only by the forward check (for example one line changed after the rebase, as in lead-2).
- Where: `tests/cli.rs`
- Done when: the test fails when `same_change` keeps only the back check (mutant M2 of lead-2), and passes with the full code.

### D3 (P3) Test that `.blt` is left out of the trees (lead-3)

- Change: a test where the `Change:` hash differs, `.blt` changes between the handoff and the close, and the closer accepts the rebase.
- Where: `tests/cli.rs`
- Done when: the test fails when the `git rm ... '**/.blt'` step of `code_tree` is removed (mutant M5 of lead-3).

## Rejected points

| Point | Reason |
| --- | --- |
| Main checkout mode stores no `Change tree:` (`loop/bin/loop:1837`) | Not reproduced: no case shown where the closer's commit on the main branch is rebased before the closer checks again. Not part of this round. |
| The `Change:` hash does not see the place of an added line | Old behavior, not made by this change; the contract keeps "a different change still refuses, as now". Out of scope of B151. |

## Decided by the person

No contract or scope point needs a decision: D1-D3 are in the contract as it is. The contract is not changed.

## Sources

- `.blt/docs/8b19495caf/review/round-01/audit-lead.md` (lead, finished). No other auditor reports in this round.
- lead-1: D1. lead-2: D2. lead-3: D3.

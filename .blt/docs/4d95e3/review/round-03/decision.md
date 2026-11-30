# Decision: B30, round 03

## Verdict

accepted

All three items of the round-02 decision are done, the README gates pass
(also on 1.89), and the mutants R8, R10, R11, R13, R18 and R19 are killed.
The only new point (lead-1) is rejected by the person. No changes for the
developer.

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (mutants R15, R16, R17: a sentence about one issue per step added outside the compared passages) | The person's decision: adding a sentence outside a compared passage is a class of mutants that no finite set of tests closes; comparing whole texts is a golden-text test with no behavioral value, and B32 rewrites the `blt start` workflow anyway. The large-work rule is compared as whole text where it is stated; the refused-word lists guard the rest. |

## Decided by the person

- Round 03: accept B30; lead-1 rejected with the reason above.
- Integration (decided in round 02, still in force). After B30 is
  accepted, and only while no other session writes to the registry:
  1. rebase the branch onto `main` (`git rebase main`, then
     `git merge --ff-only`);
  2. remove the `parent` line from every issue file of the main
     registry (`.blt/open/*.md` and `.blt/closed/*.md` in
     `/config/workspace/Billet`): the old `blt` adds the line to every
     issue it writes until the new one is installed;
  3. run `blt check` with the new binary on the main registry: it must
     say the registry is clean;
  4. install the new `blt` at once;
  5. commit `.blt` on `main`.
- The B30 branch does not commit `.blt`.

## Sources

- `.blt/docs/4d95e3/review/round-03/audit-lead.md` (lead-1; mutants R8 to
  R19).
- No other auditor reports in this round.
- The person's answer in the lead's session for round 03 (above).

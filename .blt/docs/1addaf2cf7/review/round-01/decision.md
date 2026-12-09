# Decision: B116, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Prove the passed tip was merged by fast-forward

- Change: In `--finish-conflict`, require the passed tip on the
  target branch's first-parent history before reporting it as merged.
  Do not write a report or do any finish step when it is only on the
  side of a merge. Keep retry after a valid fast-forward.
- Where: `loop/bin/loop:2436-2447`, `tests/cli.rs`.
- Done when: A test saves a pass, moves main, merges the tip with a
  different fix in a merge commit, and sees `git merge --ff-only`
  report `Already up to date`. Conflict finish must refuse, keep the
  issue in review, keep the worktree and branch, and leave no report.
  The fast-forward and retry tests still pass.

### D2 (P2) Let the closer handle more than one conflict

- Change: Tell the closer how to go on when `git rebase --continue`
  stops at another conflict. It must stop before a fix not covered by
  the person's yes in the session. With yes, it can fix that conflict
  in the same rebase. Keep gate checks after the end of the rebase.
  For an active rebase, give the rebase state instead of checkout
  advice. After an abort that restores the accepted tip, do not use
  the old approval to proceed or block a fresh approved try.
- Where: `loop/roles/closer-branch.md:29-39`,
  `loop/roles/closer.md:24-34`, `loop/bin/loop:2612-2614,2657-2667`,
  `tests/cli.rs`.
- Done when: A test with two conflicting commits reaches both stops,
  refuses a gate check during rebase, and finishes after both fixes
  and a new gate pass. A test shows that an abort restores the accepted
  tip and cannot reuse the old approval, but allows a fresh approved
  try. The no-yes test still passes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No contract change was asked for or made in this audit.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`; `lead-2` accepted as `D2`.
- `handoff.md` and B116 contract. No other audit reports in this round.

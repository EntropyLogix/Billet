# Decision: B112, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep the checked worktree state in main mode

- Change: Accept `lead-1`. When main mode saves a pass, keep the checked code state outside `.blt`, not just HEAD. Before finish closes the issue, require a fresh pass if that code state no longer matches. Leave other sessions' files out of the closer commit. Committing the accepted patch or changing only `.blt` must not, by itself, make the gates due.
- Where: `loop/bin/loop:1537-1555,1836-1854,2037-2042` and main closer tests in `tests/cli.rs`.
- Done when: Start from a committed accepted patch and a late code commit. Change a tracked file outside the patch so a gate passes, then save the pass. Change that file again without moving HEAD so the same gate fails. Finish must stop and keep HEAD and the issue unchanged. A new passing gate run for the current code must let finish close. The late code and registry tests still pass.

### D2 (P1) Let finish pass the accepted commit and a later registry commit

- Change: Accept `lead-2`. Do not count the closer's own accepted commit as new code when later `.blt` commits are part of the range that proves the patch is on `main`. Still check every other new commit for code changes. Keep the commit list.
- Where: `loop/bin/loop:1476-1487,1547-1555` and main closer tests in `tests/cli.rs`.
- Done when: Start the main closer with an uncommitted accepted patch and valid gates, commit the patch, and add a commit that changes only `.blt`. The original finish command must close without a new pass. Repeat with a new pass saved before committing the patch. A commit outside `.blt` after the patch must still stop finish and be named in the refusal.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings were accepted. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay the same.

## Sources

`blt show B112`, round 04 `handoff.md` and `audit-lead.md`, and round 03 `decision.md`. No other auditor reports.

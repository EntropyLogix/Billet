# Decision: B179, round 01

## Verdict

changes needed

## Changes

### D1 (P3) A failed commit leaves the notes staged and gives no reason

- Change: when `git add` or `git commit` fails in the notes commit, leave the index as it was before the command, and print Git's reason after `Not committed:` (not only `git commit failed`).
- Where: `src/loop/navigate/commit.rs`, `run` (lead-1).
- Done when: a test with a pre-commit hook that exits 1 shows `Not committed:` with the reason from Git, and `git status` shows the notes not staged and other staged files unchanged; a later `navigate commit` (hook removed) commits the notes.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

The navigator, leading the loop for the person (Adam, asleep), agreed to rework with D1. No contract point changes.

## Sources

`.blt/docs/5a2f727838/review/round-01/audit-lead.md`

# Decision: B135, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep worktrees that are not old report workspaces

- Change: Accept `lead-1`. Remove only report workspaces kept by
  `receive` for the same PR. A matching name and Git repository do
  not show that a worktree holds old reports.
- Where: `loop/bin/loop:5582-5594,6276-6279`.
- Done when: A test runs receive for a closed PR with both a real old
  report and a linked worktree with a matching name and an untracked
  file. The closed PR is refused. Its old report is gone. The other
  worktree, its file and the reports of other PRs stay.

### D2 (P2) Make the commands work for an open issue

- Change: Accept `lead-2`. Keep the reopen step for a closed issue.
  If the issue is already open after sync, the commands must go on
  to the notes without any edit by the author. Keep the issue key
  so all steps still use the same issue after a number change.
- Where: `loop/bin/loop:5659-5663`.
- Done when: A local PR changes an open issue. After sync, the
  author runs the printed registry commands as a list, with no
  edits. They add each finding to that issue without an error.
  The closed-issue test still reopens the right issue.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings were reproduced in local PR tests. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description, round 02 `handoff.md`, and round 01 `decision.md`.
- Round 02 `audit-lead.md`: `lead-1` and `lead-2`. No other auditor
  reports were present.

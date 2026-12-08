# Decision: B134, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Stop for a local revert

- Change: Check for a local revert at the same points as a local
  merge and cherry-pick. Before the remote merge, stop and say to
  finish or stop the revert before retrying. After the remote merge,
  keep `Verdict: merged` and say to finish or stop the revert before
  pulling.
- Where: `receive_check_main_operation` in `loop/bin/loop`;
  `tests/cli.rs`.
- Done when: A test leaves a revert in progress with only another
  issue's file staged. Receive does not call the mock merge. Both
  tips, `REVERT_HEAD` and the staged bytes stay. When the mock
  merge starts the revert, only the remote tip moves. Check both
  `Next:` lines.

### D2 (P2) Check all forms of a new local issue

- Change: Check new open and closed issue files marked with
  `git add -N`. For a staged addition, check the staged bytes as
  well as the worktree file. Use the same rule before taking the
  PR and before moving local `main`.
- Where: `receive_check_main_changes` in `loop/bin/loop`;
  `tests/cli.rs`.
- Done when: A bad new file marked with `git add -N` stops receive.
  A new file with valid worktree bytes and bad staged bytes also
  stops. Check that neither changes the local tip or the local
  bytes, and that the early cases do not call the mock merge.
  Repeat a bad addition during the mock merge; only the remote tip
  moves. A valid new staged issue of another key stays staged as
  local `main` moves. Keep the valid untracked case.

## Rejected points

| Point | Reason |
| --- | --- |
| Add number clash checks to B134 | B139 and B126 already cover those cases. |

## Decided by the person

No new decision from the person. No contract point changed. D1 keeps
the rule that other local changes stop receive. D2 checks that a new
local issue is an issue, as required in round 02.

## Sources

- `blt show B134`, `handoff.md` and the round 02 decision.
- `audit-lead.md`: `lead-1` accepted as D1; `lead-2` accepted as D2.
  `blt-loop status B134` listed no other auditor reports in round 03.

# Decision: B136, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Send the first close's code after an upstream rename

- Change: Keep the link to code from the first close when `sync` replays
  it under a new path without a conflict. Send that code and the new
  close's code in order. Keep the check and lease on the PR branch.
- Where: `loop/bin/loop:7777-7803` and its use of the commits that `sync`
  replayed. Accepts `lead-1`.
- Done when: A test sends round 01, renames its file upstream, puts a
  rebased candidate on the fork branch, then syncs, reopens, and closes
  round 02. The same PR has the first change at the new path and the
  second change, without moving upstream. Tests still reject unknown
  tips and stop if the tip moves during the gates.

### D2 (P1) Let the closer retry after the second round is merged

- Change: After the issue branch and worktree are removed, recognize
  the accepted code when it was committed before handoff and main was
  fast-forwarded to that commit. Do not skip the proof of accepted
  code. Do not add a second note for the same close.
- Where: `loop/bin/loop:1525-1547`, `loop/bin/loop:2241-2255`, and
  `loop/bin/loop:2399-2404`. Accepts `lead-2`.
- Done when: A test fails `blt close` once after cleanup in round 02,
  with the audited commit at main HEAD. A retry closes the issue, keeps
  exactly two code notes in order, and leaves the worktree and branch
  removed. Check the same retry for an empty accepted change.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need a change. |

## Decided by the person

No new decision or change to the contract. Keep the steps in both guides
and the rule that only a known tip may be replaced.

## Sources

- `blt show B136`
- `handoff.md`, round 01
- `audit-lead.md`, round 01 (`lead-1`, `lead-2`)
- `blt-loop status B136`: no other auditor reports

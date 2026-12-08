# Decision: B136, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Prove a receive chain without the old reflog entry

- Change: Find the rename base even after its reflog entry is gone and
  many later upstream commits have the same tree. Do not use up the
  proof budget on those repeat trees. Keep the exact final base, the
  exact lease, and the refusal for an unknown tip.
- Where: `loop/bin/loop:8001-8027`, `8050-8057`. Accepts `lead-1`.
- Done when: A test makes two real `receive` pushes (rename, then
  rewrite), expires the upstream reflog after the first sync, and adds
  257 empty upstream commits after the rewrite. `contribute` updates
  the same PR, keeps both edits, and does not move upstream. The
  unknown-tip, extra-path, and changed-lease tests still pass.

### D2 (P3) Explain the new worktree after reopen

- Change: Say that `dev` in worktree mode makes a new worktree from
  current main on the first round after a reopen. Handoffs from before
  the reopen do not set the worktree for the new round.
- Where: `loop/README.md:395-404`. Accepts `lead-2`.
- Done when: The mode guide agrees with the existing reopen test and
  keeps its rules for a path or branch that already exists.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need a change. |

## Decided by the person

No new decision. The contract and scope stay the same.

## Sources

- `blt show B136`
- `handoff.md`, round 04
- `decision.md`, round 03
- `audit-lead.md`, round 04 (`lead-1`, `lead-2`)
- `blt-loop status B136`: only the lead report in round 04

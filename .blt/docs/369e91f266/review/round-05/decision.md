# Decision: B136, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Prove a receive chain past unrelated commits

- Change: Find the rename base when the reflog no longer has it and
  later commits change files outside the issue. Do not treat the
  search limit as proof that the tip is unknown. Keep the proof at the
  exact final base and the lease on the checked tip. Do not allow tips
  that cannot be proved.
- Where: `loop/bin/loop:8007-8009`, `loop/bin/loop:8055-8069`.
  Accepts `lead-1`.
- Done when: Keep the round 05 test with 257 empty commits and add a
  case where those commits each change a file outside the issue. Both
  cases use two real `receive` pushes and expire the first base's
  reflog entry. Both update PR 7 and keep both edits without moving
  upstream. The unknown-tip, extra-note, extra-path, and lease tests
  still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The only finding needs a change. |

## Decided by the person

No new decision. The contract and scope stay the same.

## Sources

- `blt show B136`
- `handoff.md`, round 05
- `decision.md`, round 04
- `audit-lead.md`, round 05 (`lead-1`)
- `blt-loop status B136`: only the lead report in round 05

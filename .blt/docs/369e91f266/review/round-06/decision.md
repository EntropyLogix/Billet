# Decision: B136, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Prove the receive chain past edits to the renamed file

- Change: Find the rename base even when later commits touch the
  renamed path and its reflog entry is gone. Keep the replay proof at
  the exact final base and the lease on the checked tip. A limit hit
  still stops without a push and is not proof of a mismatch.
- Where: `loop/bin/loop:8018-8020`, `8067-8092`. Accepts `lead-1`.
- Done when: Add a case based on the lead-1 probe: two real `receive`
  pushes, no first reflog entry, and 257 later edits to `moved.txt`
  that leave the file as it was just after the rewrite. `contribute`
  updates PR 7 and keeps both edits without moving upstream. Keep the
  empty-commit, unrelated-file, unknown-tip, and lease tests passing.

### D2 (P2) Test the final comparison on a changed commit message

- Change: Test an unknown tip on the right base with the right trees
  and commit count, but a changed commit message.
- Where: `tests/cli.rs:26011-26181`, `loop/bin/loop:8030-8032`.
  Accepts `lead-2`.
- Done when: After one real `receive` push without a renumber, amend
  only its last commit message. `contribute` stops without a push or
  PR edit. Restore the valid tip and check that it is accepted. The
  refusal test fails in a copy without the final log comparison.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need a change. |

## Decided by the person

No new decision. No change to the contract or scope.

## Sources

- `blt show B136`
- `handoff.md`, round 06
- `decision.md`, round 05
- `audit-lead.md`, round 06 (`lead-1`, `lead-2`)
- `blt-loop status B136`: only the lead report in round 06

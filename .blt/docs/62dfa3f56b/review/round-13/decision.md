# Decision: B159, round 13

## Verdict

changes needed

## Changes

### D1 (P1) Keep files that took the place of notes

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/edits.rs`, `src/loop/navigate.rs` and
  `src/loop/navigate/batch.rs`, files that `remove` rewrites.
- Change: Before a `remove` write replaces a file it read, check that
  it is still the file that was read. If not, refuse and undo the batch's
  changes. Keep the same rule for deletes and for paths that were absent.
- Done when: Pause each of `remove decision`, `remove thread` and
  `remove topic` after reading the file to be rewritten. Move that file
  out and put a different file at the same path. Check exit 2, no success
  text, and the whole tree as it was at resume. Check a topic file, an
  open thread file and an existing history file. Include a replacement
  with the same bytes. Keep the existing removal and recovery tests.

### D2 (P1) Keep first 1.5.x edits working without no-replace rename

- Finding: `lead-2` accepted.
- Where: `src/loop/navigate/batch.rs`, new file write and recovery.
- Change: A store that supports normal file creation, rename and delete
  must not need hard links or no-replace rename for these edits. Keep
  new files safe from replacing a late file. On failure or restart, undo
  only the changes the batch made. Keep old journal recovery working.
- Done when: Refuse both hard links and no-replace rename in the test
  shim, but leave ordinary file calls working. In fresh 1.5.x cases,
  `decide`, `pause` and `remove thread` succeed and keep old IDs, text and
  dates. Check a late file at each new path, a late failure after history
  is published, and a stopped write on this path. Check the whole tree,
  no leftover files and no success text for failed or stopped writes.
  Keep the round 11 and round 12 checks and the README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 08 D1-D5 | The contract removed the Git file reader. |
| Round 09 `lead-1`, `lead-2` | Shared lookup faults stay with B168. |
| Other races with writers that do not use the notes lock | Outside the contract. D1 checks the identity of the file that is replaced, not other races. |

## Decided by the person

No new decision or contract change. Both changes enforce the current
contract.

Added later by the person (navigator, 2026-12-16): D1 is rejected. The
contract checks identity only for a file that `remove` deletes and for a
path that was absent when read. A file that another program swaps in
without the notes lock while `remove` rewrites it is one of the "other
races" that the contract puts out of scope. Do only D2. For D2, make a
new file at its final path with create-new (fails if the path exists),
write and sync it there, and record in the journal that the batch made it;
do not need hard links or a no-replace rename.

## Sources

- Round 13 `audit-lead.md`: only report, `lead-1` and `lead-2`.
- B159, `design.md`, `architecture.md`, round 13 `handoff.md` and
  round 12 `decision.md`.

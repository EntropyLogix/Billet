# Decision: B159, round 11

## Verdict

changes needed

## Changes

### D1 (P1) Keep files that appear after a new write is planned

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/batch.rs`, new write, undo and recovery;
  new `history.md` and `.state.json` writes made by `remove`.
- Change: Keep the rule that a write to a path absent at read time
  must not replace a file there. Enforce it when the batch puts the
  new file at its final path. On failure or restart, undo only the
  batch's changes; leave a file it did not put there. Keep old
  journal recovery working.
- Done when: With a 1.5.x chapter, pause after planning a new
  `history.md`, add foreign bytes there, and resume. Check exit 2,
  no success text, the same foreign bytes and the same other files.
  Force a write failure and stop the process in separate runs; the
  foreign file must stay after undo or recovery. Also check a late
  file at a new `.state.json` path. Keep the round 10 D1 and D2
  checks and the README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 08 D1-D5 | The contract removed the Git file reader. |
| Round 09 `lead-1`, `lead-2` | The person put shared lookup faults in B168. Do not change `issue::locate` in B159. |
| Other races with writers that do not use the notes lock | The round 10 scope limits this work to the stated read and write rules. D1 is within those rules. |

## Decided by the person

No new decision or contract change. Keep the prior scope; D1 enforces
the existing rule on paths that were absent at read time.

## Sources

- Round 11 `audit-lead.md`: only report, `lead-1`.
- B159, `design.md`, `architecture.md`, round 11 `handoff.md` and
  round 10 `decision.md`.

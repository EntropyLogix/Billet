# Decision: B159, round 12

## Verdict

changes needed

## Changes

### D1 (P1) Keep new note writes working without hard links

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/batch.rs`, new file write and recovery.
- Change: Do not require hard links to put a new `.state.json` or
  `history.md` in place. Keep the round 11 rule: if a path was absent
  when read, do not replace a late file. On failure or restart, undo
  only the batch's changes. Keep recovery for old journals.
- Done when: With hard links refused and other file calls working,
  read a 1.5.x store, then show that the first `decide`, `pause` and
  a `remove thread` that creates history succeed in fresh cases. Check
  the old notes and IDs and the new files. Test a late file, a late
  error and restart on this path too. Keep the round 11 and README
  checks.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 08 D1-D5 | The contract removed the Git file reader. |
| Round 09 `lead-1`, `lead-2` | Shared lookup faults stay with B168. |
| Other races with writers that do not use the notes lock | Outside the existing contract. |

## Decided by the person

No new decision or contract change. D1 keeps 1.5.x edits working
without giving up the rule for paths that were absent when read.

## Sources

- Round 12 `audit-lead.md`: only report, `lead-1`.
- B159, `design.md`, `architecture.md`, round 12 `handoff.md` and
  round 11 `decision.md`.

# Decision: B159, round 15

## Verdict

changes needed

## Changes

### D1 (P1) Keep late foreign files if rollback stops or fails

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/batch.rs`, rollback and recovery of sealed
  new-file writes; `tests/cli.rs`, interrupted rollback and recovery
  checks.
- Change: Do not delete a new target's stage file while an active journal
  still lets a later recovery run treat a missing stage file as proof
  that the batch created the target. Keep the round 14 D1 rules: a stop
  after creating a new file removes it, a stop before creation keeps
  late foreign files, old journals recover, and fresh 1.5.x edits need
  neither hard links nor no-replace rename.
- Done when: On fresh 1.5.x notes, run `remove thread zed.T10` with links
  and no-replace rename refused, place a late foreign file (test both
  non-empty and empty) at `history.md` and in separate runs at
  `.state.json` before the write-time check, and stop the process right
  after rollback removes that target's stage file and before it removes
  the active journal. Cover both a stop during the failing command's
  rollback and a stop during a recovery read after an earlier stop. Then
  run two reads: recovery must keep the foreign file and the rest of the
  old tree, leave no journal or stage files, and not wedge if a foreign
  directory sits at a new target path. Keep all round 14 D1, old journal
  and README checks.

### D2 (P2) Test recovery of a staged journal with a foreign file

- Finding: `lead-2` accepted.
- Where: `tests/cli.rs`, stop tests around new note files.
- Change: Add a test that stops a batch while the active journal is in the
  `"staged"` phase (before stage creation for a new target, or before
  sealing) with a foreign file at a new target path, so dropping the
  `"staged"` phase breaks the test.
- Done when: A test stops `remove thread zed.T10` on fresh 1.5.x notes
  after the first active-slot rename and before staging creates the
  `.tmp.` file, puts a foreign file at `history.md` (and `.state.json`),
  and checks that two reads keep the foreign file, restore the rest of
  the old tree, and leave no journal or stage files. Mutating the
  initial journal phase from `"staged"` to `"sealed"` fails this test.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 13 D1 | The person rejected changes for a swap of an existing rewrite target by a program that ignores the notes lock. |

## Decided by the person

No new decision or contract change. D1 and D2 enforce the existing
contract rules on foreign files and recovery.

## Sources

- Round 15 `audit-lead.md`: only report, `lead-1` and `lead-2`.
- B159, `design.md`, `architecture.md`, round 15 `handoff.md` and
  round 14 `decision.md`.

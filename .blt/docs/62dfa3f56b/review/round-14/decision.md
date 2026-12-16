# Decision: B159, round 14

## Verdict

changes needed

## Changes

### D1 (P1) Recover a stop during new note file creation

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/batch.rs`, new file creation, the active
  journal and undo; `tests/cli.rs`, interrupted write checks.
- Change: A stop after the batch creates a new note file but before the
  journal records it must not leave that file behind. Undo only files
  the batch made. Keep late foreign files, old journal recovery and
  the round 13 D2 rule: fresh 1.5.x edits need neither hard links nor
  no-replace rename.
- Done when: On fresh 1.5.x notes, stop `remove thread zed.T10` just after
  the final-path create of `history.md` and of `.state.json`, before the
  active journal records that file. Also test a stop before a new
  journal slot takes the place of the active slot. Check no success
  output, then run two reads: both must succeed with the exact old tree
  and no journal or stage files. The same remove must then succeed.
  Also stop before the create with an empty foreign file at each path;
  keep that file and undo only the batch's work. Keep the late failure,
  first legacy edit, old journal and README checks.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 13 D1 | The person rejected changes for a swap of an existing rewrite target by a program that ignores the notes lock. |

## Decided by the person

No new decision or contract change. D1 enforces the existing rule
that a stopped write restores the old files before commit.

## Sources

- Round 14 `audit-lead.md`: only report, `lead-1`.
- B159, `design.md`, `architecture.md`, round 14 `handoff.md` and
  round 13 `decision.md`.

# Decision: B159, round 16

## Verdict

changes needed

## Changes

### D1 (P1) Keep undo pending when a file ID cannot be read

- Finding: `lead-1` accepted.
- Change: A failed ID lookup during sealed rollback must not count
  as a missing or foreign file. Report the recovery error and keep
  the active journal so a later read can finish undo. A missing
  path, non-file, or known foreign ID still needs no deletion.
- Where: `src/loop/navigate/batch.rs`, sealed rollback; `tests/cli.rs`,
  new note file recovery tests.
- Done when: Stop a first 1.5.x `remove thread zed.T10` after it
  publishes a new file but before commit. Force one ID read error on
  that published path in `show chapter general`. The read refuses
  and leaves the active journal. Without the fault, the next two
  reads succeed, the exact old tree is back, and no stage files or
  journal remain. Keep round 15 D1 and D2 and the README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 13 D1 | The person rejected changes for a swap of an existing rewrite target by a program that ignores the notes lock. |

## Decided by the person

No new decision. Keep the contract and scope as they are. D1 enforces
Done when 7.

## Sources

- Round 16 `audit-lead.md`: only report, one finding.
- B159, `design.md`, `architecture.md`, round 16 `handoff.md`, and
  rounds 14 and 15 `decision.md`.

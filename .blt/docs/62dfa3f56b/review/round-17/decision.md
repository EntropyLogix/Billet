# Decision: B159, round 17

## Verdict

accepted

## Changes

None. Round 16 D1 is done: the new test keeps the active journal on an
ID read error, then restores the old tree on retry. Both mutants failed
the test. Round 15 D1 and D2 and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead report has no findings. |

## Decided by the person

No new decision. Keep the contract and scope as they are, including the
limit on writes by programs that ignore the notes lock.

## Sources

- Round 17 `audit-lead.md`: only report, no findings.
- B159, `design.md`, `architecture.md`, round 17 `handoff.md`, and
  rounds 15 and 16 `decision.md`.

# Decision: B102, round 03

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| Own tests for the refusals at `loop/bin/loop:6100` and `:6127` (audit-lead "Not verified") | Not required: the contract asks for tests of the two named refusals only; the shared `refuse_next` path is tested (the lead's mutant failed 6 tests). |

## Decided by the person

Nothing. No contract point is changed.

## Sources

- .blt/docs/42192b/review/round-03/audit-lead.md (no findings)
- No extra auditor reports.

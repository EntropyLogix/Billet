# Decision: B244, round 01

## Verdict

accepted

## Changes

None needed. Keep the fixed clock on each test poll and do not poll for a close event already read. The base and fixed probes show both causes and both paths. The lock and wait row mutants still fail the test. No product code change is needed.

## Rejected points

None.

## Decided by the person

No contract or scope change.

## Sources

- `audit-lead.md` (no findings; the only audit report).
- `handoff.md` and the B244 contract.

# Decision: B181, round 01

## Verdict

accepted

## Changes

None.

## Rejected points

- lead-1 (P3): the test does not fail without `add_session` on Linux. It is not a defect of the fix; the case is only reproducible on macOS, where the 5 of 5 runs pass. No change.

## Contract

No contract point changed. Open after merge: confirm CI on all three systems (Done when 1).

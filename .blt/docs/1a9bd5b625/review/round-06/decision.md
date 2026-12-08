# Decision: B131, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Read one loop file object before setting the wait

- Change: Reject an empty or blank file, or a file with more than one
  JSON value. A valid empty object and a missing file still use 1800.
- Where: `loop/bin/loop:3476-3497,6132-6133,6233` (lead-1).
- Done when: With green CI for the current head, tests show that a
  zero-byte file, a blank file and two objects stop with a loop file
  error before the CI wait. Neither a CI timeout nor a shell error is
  shown. The checks for 1800 and the set wait still pass.

### D2 (P3) Keep the receive verdict on a loop file error

- Change: Show the loop file error, `Verdict: not merged`, and `Next:`.
- Where: `loop/bin/loop:3585-3588,6132-6133` (lead-2).
- Done when: A test with `receive.ci_wait_seconds` set to 0 checks
  these three parts of the result.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings need a change. |

## Decided by the person

No new decision. Keep the contract and scope as they are. The retry
change in round 05 D1 is done.

## Sources

- B131 contract, round 06 `handoff.md`, and round 05 `decision.md`.
- Round 06 `audit-lead.md` (lead-1, lead-2).
- `blt-loop status B131` showed no other auditor reports for round 06.

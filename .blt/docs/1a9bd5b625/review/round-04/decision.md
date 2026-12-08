# Decision: B131, round 04

## Verdict

changes needed

## Changes

### D1 (P2) Keep the audit-only flag in retry steps

- Change: Keep `--audit-only` in `Next:` when it tells the person to
  retry the audit. Leave the separate take command after acceptance.
- Where: `loop/bin/loop:4687-4688,4763-4767,6202-6206` (lead-1).
- Done when: A lead refusal and a stop before audit both tell the
  person to retry with `--audit-only`. An audit-only acceptance
  can still show `receive N` as a separate step to take the PR.

### D2 (P2) Show a matched acceptance before a CI stop

- Change: Match and show the local acceptance once the candidate
  and contract are known, before the early CI check can stop.
  Keep the CI stop and do not start a fresh audit before it.
- Where: `loop/bin/loop:6158-6176,6204-6220` (lead-2).
- Done when: After an audit-only acceptance, repeat on the same
  SHAs with no CI run or with failed CI. The output has
  `Audit: accepted in an earlier run (DATE)` once, still stops
  for CI, and starts no new audit.

### D3 (P3) Use test data to set the renumber time

- Change: Remove the fixed sleep. Set two known renumber times in
  the test data so a rebuilt renumber is not the accepted one.
- Where: `tests/cli.rs:28511`, `TESTING.md:77-78,98` (lead-3).
- Done when: Both renumber reuse cases pass without a fixed sleep
  and still fail if receive rebuilds the accepted renumber.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three lead findings need changes. |

## Decided by the person

No new decision. Keep all contract points and scope as they are.

## Sources

- B131 contract, round 04 `handoff.md`, and the round 03 decision.
- Round 04 `audit-lead.md` (lead-1 through lead-3).
- `blt-loop status B131` showed no other auditor reports.

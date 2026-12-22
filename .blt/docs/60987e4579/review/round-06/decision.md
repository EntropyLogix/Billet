# Decision: B248, round 06

## Verdict

accepted

## Changes

None. Round 05 D1 and D2 are done (see `audit-lead.md`, Previous
decision). Gates pass. No fault in normal use breaks the contract.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-1`: no test for a zero or negative PID | The code is right (`src/hold.rs:24-26`); only a test is missing. The tool never writes such a PID, so this is a rare case. Navigator note 2026-12-21 18:57:10: rarer cases are proposals. Add to B252: a test with `pid` `0` and `-1`. |
| `lead-2`: no test for answer and stop when the report stays busy | The code refuses with a `Next:` line; only a test is missing. A report busy for 30 s needs a stuck command, so this is a rare case. Same navigator note. Add to B252: a short test time limit and tests for answer and stop. |
| `lead-3`: stop does not act on a live start before PID | Not a contract break (the contract only limits when stop records `stopped`). It is the B252 case "a stop before a PID in a manual start"; add that the same happens in an engine run. |
| Driver reads parts without the report lock (Not verified) | Not reproduced. No finding. |

## Decided by the person

No new decision or contract text. The navigator note of 2026-12-21
18:57:10 (navigator stands in for Adam) gives the rule used here:
changes needed only for faults in normal use that break the
contract; rarer cases are proposals. No contract point changed.

## Sources

- `audit-lead.md` (lead, round 06): `lead-1`, `lead-2`, `lead-3`
  rejected as proposals for B252. No other auditor report exists for
  this round.
- `handoff.md` round 06 and round 05 `decision.md`: checked against
  the diff, gates, probes and 12 mutants.

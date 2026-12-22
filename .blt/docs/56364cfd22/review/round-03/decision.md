# Decision: B272, round 03

## Verdict

accepted

## Changes

None. D1, D2 and D3 of round 02 are done (see `audit-lead.md`, "Verified claims"). All README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1: a test that `--wake N` waits N minutes (mutant with 50 for every N is not caught) | The code is right by reading (`wait_mode` passes `minutes` to `wake_duration`), and a test with a number is there. Navigator note of 2026-12-22 22:52:50 UTC: changes needed only for a fault in normal use that breaks the contract. Proposal for the navigator: one unit test, `wait_mode` with `Wake::Minutes(7)` gives `after == Some(420 s)`, in a later issue. |
| lead-2: a new run that starts while a wait writes its return prints the same steps again | Rare system case (a new run must start inside the write of a wait; reproduced only with a pipe nobody reads). No step is lost. Same navigator note: P4 or a proposal. Proposal for the navigator: an issue to make the old-end print at a new run take `read.guard` or skip what a wait is printing. |

## Decided by the person

- No contract points changed. The person was not asked: no item changes the contract or the scope. The two rejected points follow the navigator note of 2026-12-22 22:52:50 UTC; the navigator stands in for the person.

## Sources

- Reports used: `audit-lead.md` (lead, finished). No other auditor report in this round.
- `lead-1`: rejected as a change, proposal (see above).
- `lead-2`: rejected as a change, proposal (see above).

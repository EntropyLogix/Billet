# Decision: B119, round 02

## Verdict

accepted

## Changes

None. Round 01 D1 is done: `blt-loop flow` exits 0 with the same stdout
when stderr is on `/dev/full`. The test at `tests/cli.rs:25325-25333`
and the lead probe both passed.

Keep the contract as written. The warning names the older `blt` on
PATH and gives an install `Next:` line. Tests cover older, equal and
newer versions. All README gates pass.

## Rejected points

None. The lead report had no findings. There were no other reports.

## Decided by the person

No contract change. No choice needed.

## Sources

- `blt show B119`
- `handoff.md`
- `audit-lead.md` (the only audit report for round 02)
- `../round-01/decision.md`

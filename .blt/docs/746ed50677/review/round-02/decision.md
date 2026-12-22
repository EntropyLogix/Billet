# Decision: B255, round 02

## Verdict

accepted

## Changes

None. D1 of round 01 is done: see "Verified claims" in the lead audit.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P1) A killed first `shared DIR` blocks the shared notes when a directory it made is no longer empty | Correct, but older than B255 and not a contract point. Moved to B260 by the person's decision. |
| lead-2 (P3) A killed loop file write leaves `.loop.json.tmp.<pid>` | Correct, but older than B255 and not a contract point. Moved to B260 by the person's decision. |

## Decided by the person

- lead-1 and lead-2 go to one separate proposed issue (B260), not into B255. No contract point changes.

## Sources

- `.blt/docs/746ed50677/review/round-02/audit-lead.md`: lead-1 and lead-2 rejected here and moved to B260. No other auditor reports.

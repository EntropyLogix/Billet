# Decision: B150, round 02

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3): mutants on `loop/bin/loop:2339`, `:2350`, `:2354`, `:2361` pass all closer tests | Not in B150: the gap is in the B116 tests; the handed-over change on these lines is only `/` to `\/` (read of the diff). The person said yes to a proposal: B152, noted on B150. |
| lead-2 (P3): the guard scanner does not see a regex after `=`, `==`, `+` or `return` | Known limit of a line scanner: adding these places gives a false line in shell code (`loop/bin/loop:5674`, probe); the script has no awk regex in these places today. The forms of round-01 D1 are all found. The person said yes: no change. |
| "Done when": 9 tests on macOS CI; CI on main green on three systems | As decided in round 01: kept in the contract; the closer may close after the other points pass; the person checks CI after the push and reopens B150 if it is red. |

## Decided by the person

- lead-1: yes, not in B150; proposal B152 (answer in `.blt/docs/7243f07a47/questions/04-lead.md`).
- lead-2: yes, accepted as a known limit, no change (same answer).
- No contract point changed; the description stays as it is.

## Sources

- Reports used: `audit-lead.md` (the only report of round 02).
- `handoff.md`, round-01 `decision.md`, contract `blt show B150` (Hash 51036689168db0c2).

# Decision: B157, round 08

## Verdict

changes needed

## Changes

### D1 (P2) Add the best-effort line to the README

- Change: add one line in Basic English to the alias text: the name check is best effort, and the person who picks the alias owns any conflict the check cannot see.
- Where: `README.md:160-167`; also `loop/README.md:713-725` if it repeats the refusal list.
- Done when: `grep -n -i "best effort" README.md` finds the line; gates pass.
- Source: lead-1; navigator note 2026-12-16 10:11:55.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead finding is accepted. |

## Decided by the person

No contract point changes. The narrowed contract of 2026-12-16 10:10:56 stands.

## Sources

- `blt show B157` (hash `78bd442e901f2caa`), round 08 handoff and `audit-lead.md`. No other auditor reports.

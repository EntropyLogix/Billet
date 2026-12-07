# Decision: B113, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Never write over files that blt-loop did not make

- Change: accept `lead-1`. `navigator make` and `navigator place DIR` do not write over an existing `index.md` or `open.md` that blt-loop did not make. They refuse with the file path and `Next: blt-loop navigator place DIR`, and do not change the loop file.
- Where: `loop/bin/loop`, `nav_setup`, `nav_make`, `nav_place`.
- Done when: a test with a foreign `index.md` and one with a foreign `open.md`, for both `make` and `place`: exit 2, the files and the loop file unchanged. A set notes directory made by blt-loop still works with `place`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The one finding needs a change. |

## Decided by the person

No contract or scope point in this round.

## Sources

- `.blt/docs/82e110affe/review/round-02/handoff.md`
- `.blt/docs/82e110affe/review/round-01/decision.md`: D1-D7 checked, all done.
- `.blt/docs/82e110affe/review/round-02/audit-lead.md`: `lead-1` accepted as D1. No other auditor reports.

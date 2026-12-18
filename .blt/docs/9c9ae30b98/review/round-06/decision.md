# Decision: B196, round 06

## Verdict

changes needed

## Changes

### D1 (P1, lead-1) Use the recorded file only for the matching Pi supervisor session

- Change: When reading a Pi supervisor's recorded file, check its Pi session header against the recorded ID. If the file has no matching header, use the current search for the recorded ID. Keep counting the file when it matches, and keep the current fallback for missing or unreadable files. Do not require a session header in a Pi role's event log.
- Where: `src/loop/report.rs:938-950`, `src/loop/report/transcript.rs:598-628`, and `tests/cli.rs`.
- Done when: A report test first counts a matching file, then puts a Pi session with another ID and different counts at that path. The report shows the four counts from the search file for the recorded ID, not the replacement file. The missing-file test, Pi role log test, and README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Report 2 had no findings. Its accepted verdict did not cover the path reuse case in lead-1. |

## Decided by the person

Contract points changed: none. Keep the Pi token count point as written. No scope choice is needed; round 05 D1 already calls for the matching supervisor session.

## Sources

- `.blt/docs/9c9ae30b98/review/round-05/decision.md`
- `.blt/docs/9c9ae30b98/review/round-06/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-06/audit-2.md`
- `.blt/docs/9c9ae30b98/review/round-06/audit-lead.md`

# Decision: B196, round 05

## Verdict

changes needed

## Changes

### D1 (P1, lead-1) Report counts from the Pi supervisor's actual session file

- Change: When Pi gives `work` a session ID and file, keep enough information for `report` to read that session's file later. Use it for the matching supervisor session, not for other sessions. Keep the current search when no file was recorded or it is no longer available.
- Where: `src/loop/work.rs:140-170`, `src/loop/report.rs:935`, `src/loop/report/transcript.rs:80-92,607-610`, `tests/cli.rs`.
- Done when: A test starts a run with a Pi session file outside the directories from settings and the environment, then reports from a shell without `PI_SESSION_FILE` or `PI_CODING_AGENT_SESSION_DIR`. It shows the four supervisor counts from that file. The existing session directory tests and the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Report 2 had no findings. |

## Decided by the person

Contract points changed: none. The change is within the existing Pi token count point. The round 04 changes passed; no scope decision is needed.

## Sources

- `.blt/docs/9c9ae30b98/review/round-04/decision.md`
- `.blt/docs/9c9ae30b98/review/round-05/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-05/audit-2.md`
- `.blt/docs/9c9ae30b98/review/round-05/audit-lead.md`

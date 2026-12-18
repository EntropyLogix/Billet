# Decision: B196, round 07

## Verdict

changes needed

## Changes

### D1 (P1, lead-1) Check the header ID in the Pi supervisor session search

- Change: In the Pi supervisor session search, take counts only from files whose Pi session header ID matches the recorded ID. A file rejected by the recorded-path check must not supply counts through the search. Keep the matching recorded file first. Keep the search when the recorded file is missing or unreadable, and do not require a header in Pi role event logs.
- Where: `src/loop/report/transcript.rs:426-433,609-638` and `tests/cli.rs:36729-36848`.
- Done when: A report test puts the recorded file under a search directory with the expected name. It replaces that file with a session with another header ID and leaves a matching file at a second search path. The report shows only the four counts from the matching file. With no matching file, it shows no counts. The existing matching recorded-file, missing-file, and role-log checks and the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead report was the only report in round 07. |

## Decided by the person

Contract points changed: none. This is part of the current Pi token count point. No scope choice is needed.

## Sources

- `.blt/docs/9c9ae30b98/review/round-06/decision.md`
- `.blt/docs/9c9ae30b98/review/round-07/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-07/audit-lead.md`

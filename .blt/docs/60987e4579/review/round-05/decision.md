# Decision: B248, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Give a next step when a report is busy

- Change: Keep a busy report separate from a session that has
  nothing to report. Let a wait retry while its time limit allows.
  If the report is still busy at the limit, say so and give
  `Next: blt-loop session wait ID`. Do not treat the busy lock as
  proof of a live role. Do not write session state without report
  ownership.
- Where: `src/loop/session.rs:1968-1976,2151-2189`.
- Done when: Hold report ownership and run `session wait ID
  --timeout 0` with a live worker and with a live launcher before
  PID. In both cases it gives a next step rather than saying no
  session exists. Also check an ended part with a pending question:
  a losing wait does not say `running` or change `exit`, `info` or
  `reported`. Keep the old-exit and held-resume overlap safe.

### D2 (P1) Keep a reporter out of live ownership

- Change: Reserve exclusive live ownership for a launcher, resume
  or worker. A wait owns only the report; it must not make another
  command see a live role. Keep the checks for a live start before
  PID and keep answer resume and the worker prompt safe.
- Where: `src/loop/session.rs:1978-1986,2436-2441,2483-2497`;
  `src/loop/session_state.rs:205-215,237-265`.
- Done when: After a real worker exits 0, hold a wait while it
  checks or reports that part. A concurrent `session stop ID` does
  not list the role as stopped, change its saved exit or end time,
  or add a stopped row to its session record. After release, wait
  reports exit 0 once. A true live start is not reported as failed.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-3`: invalid lock paths | Both cases need damage at a path the tool makes as a regular file. Keep the advice to report the file error, but do not block B248 on this forced case. |
| Name an update or another cruise as the EntropyFX trigger | The old PID check explains the hang. No evidence shows what stopped that launch. |

## Decided by the person

No new decision or contract text is needed. The navigator's note
limits rework to faults in normal use that break the contract. Both
changes keep the expected behavior of a wait and keep a report from
being seen as a live role. The stop probe shows the effect of that
false live state; it does not ask for a change to how stop handles
a real launcher or worker. Keep the failed-start and `Next:` tests.

## Sources

- `audit-lead.md`: accept `lead-1` as D1 and `lead-2` as D2.
  Reject `lead-3` for this round.
- `handoff.md`, round 04 `decision.md`, and the issue contract:
  checked against the diff, gates, probes and mutants.
  No other auditor report was used.

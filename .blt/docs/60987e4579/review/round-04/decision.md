# Decision: B248, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep report contention separate from a live start

- Change: A report lock must not count as a live start or worker.
  If a wait cannot take report ownership, it must not write any
  state from a later liveness check. Take ownership before reading
  the part and keep it through every report write. Keep the resume
  path protected from before it clears the old exit until the new
  worker takes over. Do not refuse an answer as `still runs` just
  because a wait is writing a report.
- Where: `src/loop/session.rs:1968-2013,2237-2244,2303-2335`;
  `src/loop/session_state.rs:205-215,237-265`.
- Done when: A test holds wait A while it reports a pending question
  with an old exit and no live worker. Wait B does not say `running`,
  and an answer can go on when the report is done. Also let A finish
  after B finds the report lock busy, and hold the resumed worker
  before it writes PID. B must not write `exit`, an end time or an
  `ended` mark for the new part. On release, an agent that exits 0
  has its exit 0 saved and reported once. Keep the checks for an
  abandoned start, a live start before PID, and the worker prompt.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-2`: damaged `supervised` path | The probe needs a directory at a file path that the normal start creates. Keep this as advice for a follow-up, not a change for B248. |
| Name an update or another cruise as the EntropyFX trigger | The old missing-PID check explains the hang, but no evidence shows what stopped the launch. |

## Decided by the person

No new decision or contract text is needed. The navigator's note says
to use rework only for faults in normal use that break the contract.
Keep the failed-start and no-false-`running` requirements as written.
Round 03 D2 is done in the code and has Linux start, resume and read
error proof plus Windows target lint. No Windows runtime test ran.

## Sources

- `audit-lead.md`: accept `lead-1` as D1; reject `lead-2` for this round.
- `handoff.md`, round 03 `decision.md` and the issue contract: checked
  against the diff, tests and probes. No other auditor report was used.

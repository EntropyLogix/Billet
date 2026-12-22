# Decision: B248, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Do not end a new part based on the old part's state

- Change: Make wait's decision to save an exit or an end report use
  the same ownership as resume. Recheck the current part under that
  protection. A wait must not write from a check made before the answer
  took ownership. Keep other wait checks from counting as owners.
- Where: `src/loop/session.rs:1968-2004,2294-2326`;
  `src/loop/session_state.rs:205-250`.
- Done when: Pause wait after it sees a pending question's old exit.
  Start the answer and hold the worker before PID. Let wait go on
  before the worker. It writes no `exit`, end time or ended mark, and
  does not report `gone`. The worker's exit 0 is reported once. Keep
  the checks for a wait that starts after the answer and for a truly
  abandoned start.

### D2 (P1) Keep the supervised prompt readable while the worker owns the session

- Change: Keep session ownership separate from the prompt bytes, or
  read those bytes through the handle that owns the lock. Do not
  silently send an empty prompt when a required read fails.
- Where: `src/loop/session_state.rs:244-265`;
  `src/loop/session/worker.rs:65,96,109-122`.
- Done when: A new worker and a resumed worker pass the supervised
  text to a fake agent on Windows while holding live ownership. A
  blocked second-handle read cannot lose the prompt and still launch
  the agent. Linux start and wait tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-3`: nonempty bad exit text | Forced damage beyond the empty and directory cases fixed in this round. Follow-up proposal, not a round blocker. |
| `lead-4`: stop before PID in a manual start | The stop command already skips a missing PID. This is outside the failed-start and wait contract. Follow-up proposal. |
| `lead-5`: resume with missing `supervised` | The handoff claim is false, but the normal start creates the file and the contract does not require recovery after its removal. Follow-up proposal. |
| `lead-6`: the real launch test misses a later stop with the same text | The test does catch a missing saved exit, and the stop-write and done-mark recovery cases pass. Stronger proof of the first stop is a follow-up, not a separate round blocker. |
| Name an update or a second cruise as the EntropyFX trigger | The probes show how a start can hang, not what prevented that launch. |

## Decided by the person

No new decision or contract text was needed. The navigator's round 03
note limits rework to faults in normal use that break the contract.
The two changes keep a live start or resume safe. No contract point
changes.

## Sources

- `audit-lead.md`: accept `lead-1` as D1 and `lead-2` as D2. The
  remaining findings are not part of this rework.
- `handoff.md` and round 02 `decision.md`: checked against the code,
  gates and probes. No other auditor report was used.

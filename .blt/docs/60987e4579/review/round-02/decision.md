# Decision: B248, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Reject bad PID files without waiting

- Change: Make the session live check return promptly for a PID pipe with
  no writer. Reject `0` and negative numbers as worker PIDs. Keep live
  workers and live starts counted.
- Where: `src/loop/session_state.rs:205-223`; `src/hold.rs:21-23,66-68`.
- Done when: With no live owner, a PID pipe, `0` and `-1` give no running
  state in manual wait, engine wait or the cruise table. Zero-time waits
  return promptly and keep the proper next action. Keep the live PID and
  live start cases.

### D2 (P1) Protect a resume before it clears the old exit

- Change: Use the same start ownership for `session answer` as for a first
  launch. Hold it before clearing the old exit, until the worker takes
  over or the launch fails.
- Where: `src/loop/session.rs:1968-1983,2276-2300`;
  `src/loop/session/worker.rs:144-146`.
- Done when: Pause the resume after clearing the old exit and before it
  saves a new PID. A concurrent wait neither writes an exit nor reports
  the process gone. After release, an agent that exits 0 is reported once
  with exit 0.

### D3 (P1) Keep liveness checks from counting as owners

- Change: Make the live check distinguish a real owner from another live
  check. Keep real ownership across the launch and worker.
- Where: `src/loop/session_state.rs:205-210,226-258`.
- Done when: Overlap checks on a session with an unlocked `supervised`
  file and no live PID or owner. No check says `running`, with or without
  a saved exit. The same check sees a real live start before the PID.

### D4 (P1) Do not report the same failed start after its stop was answered

- Change: After a saved failed-start stop, keep the link to its session
  until it has been handled. Before clearing an `again` answer, make sure
  the failed session cannot be treated as a new failure. Do not mark it
  handled before saving the stop.
- Where: `src/loop/engine/driver.rs:615-622,664-674,798-813,1978-1984`.
- Done when: Break the done mark write after a failed stop saves, remove
  the fault, and answer `again` once. There is one new attempt and no new
  stop for the old session. If the stop write itself fails, wait still
  restores the old stop and starts nothing without `again`.

### D5 (P1) Report incomplete starts with damaged exit files

- Change: With no live owner, PID or log, treat an empty exit file as an
  incomplete start. If an exit path cannot be saved, show the failure and
  a `Next:` line instead of hiding the session. Keep valid saved exits.
- Where: `src/loop/session_state.rs:261-268`;
  `src/loop/session.rs:1973-1985`.
- Done when: An info-only session with an empty exit file or a directory
  at `exit` yields a failed start and `Next:` in manual wait. A normal
  saved result still reports its own exit.

## Rejected points

| Point | Reason |
| --- | --- |
| Name the EntropyFX trigger as an update or another cruise | The probes show how the loop can hang, not what stopped that launch. |

## Decided by the person

No new decision or contract text is needed. D1 to D5 are within B248:
keep a live start safe, never report a dead session as running, and
report failed starts with a next step. Keep all passing cases from
round 01 and the full test suite.

## Sources

- `audit-lead.md`: accept `lead-1` through `lead-5` as D1 through D5.
- `handoff.md` and round 01 `decision.md`: checked the six prior fixes
  and the gates. No other audit report was used.

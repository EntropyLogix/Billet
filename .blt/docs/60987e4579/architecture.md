# Architecture: B248

## Goal

Make every session part have one clear owner while it starts, runs, ends, or
is reported. An info-only session must become a saved failure. `session wait`
and cruise must never wait forever or call a report lock a live role.

## Decisions

### Session part ownership

- The live-part lock is `supervised` (or a dedicated lock kept with it). One
  launcher, resume launcher, or worker owns it. The launcher owns the part
  while it writes the start files and starts the worker. The worker takes the
  same ownership before reading the prompt, writes `pid` atomically, and keeps
  ownership through the agent call and the final exit, end-time, and session
  record writes. Ownership is released only after the worker handoff or a
  saved launch failure.
- `report.lock` is report ownership. Wait and report code takes it before
  reading a part and keeps it through exit, end-time, session-record,
  question, and reported-marker writes. A report lock is never evidence that
  a role is live.
- Commands acquire locks in this order: report ownership, then live-part
  ownership. A command that cannot take report ownership writes no session
  state. It retries while its timeout allows, then prints a `Next:` wait
  action. A command that owns the report but cannot take live ownership
  rechecks the part and treats the live owner as active.

### Command rules

- `session wait` and the report helper reread `info`, `pid`, `exit`, and the
  pending question after taking ownership. They write a result only while
  holding both locks. No live owner and no valid saved exit produces a failed
  start with a saved end record and a `Next:` action.
- `session answer` takes report and live ownership before appending the
  answer or clearing the old part. It keeps ownership until the resumed worker
  has taken the live lock, or until the resume failure is saved.
- `session stop` takes both locks and rechecks the current part. It signals
  and records `stopped` only for a live part. A completed part keeps its saved
  exit and record.
- Liveness uses a checked live PID or the live-part owner during the start
  handoff. Missing, unreadable, zero, or negative PIDs, logs, report locks,
  and file errors do not prove `running`. Manual wait, engine wait, and cruise
  use this same predicate.
- The engine saves a failed-start stop before marking that start handled. A
  later driver run cannot launch the role again until the saved `again`
  answer is used.

## Approach

Implement one small ownership API in `session_state` and use it in every
session transition. Keep the prompt bytes readable by the worker while it
owns the live lock. Keep report writes in one protected helper so wait,
answer, and stop cannot act on a state read from an older part.

## Affected code

- `src/loop/session_state.rs` for live and report lock handles, lock ordering,
  PID validation, and the shared liveness predicate.
- `src/loop/session.rs` for launch handoff, report, wait, answer, and stop.
- `src/loop/session/worker.rs` for live ownership before prompt and PID writes,
  and for final state writes.
- `src/loop/engine.rs` and `src/loop/engine/driver.rs` for engine wait and
  failed-start recovery.
- `src/loop/cruise.rs` for the busy check using shared liveness.
- `tests/cli.rs` for orphan starts and overlap tests covering wait, answer,
  resume, stop, and cruise.

## Steps

1. Define the two lock handles, ownership handoff, and shared liveness check.
2. Move launch, worker, wait, answer, report, and stop transitions to the
   ownership protocol.
3. Make engine wait, driver recovery, and cruise use the same liveness result.
4. Add regression tests for an info-only start, busy report, live start before
   PID, resume overlap, and stop/report overlap. Run the full gates.

## Risks and open questions

- A different lock order can deadlock two commands. Keep the order in one
  helper and test concurrent wait and answer.
- Releasing ownership before the worker handoff recreates the original gap.
  The handoff test must cover both a fresh start and a resume.
- Windows lock and process rules differ from Unix. Keep the API platform
  neutral and retain the existing Windows-target checks.

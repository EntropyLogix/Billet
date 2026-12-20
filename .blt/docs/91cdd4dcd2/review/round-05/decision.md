# Decision: B226, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep unread end events safe during a new start

- Change: The replacement start must use the shared end path for the
  run it replaces. Keep that run's end and unread events under its run
  ID through output and cleanup. A second replacement must not take
  them. If the output fails, a reader can still read them. Keep all
  checks before any write, and keep the old events on a failed publish.
- Where: `src/loop/cruise.rs:1594-1687`,
  `src/loop/engine.rs:1310-1368,1508-1516` (lead-1; round 04 D3).
- Done when: End A, pause the start of B before it outputs A's events,
  then try to end B and start C. Finish the calls. A's and B's unread
  end events print once each, with the right IDs and signals; C's
  queue, settings and next role stay intact. Also fail the output of
  the start of B: the next reader can still read A's end.

### D2 (P1) Bind a no-ID reader to the end it saw

- Change: Take the run ID and the end state as one view. If the old
  ended run is gone when the reader takes the end lock, the reader
  must not read, signal or remove the new run.
- Where: `src/loop/cruise.rs:470-487,1354-1357`
  (lead-2; round 04 D3).
- Done when: Pause a no-ID reader after it finds A ended and before
  it reads events. Read and remove A in another call, then start and
  end B. The old reader prints only `Next: none`, with no bell. B's
  own reader still gets its end once.

### D3 (P2) Use one run for all saved defaults of an add

- Change: Read the saved default role table with the queue and
  settings of the same run. If the run changes before the command
  uses the plan, plan again or refuse that the run changed, with no
  write. Do not refuse based on data from two runs.
- Where: `src/loop/cruise.rs:549-583,771-786,832-850,1100-1104`
  (lead-3; round 04 D1).
- Done when: Pause an add after its settings read, replace the run,
  then let the add go on. Test a change in each direction between
  a run with a default and a run with no default. A new plan uses
  the replacement's defaults or lists its profiles when it has no
  default. A refusal due to the race makes no change.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-4 | Proposal only. The answer command can start the new run's driver after the old run ends. This is also in `main` and is outside D1 to D3. |

## Decided by the person

No new contract text or scope decision. Keep points 7, 17 and 19 and
the end rules from `feedback-5.md`. No other round 05 auditor report
was present.

## Sources

- `blt show B226`, `architecture.md`, `contract-audit.md`,
  `feedback-5.md`, round 04 `decision.md`.
- Round 05 `handoff.md` and `audit-lead.md`.

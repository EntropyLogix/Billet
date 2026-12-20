# Decision: B228, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Count new stops across issue waits (lead-1)

- Change: check whether each stop in the output has been shown by either cruise reader, including stops of other issues. Send one signal when any stop in the batch is new, even if another stop in the same batch is old.
- Where: `src/loop/engine.rs:1595-1601,1687-1707`
- Done when: with signals on and two issues in one cruise, a wait that reprints only a stop already shown by cruise is silent; a wait that prints an old stop together with a new stop of another issue signals once.

### D2 (P1) Do not signal for a replay at cruise end (lead-2)

- Change: in the final cruise read, check whether a stop has already been shown even if its issue is no longer in the queue. Keep the end signal.
- Where: `src/loop/cruise.rs:403-416`
- Done when: show a question stop with issue wait, stop the cruise, and read the end with `navigate cruise`. The replayed stop adds no signal; the call signals once for the end.

### D3 (P1) Keep stop output when a signal state write fails (lead-3)

- Change: do not let a failure to save signal state take the event batch without showing it. Keep the wait's stop and `Next:` output, including with signals off.
- Where: `src/loop/engine.rs:553-560,1504-1506,1554-1580`; check callers of the same helper.
- Done when: block the `stop-shown` write in a scratch run and show that the wait still reports the stop and its next step, without a gap in the reported events.

### D4 (P2) Test a close before cruise end (lead-4)

- Change: turn on signals in a test that reads a close while another issue is still running. Check that the close gives no signal.
- Where: `tests/cli.rs`, near `loop_cruise_wait_stops_at_a_close_while_another_issue_runs`.
- Done when: the test fails if a call that reports a close, but no new stop or end, sends a signal.

### D5 (P2) Test one signal for two new stops (lead-5)

- Change: test a cruise wait that prints two new stop blocks in one call with signals on.
- Where: `tests/cli.rs`, with the cruise signal tests.
- Done when: the test checks both blocks and exactly one signal, and fails when that call sends a second signal.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five lead findings need changes. |

## Decided by the person

Nothing. No answer is needed: keep the signal rules in point 1, the values and default in point 2, the wrong-value rule in point 3, and the configurator and README in point 4. Keep phone and other-machine messages and per-issue or per-project settings out of scope.

## Sources

- `.blt/docs/0b95efb46d/review/round-01/audit-lead.md` was the only audit report.
- `.blt/docs/0b95efb46d/review/round-01/handoff.md`

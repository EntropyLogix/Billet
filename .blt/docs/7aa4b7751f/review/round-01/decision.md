# Decision: B126, round 01

## Verdict

changes needed

## Changes

### D1 (P3) lead-1: a live process of another user counts as gone

- Change: `pid_running` (unix) counts a process as running when `kill(pid, 0)` fails with EPERM.
- Where: `src/hold.rs` `pid_running`.
- Done when: a test shows a hold with the PID of a live process of another user is active, not left behind. No contract point changes.

### D2 (P3) lead-2: no test for an active hold at acquire

- Change: add a test that a second `sync`, `receive` or `contribute` (or `hold::acquire`) refuses while a hold is active.
- Where: `tests/cli.rs`.
- Done when: the mutant where `acquire` ignores an active hold fails this test.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 (acquire is not atomic) | Not reproduced. `sync` has ForkLock and `receive` has its own lock. Recorded as a proposal. |

## Decided by the person

The navigator (for the person, who sleeps) agreed: rework for lead-1 and lead-2; lead-3 as a proposal with a note on B126. No contract point is changed.

## Sources

- .blt/docs/7aa4b7751f/review/round-01/audit-lead.md

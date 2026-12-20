# Decision: B226, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Plan with the defaults of the run that takes the issue

- Change: Check which run is live when the issue and queue locks are
  taken, and again before the plan is saved. Read settings and saved
  roles for that same run. If the run changed, make a new plan or
  refuse before a write. Do not use a time in seconds as the only
  test of which run it is.
- Where: `src/loop/cruise.rs:643-646,674-692,1003-1008,1247-1251`
  (lead-1; old D4).
- Done when: Hold an add of B2 on its issue lock; stop the last issue
  in the old run and start a new one with different saved defaults.
  Free the lock. The add uses only the new run's roles, limits and
  default name, or refuses without changing the new run. Cover runs
  started in the same second.

### D2 (P1) Do not end the run with a live issue just added back

- Change: At the last check before ending, use current state for all
  IDs still in the queue, including an ID the driver already knows.
- Where: `src/loop/engine/driver.rs:273-301` (lead-2; old D4).
- Done when: After the driver sees the old B1 as stopped and before
  its final queue check, finish the stop and add B1 back. No `end`
  is written while B1's new state is running. The next role starts
  with the new choice (or with the saved default if none was given).

### D3 (P1) Keep a new run safe from old readers

- Change: A reader or waiter that saw an ended run may consume and
  remove only that run. Keep the run check safe through cleanup, and
  keep a lock in use from losing its place when a run is removed.
- Where: `src/loop/cruise.rs:392-398,406-415,1228-1231`
  (lead-3; old D4).
- Done when: Pause an old reader after it sees an end but before it
  cleans up. Race a new start with the reader, then let both finish.
  The old events print once, and the new queue, settings and next
  role stay intact. Check a caller that started waiting before
  the end too.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-4, lead-5 | Test gaps. Record them as proposals only; the code in the handoff passes the live re-add probe. D2's test may also prove the default on a live add-back. |
| lead-6, lead-7 | New forced failure cases. Record them as proposals only, as `feedback-4.md` says. Neither is the old D3 change of a cruise issue or the old D1 failed live add. |

## Decided by the person

No new contract text or scope decision. Used the full contract and the
rule in `feedback-4.md`. No other auditor report was present.

## Sources

- `blt show B226`, `architecture.md`, `contract-audit.md`,
  `feedback-4.md`, round 03 `decision.md`.
- Round 04 `handoff.md` and `audit-lead.md`. No other round 04 report.

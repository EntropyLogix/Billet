# Decision: B291, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Make the lock probe fail on the fault also under load (lead-1)

- Change: `wait_lock_free_often` must tell a lock taken only for reads from a lock kept while the waiter sleeps by a measure the fault cannot reach by chance in the short gap between two reads (for example: most tries free), not by a fixed number of free tries in up to 20 s. Keep the time limit.
- Where: `tests/cli.rs:14225` (`wait_lock_free_often`) and its 3 uses in `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`.
- Done when: with the fault (`drop(lock)` moved after the sleep in `wait_unread`), the new test fails 30 of 30 idle and 30 of 30 under heavy CPU load (more busy loops than cores); the right program passes 30 of 30 idle, under the same load, and with the 40 ms delay; the old test still fails often with the 40 ms delay. Give the counts in the handoff. Temporary changes not in the diff; gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Single `try_lock` of `cruise.read.lock` at `tests/cli.rs:86029` | No program code uses that file, so the probe cannot fail by timing; not the case group of B291. Out of scope. |
| Kept 200 ms sleep after the race | Backs only a negative assert; a late waiter cannot make it fail; the real check comes later. |
| Waiter child left running when a probe fails | Same before the change; not a regression of B291. |

## Decided by the person

No contract or scope point needs the person: D1 is a done point of the contract as written. No contract change.

## Sources

- `.blt/docs/50804ce00b/review/round-01/audit-lead.md` (only report; status showed no other auditors)

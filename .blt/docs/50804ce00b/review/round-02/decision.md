# Decision: B291, round 02

## Verdict

accepted

## Changes

None. D1 of round 01 is done: the fault fails 30 of 30 idle and under load; the right program and the 40 ms delay pass 30 of 30 idle and under load (`.blt/docs/50804ce00b/review/round-02/audit-lead.md`, Verified claims). Gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3) handoff count of the old test with the 40 ms delay (30/30 fail claimed, 17/30 fail in my run) | Evidence of one run, not code. The done point "the old test fails often" holds in both runs. No change. |

## Decided by the person

No question asked. One contract point with advice, for the person or navigator at accept:

- Item 1 says the probe "fails only when the lock is never free in that time". The test now fails when the lock is free in less than a quarter of 60 tries. Round 01 D1 asked for this (a measure the fault cannot reach by chance), and the navigator's note of 2026-12-23 21:11 set the same way. Advice: accept as is; the contract text needs no change for this release. No contract change was made.

## Sources

- `.blt/docs/50804ce00b/review/round-02/audit-lead.md` (only report; status showed no other auditors)

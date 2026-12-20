# Decision: B236, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the end text on a late read failure

- Change: Accept `lead-1`. Do not save an offset past end text that has not been shown. A read error must leave that text available to the next call, even when a live wait saw the end just before the failing read.
- Where: `src/loop/cruise.rs:348-375`, `src/loop/engine.rs:1273-1288`.
- Done when: Hold a live reader before it takes events, finish the run, then fail its next read after it has taken the final bytes. Check the path, nonzero exit, no signal and no loss of end text. Restore access and check that retry prints the end once before the signal. Cover this order in the end read test.

### D2 (P1) Keep a cruise answer with its original run

- Change: Accept `lead-2`. Use the original run kind and ID to choose the driver and the `Next:` line. If that cruise is gone, the answer starts no driver, even if the same issue is now in a work run.
- Where: `src/loop/answer.rs:308-328`, `tests/cli.rs:23678`.
- Done when: Extend the answer test to replace the cruise with a new cruise and a work run of the same issue while the answer waits. In both cases the answer keeps the cruise next step and starts no new driver. The same live cruise can still restart its own driver.

### D3 (P1) Keep developer preparation with the old driver's run

- Change: Accept `lead-3`. Keep the worktree and claim writes in developer preparation under the same run ownership rule as starting the role. Once the old run is gone, its preparation cannot write to the issue in a later run.
- Where: `src/loop/engine/driver.rs:1840-1865`, `src/loop/session.rs:1166-1218`, `src/loop/review_role.rs:769-836`.
- Done when: Pause an old driver before it claims, recover and finish that run, and add the same issue to a new run with no driver. Resuming the old driver leaves the issue open, leaves its worktree unchanged and starts no role. Keep the existing driver and concurrent start checks passing. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings are within the current contract. |

## Decided by the person

None. No contract or scope change.

## Sources

- B236 contract (`blt show B236`).
- Round 01 `handoff.md` and `audit-lead.md`. No other auditor reports.

# Decision: B236, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Join the live cruise before refusing a busy issue

- Change: Accept `lead-1`. Do not return a busy-issue refusal from a fresh start if another start has made a cruise live. Check under the existing cruise end lock and retry through the normal add path. Keep the busy-issue refusal when there is no live cruise and the issue is busy, and keep the add path's own checks.
- Where: `src/loop/cruise.rs:1407-1437,1487-1507,1644-1657`, `tests/cli.rs:24259`.
- Done when: Hold one fresh start at its first issue read, after it saw no cruise. Start a cruise for the same issue, wait for its developer session to run, then let the first command go on. With that ID alone it prints `Already in the run:` and exits `0`. With that ID and one new ID it also prints `Added:` for the new ID. Both cases keep the first run ID and one entry per issue. Use a gate, not a sleep; this test must fail before the fix. Keep the current distinct-ID start test and pass the README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-2`: test the end lock after a successful claim | Proposal only. The code holds the guard through worktree and handoff writes; only the test misses the late-drop mutant. A later test can hold the worktree write and check that stop or replacement still waits. No rework for this proof gap in this round. |

## Decided by the person

None. No change to the contract or scope.

## Sources

- B236 contract and navigator notes (`blt show B236`).
- Round 02 decision, round 03 handoff and lead report. No other auditor reports.

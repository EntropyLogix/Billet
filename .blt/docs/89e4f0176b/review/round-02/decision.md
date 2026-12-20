# Decision: B236, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Pass the driver's own run ID to preparation

- Change: Accept `lead-1`. Pass the cruise driver's saved run ID to developer preparation. Do not take the kind or ID from the issue state after the driver drops the issue lock.
- Where: `src/loop/engine/driver.rs:1843-1862`, `src/loop/session.rs:1170-1200`.
- Done when: Pause preparation at `dev-prepare.lock`. Recover and finish the old cruise, then run the same issue in a new cruise or work run with no driver. Release preparation. In both cases the issue and its claim stay unchanged, and the old process creates no worktree, handoff or role.

### D2 (P1) Keep the claim write under the run check

- Change: Accept `lead-2`. Use the existing cruise end lock for the run check and hold it through claim or claim transfer and the worktree and handoff writes. Return before any of these writes if the old run is gone. Do not undo a claim based on the role name.
- Where: `src/loop/review_role.rs:773-840`, `tests/cli.rs:24017`.
- Done when: Use gates to check both orders. If the old run is gone before the protected step starts, the old preparation does not call `blt claim` or `blt unclaim`, even with a later claim by `dev`. If preparation already holds the lock, the run cannot be removed or replaced while its claim command is still in progress. Check that the later claim ID stays the same. Keep the round 01 D1 and D2 tests and the README gates passing.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings follow from the rule that a driver acts only on its own run. Round 01 D1 and D2 are done. |

## Decided by the person

None. No change to contract or scope.

## Sources

- B236 contract (`blt show B236`).
- Round 01 `decision.md`, round 02 `handoff.md` and `audit-lead.md`. No other auditor reports.

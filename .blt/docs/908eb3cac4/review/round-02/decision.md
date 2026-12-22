# Decision: B261, round 02

## Verdict

changes needed

## Changes

### D1 (P3) The retry after source notes recovery in `place` is proved by a test (lead-1)

- Change: the check at `src/loop/navigate.rs:1804` has a test that fails when the check is removed, and the handoff Evidence row names the retry point each test really covers. If no input can reach a state where only this check helps, the handoff gives that proof and the code keeps no check that no test can fail on.
- Where: `src/loop/navigate.rs:1804`; `tests/cli.rs`; round 03 handoff Evidence.
- Done when: in a copy with lines 1804-1806 removed, `cargo test --locked --quiet --test cli -- loop_navigator` has at least one failure, or the check is gone and the handoff gives the proof; all gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None. No contract point is changed in this round.

## Sources

- `audit-lead.md` (lead-1: changes needed). There are no other auditor reports.
- Previous decision D1 and D2 (round 01) are done: see "Verified claims" in `audit-lead.md`.

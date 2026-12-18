# Decision: B197, round 04

## Verdict

accepted

## Changes

### D1 (P3) Guard the round status check by review state

- Change: In `src/loop/status.rs:1402`, run the accepted gate report check for `status ID ROUND` only when the issue is in `review`. In `tests/cli.rs:10379`, keep the claimed-state case that shows the accepted report and succeeds.
- Proof: The guard is present and `cargo test --locked --quiet --test cli loop_gate_audit_and_status -- --exact` passed. The review-state refusals also pass in that test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Contract and scope

No contract or scope points changed.

## Sources

- `.blt/docs/11a9f1496a/review/round-04/handoff.md`
- `.blt/docs/11a9f1496a/review/round-03/decision.md`
- `.blt/docs/11a9f1496a/review/round-04/audit-2.md`
- `src/loop/status.rs:1402`
- `tests/cli.rs:10278-10425`


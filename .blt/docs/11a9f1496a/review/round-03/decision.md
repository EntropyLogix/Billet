# Decision: B197, round 03

## Verdict

changes needed

## Changes

### D1 (P3) Make status round agree with status main for an accepted gate report on a claimed issue (lead-1)

- Change: Run the accepted gate report check in the `blt-loop status ID ROUND` path only when the issue is in review, as status main and the other commands do (or make the refusal Next work in the claimed state). In the claimed state, `blt-loop status ID 1` must not refuse with a gate repair Next that `audit ID --gate` refuses as claimed.
- Where: `src/loop/status.rs:1402`; `tests/cli.rs` (`loop_gate_audit_and_status`, the claimed-state case after `blt rework`).
- Done when: a test with a `claimed` issue whose `review/round-01/audit-gate.md` has verdict `accepted` and `issue.rounds == 1` shows `blt-loop status ID 1` succeeds (or refuses naming a Next that works), and the review-state refusal tests still pass. The test fails on the current code (`status ID 1` exits 2 with `Next: blt-loop audit ID --gate (the gate repairs .../round-01/audit-gate.md)` while `audit ID --gate` refuses `ID is claimed`).

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No person reply was possible in this automated session. I report lead-1 as in scope of the round-03 fix of the same case group; no contract or scope point changes; the contract is not changed.

## Sources

- `.blt/docs/11a9f1496a/review/round-03/audit-lead.md` (lead, changes needed, 1 finding: P3: 1). No other auditor reports in this round.
- `.blt/docs/11a9f1496a/review/round-03/handoff.md`
- lead-1: D1.

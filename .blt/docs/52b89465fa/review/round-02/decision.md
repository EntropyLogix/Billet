# Decision: B132, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Use the latest status for non-ASCII context names

- Change: Accept lead-1. Finish round 01 D2: use the latest status for each case-insensitive context, not just for ASCII names. Keep the check-run gate and the stop when both sources have no results.
- Where: `loop/bin/loop:5404-5418`; `loop_receive_ci_and_merge_gates` in `tests/cli.rs`.
- Done when: With a green workflow and no check runs, merge when the new status for `r\u00e9vision` is `success` and the old one for `R\u00c9VISION` is `failure`. Stop before merge when the new status is `failure` and the old one is `success`. Keep the ASCII cases. The new test fails with the round 02 code and passes with the fix.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The one lead finding is accepted. |

## Decided by the person

No new contract or scope choice. Keep the B132 contract as written.

## Sources

- B132 contract, round 02 `handoff.md`, and round 01 `decision.md`.
- Round 02 `audit-lead.md`: lead-1. `blt-loop status B132` showed no other audit reports in round 02.

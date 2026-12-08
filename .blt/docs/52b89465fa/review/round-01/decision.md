# Decision: B132, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the gate closed with no check results

- Change: Accept lead-1. Stop with a reason and `Next:` when both API lists are empty. Keep the separate successful workflow run rule.
- Where: `loop/bin/loop`, `receive_pr_checks`; the `receive` tests in `tests/cli.rs`.
- Done when: A fake with a successful `ci` run but no check runs or statuses does not merge. A green result from only one of the two APIs can still pass the check gate.

### D2 (P1) Use the latest status across case changes

- Change: Accept lead-2. Treat context names that differ only in case as one name. Keep the first (newest) status in API order.
- Where: `loop/bin/loop`, `receive_pr_checks`; `loop_receive_ci_and_merge_gates` in `tests/cli.rs`.
- Done when: With other gates green, the test merges for a newer `ci` success and an older `CI` failure. A newer failure and an older success for the same context stop the merge.

### D3 (P2) Make the page test check the API call

- Change: Accept lead-3. Make the fake give the next check-run page only when `--paginate` is present.
- Where: The `RECEIVE_GH` fake and `loop_receive_ci_and_merge_gates` in `tests/cli.rs`.
- Done when: The test stops on a canceled check on page two and fails if `--paginate` is removed from `receive_gh_api_paginate`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three lead findings are accepted. |

## Decided by the person

No new decision. The B132 contract stays as written.

## Sources

- B132 contract and round 01 `handoff.md`.
- Round 01 `audit-lead.md`: lead-1, lead-2, lead-3. No other auditor reports.

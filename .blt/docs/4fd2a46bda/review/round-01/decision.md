# Decision: B195, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Give cases with the same cause their own term

- Change: Use the term "case group" for cases with the same cause on one path. Keep `Kind:` only for `normal use`, `forced failure` and `rare system`. Fix all places:
  - `auditing.md`: take the rule out of the list position directly after `Kind:` and write: "A case group is all cases with the same cause on one path. Write one finding for one case group: name the group and list its cases." Use the same term in the rule for later rounds.
  - `lead.md`: "Join findings of one case group (same cause, same path) into one decision item."
  - `dev.md`, work rules: "Fix the cause of a finding and all cases of its case group (same cause, same path), not only the named case."
  - `dev.md`, hand over: "For each fixed finding, name the case group and the tests that cover each case."
  - `README.md`: the same rules with the same term. Say separately that `Kind:` has the three values and is information only.
- Where: `loop/roles/auditing.md:35-37,57-58`; `loop/roles/lead.md:8-9`; `loop/roles/dev.md:8-9,36`; `loop/README.md:1122-1135`; the text checks and word limits in `tests/cli.rs`; the prompt snapshots
- Done when: no rule in these files uses "kind" for a group of cases (`grep -n "kind" loop/roles/auditing.md loop/roles/lead.md loop/roles/dev.md` shows only `Round kind:` and the `Kind:` field); the checks in `loop_review_loop` have the new sentences; the snapshots and the gates pass.
- Source: lead-1

### D2 (P2) Test a round after P1 or P2 and then only P3

- Change: Add to `loop_audit_names_the_round_kind` a round where the decision before the last has a P1 or P2 item and the last has only P3 items. Expect `Round kind: later round` for the lead and the extra auditor. Do not change the product code for this.
- Where: `tests/cli.rs:25268-25341`
- Done when: the test passes, and fails in a copy where `&& decision_has_blocking_item(issue, issue.rounds - 1)` is removed from `src/loop/review_role.rs`.
- Source: lead-2

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, not verified: reset the fuse at a reopen | No change. The contract says "the decisions of the two last rounds" and only asks that the first round after a reopen is a first round; the code does both. `blt-loop accept` refuses a decision that is not accepted, so a P1 or P2 item in the last decision before a reopen is expected only after a close by hand. The result is then one more full round, not a missed one. |
| Report 2: verdict accepted, no findings | Not followed: lead-1 and lead-2 were reproduced, and report 2 does not name them. Its other claims agree with my checks. |

## Decided by the person

Nothing. No contract point changed.

## Sources

- `audit-lead.md`: lead-1 accepted as D1, lead-2 accepted as D2.
- `audit-2.md`: finished, no findings; its open reopen question is in the rejected points.

# Decision: B102, round 02

## Verdict

changes needed

## Changes

### D1 (P3) All role_checks refusals use refuse_next

- Change: the 5 other refusals in `role_checks` print their `Next:` line through `refuse_next`, as the B102 refusals do. Messages do not change.
- Where: `loop/bin/loop:6100`, `:6118`, `:6124`, `:6127`, `:6142` (lead-1).
- Done when: `grep -n 'Next: \$(next_step)'` gives no line in `role_checks`; the gates pass; the handoff names the lines.

## Rejected points

| Point | Reason |
| --- | --- |
| A test for the `none` case | Not reachable: blt has only 5 statuses (`src/issue.rs:4`) and `next_step` gives `none` for no other. The lead's probe checked it. |
| Other `"Next: $(next_step)"` refusals outside `role_checks` (for example `work`, `close`) | Not refusals of `session start` or `session one`; out of the contract. |

## Decided by the person

Nothing. No contract point is changed.

## Sources

- .blt/docs/42192b/review/round-02/audit-lead.md (lead-1: accepted as D1)
- No extra auditor reports.

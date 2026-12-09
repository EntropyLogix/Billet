# Decision: B148, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Make the README give the real first-round value

- Change: make `loop/README.md` and the `Round kind:` output give the same first-round value. Either quote the full line `Round kind: first round (the first since the issue began or was reopened)` in the README, or make the output value `first round` (then change the pin in `loop_audit_names_the_first_round_of_each_run` with it). Text in Basic English; lines under 80 characters.
- Where: `loop/README.md:851`, and `loop/bin/loop:297` with `tests/cli.rs:19779` if the output changes (finding lead-1).
- Done when: the text in code style after `Round kind:` in the README is the same as the value in `loop/bin/loop`; `loop_audit_names_the_first_round_of_each_run`, `loop_review_loop` and the full gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point changes. No question to the person: D1 is inside the contract (README says "the first round").

## Sources

- `.blt/docs/987fd1974b/review/round-02/audit-lead.md` (the only report: lead, finished). lead-1: accepted as D1.
- Round 01 D1 (wrap in `auditing.md`): checked, done.

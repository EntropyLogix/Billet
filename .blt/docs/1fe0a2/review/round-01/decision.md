# Decision: B97, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test that `review` rows with an open blocker have no reason

- Change: in `grouped_list_shows_reasons_of_proposed_and_claimed_issues`, add a `review` issue that depends on the open blocker. Assert its exact grouped row under `REVIEW (1)`, with no reason in parentheses, and update the header list. Product code does not change. (from lead-1)
- Where: `tests/cli.rs`, test `grouped_list_shows_reasons_of_proposed_and_claimed_issues`.
- Done when: the test passes; with the `matches!` in `src/commands.rs` (grouped list) changed to also take `Status::Review`, the test fails; the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| (none) | |

## Decided by the person

None. No contract point changed. No question to the person: lead-1 is inside the contract ("Groups do not change", only `proposed` and `claimed` rows get the reason).

## Sources

- `.blt/docs/1fe0a2/review/round-01/audit-lead.md` (the only report; no other auditor reports in this round)
- `.blt/docs/1fe0a2/review/round-01/handoff.md`

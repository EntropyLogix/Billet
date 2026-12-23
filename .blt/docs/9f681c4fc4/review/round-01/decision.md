# Decision: B278, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Keep the strict stop where the run cannot end by itself (lead-1)

- Change: use `cruise_stop_or_ended` only where the run can end by itself before the stop (test 2, and other places where the test flow shows it). At every other cleanup stop, keep the old strict form: the stop must succeed, and where the old code checked the output, it ends with `Next: none\n`. This covers the stop tests named by the navigator (`late_failed_events_read_keeps_the_end`, `ended_cruise_without_stop`, the old driver and old answer tests) and the places held by a gate, a sleep or a waiting session. Where the helper stays, a refusal is a pass only when the run really ended.
- Where: `tests/cli.rs:14398` and its call sites (list in `audit-lead.md`, lead-1).
- Done when: in a copy, the mutant `|| ids.is_empty()` at `src/loop/cruise.rs:2615` (a stop with no ID always refuses) makes the strict tests fail, as the old file did (88 of 89 failed); test 2 still passes under that mutant; the handoff lists the places that keep the helper, with the reason the run can end by itself at each; the README gates pass.

### D2 (P3) Stop the same issue as before in two tests (lead-2)

- Change: `loop_engine_auditors_stop_for_review_without_full_note` and `loop_engine_invalid_stop_file_is_treated_as_missing` run `navigate cruise stop <id>` again, in the strict form.
- Where: `tests/cli.rs:73548`, `tests/cli.rs:74101`.
- Done when: the diff against the base has no change at these two stop lines except the ones D1 needs, and both tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract point changed. Both changes keep the issue description as it is ("Other tests with the same forms get the same change"; "The product code does not change").

## Sources

- `.blt/docs/9f681c4fc4/review/round-01/audit-lead.md` (the only report in this round; `blt-loop status B278` lists no other auditor).
- `.blt/docs/9f681c4fc4/review/round-01/handoff.md`.
- Navigator note of 2026-12-23 04:48:53 UTC on B278.

# Decision: B137, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test the running session in the waiting list

- Change: add a test where a session still runs and has an unanswered question; `blt-loop status` must not list it.
- Where: tests/cli.rs, next to `loop_status_lists_the_loops_that_wait_for_the_person`.
- Done when: the test passes, and it fails when `session_running(&dir) ||` is removed from `waiting_questions`.

### D2 (P3) Cover sort order and root scope

- Change: in the list test use IDs where number order differs from text order (B2 before B10), and a session of another root that is not listed.
- Where: tests/cli.rs.
- Done when: the test passes, and fails with a text sort or without the root scope.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

No contract point changed. Designer-first not asked; the wording of lines is the developer's assumption and fits the contract.

## Sources

.blt/docs/4fe58f8a9f/review/round-01/audit-lead.md; no other auditor reports.

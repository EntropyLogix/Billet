# Decision: B229, round 01

## Verdict

accepted

## Changes

### D1 (P2) Cover a failed cruise-end output write

- Change: Extend the existing end-retry integration test with a closed Unix socket on stdout. Assert that the failed call leaves `end` and `events.offset`, then assert that the retry prints the stop, rings once, and removes the cruise.
- Where: `tests/cli.rs:23498`, in `loop_cruise_end_retry_and_second_reader`.
- Done when: The named test passes on the current code and fails when `write_offset` runs before `write_cruise_end_output`. Both conditions were reproduced.

## Rejected points

| Point | Reason |
| --- | --- |
| 1. B226 round 04 lead-4 | Already closed in B226 round 05. The existing test passed and detected a mutant that removed the `role_present` guard. |
| 2. B226 round 04 lead-5 | Already closed in B226 round 05. The existing test passed and detected a mutant that restored a role choice on a no-option add. |
| 3. B228 round 05 lead-2 | Already closed by B236 tests. Both existing tests passed and the fresh-start test detected removal of the `run-id` write. |

## Decided by the person

No new person decision was recorded. The contract remains unchanged.

## Sources

- `blt show B229`
- `.blt/docs/7cb4ae0f89/review/round-01/handoff.md`
- `.blt/docs/7cb4ae0f89/review/round-01/audit-lead.md`
- Direct test and gate results recorded in the lead audit

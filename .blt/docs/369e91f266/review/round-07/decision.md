# Decision: B136, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Find the earlier rename past later adds and deletes

- Change: Try the rename base before later adds and deletes of the
  renamed path use the search budget. Keep the exact final base first,
  the final log check, the limit on the search, and the lease on the
  checked tip. Do not accept a tip that cannot be proved.
- Where: `loop/bin/loop:8080-8106`, `tests/cli.rs:26246-26387`.
  Accepts `lead-1`.
- Done when: Add the case from the `lead-1` probe. Two real `receive`
  pushes, no first reflog entry, and 256 adds and deletes of the
  renamed file after the rewrite, then one edit back to the rewrite,
  still let `contribute` update PR 7 with both edits and leave upstream
  unchanged. Keep the tests for the other three histories, the changed
  commit message, unknown tips, extra Renumber changes, and the lease.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The one finding needs a change. |

## Decided by the person

No new decision. No change to the contract or scope.

## Sources

- `blt show B136`
- `handoff.md`, round 07
- `decision.md`, round 06
- `audit-lead.md`, round 07 (`lead-1`)
- `blt-loop status B136`: only the lead report in round 07

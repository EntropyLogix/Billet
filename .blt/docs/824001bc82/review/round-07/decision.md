# Decision: B134, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Keep tracked file deletions for another issue

- Change: When local work deletes a tracked issue file and one of its
  tracked documents, use the issue in local `HEAD` to identify the
  deleted document. Apply the same PR key and path checks as for other
  local changes. Keep the checks for new and orphan documents.
- Where: `receive_check_main_changes` in `loop/bin/loop`; `tests/cli.rs`.
- Done when: A test stages both deletions for a tracked issue that the
  PR does not change. Receive merges and fast-forwards, both tips
  reach the expected commit, and both deletions remain staged. Check
  the same result if the deletions are staged during the mock merge.
  Keep the orphan and incoming path conflict tests green.

### D2 (P2) Test deeper paths in nested checkouts

- Change: Put the ignored local draft and incoming file at least two
  levels below the nested checkout path that `git status` prints.
  Keep the rest of the round 06 D1 checks.
- Where: `receive_nested_checkout_conflict` in `tests/cli.rs`.
- Done when: Both tests pass with the real code and fail with a mutant
  that checks only direct children of the status directory. The early
  test checks that neither tip moves. The late test checks that only the
  remote tip moves. Both check that the draft stays and `Next:` is set.

## Rejected points

None.

## Decided by the person

No new decision from the person. No contract point changed.

## Sources

- `blt show B134`, `handoff.md`, and the round 06 decision.
- `audit-lead.md`: `lead-1` accepted as D1, `lead-2` accepted as D2.
- `blt-loop status B134` listed no other auditor reports in round 07.

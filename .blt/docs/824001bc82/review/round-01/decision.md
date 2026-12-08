# Decision: B134, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Stop before taking a PR during a local merge

- Change: If a merge is already in progress in local `main`, refuse
  before calling the GitHub merge. Say that the local merge must be
  finished or stopped before retrying.
- Where: `loop/bin/loop`, local checks in `receive`; `tests/cli.rs`.
- Done when: A test starts a local merge with `--no-ff --no-commit`
  that stages only another issue's file. Receive stops, says what to
  do next, and leaves local `HEAD`, the pending merge, and the mock
  origin tip as they were.

### D2 (P2) Check that a local document has an issue

- Change: Treat changed documents with no local issue as changes
  receive must refuse. Do not treat a key in the path as proof by itself.
- Where: `loop/bin/loop`, `receive_check_main_changes`; `tests/cli.rs`.
- Done when: A test adds an untracked document under a valid key with
  no local issue and receives a PR for a different key. Receive refuses
  before the mock merge. Documents of other issues still pass, including
  a new document that appears just before the fast-forward.

## Rejected points

| Point | Reason |
| --- | --- |
| Add the number checks to B134 | B139 and B126 cover those cases. The two fixes above need no change to the B134 contract. |

## Decided by the person

No new decision from the person. No contract point changed.

## Sources

- `blt show B134` and `handoff.md`: contract and developer claims.
- `audit-lead.md`: `lead-1` accepted as D1; `lead-2` accepted as D2.
  No other auditor reports.

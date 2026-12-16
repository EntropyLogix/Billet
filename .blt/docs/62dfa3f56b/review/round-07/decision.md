# Decision: B159, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Match a whole path part of three or more stars as Git does

- Finding: `lead-1` accepted.
- Change: Match a whole path part of three or more stars the same way
  as `**`, including at the end of the pattern. Keep `*` within one
  path part. Keep the Git-free lookup.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: In `lead-1`, both `***` and `**` load the bare include
  and cause a refusal with exit 2, no success text, no Git call and
  unchanged notes, registries and indexes. Keep the named class tests
  and README gates passing.

### D2 (P2) Test where removed notes no longer appear

- Finding: `lead-2` accepted.
- Change: Add CLI checks for history and search after removal of each
  kind, including closed notes and child notes hidden by their parent.
  Compare output from the same commands in committed and uncommitted
  copies.
- Where: `tests/cli.rs`, navigator removal tests.
- Done when: The tests show the removed rows are absent from open views,
  history and `find`. The copies give the same removal rows and one
  fixed last line, with no note text or Git footer.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings are in the current contract. |

## Decided by the person

No new contract or scope decision was needed. No contract text changed.

## Sources

- Round 07 `audit-lead.md`: only auditor report, `lead-1` and `lead-2`.
- Round 07 `handoff.md`, round 06 `decision.md`, B159, `design.md` and
  `architecture.md`.

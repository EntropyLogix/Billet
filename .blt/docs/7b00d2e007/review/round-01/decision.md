# Decision: B123, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test the pushed head with an old pull request base SHA

- Change: Accept `lead-1`. Keep the case where GitHub updates `base.sha`.
  Add a case where the fake `gh` shows the pushed head but keeps the old
  `base.sha`, with no move on `origin/main` during the run.
- Where: `tests/cli.rs`, receive tests.
- Done when: The test checks that the old base SHA stays in the pull
  request and that `receive` pushes, approves CI, and merges in order.
  It passes with the current code and fails in a copy if the check after
  the push requires `.base.sha` to equal the pinned origin tip. The README
  gates pass.

## Rejected points

None.

## Decided by the person

No decision needed. No contract or scope change.

## Sources

- `blt show B123`
- `handoff.md`, round 01
- `audit-lead.md`, round 01 (the only audit report)

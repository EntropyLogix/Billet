# Decision: B250, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Fit the navigator text in one or two lines

- Change: Apply `lead-1`. Put the bullet in one or two source lines. Keep the full command, what it does, and when to use it instead of cruise. Keep the test and both snapshots in step with the text. No change to how the command runs.
- Where: `loop/roles/navigator.md:222-225`, `tests/cli.rs:54586-54598`, and the `place` and `start` navigator snapshots.
- Done when: The diff shows at most two new lines for this bullet in `## Issues`. The navigator text test still checks the new text, and the full test suite passes with the new snapshots.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

No new decision. The B250 contract is unchanged.

## Sources

- B250 contract and round 01 `handoff.md`.
- `audit-lead.md`: `lead-1` accepted as D1. No other auditor reports.

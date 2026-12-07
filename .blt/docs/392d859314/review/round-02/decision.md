# Decision: B127, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Require an exact `yes`

- Change: Do not treat an answer with a NUL byte as `yes`. Keep the current rule for known issues and base proposals.
- Where: `loop/bin/loop:4572-4576` and the receive tests in `tests/cli.rs`.
- Done when: A test sends `y\0es\n` for a new issue and checks exit 2, `Next:`, no audits or reports, the same fork tip, and no CI approval or merge. The exact `yes` case, the no-answer case, the known-issue and proposal cases, and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

No change to the contract or scope is needed. No new contract text was approved.

## Sources

- `blt show B127`, round 02 `handoff.md`, and round 01 `decision.md`.
- Round 02 `audit-lead.md`: lead-1 accepted as D1. No other audit reports.

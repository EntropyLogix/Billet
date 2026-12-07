# Decision: B127, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Do not ask for a known issue

- Change: Use the same rules as `blt` to tell if the base issue is proposed. Skip the question for every valid base issue that is not proposed. Keep the question for a new issue or a proposal in the base.
- Where: `loop/bin/loop:4542-4552`, `tests/cli.rs:26833`.
- Done when: A receive test with U+00A0 before `:` in the base issue's `status` key shows that `blt` reads it as open and that `receive` merges with no prompt and no input. The new-issue tests, proposal test, and README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

No change to the contract or scope was needed.

## Sources

- `blt show B127` and `handoff.md`, round 01.
- `audit-lead.md`, round 01: lead-1 accepted as D1. No other audit reports.

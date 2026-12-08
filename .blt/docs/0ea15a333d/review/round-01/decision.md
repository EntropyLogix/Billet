# Decision: B144, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Check the whole finding on a long path

- Change: Accept `lead-1`. Check the full problem and hint lines for `1dead0`, `2dead0` and `3dead0` in the long-path receive test. Keep the path length and no-merge checks.
- Where: `tests/cli.rs:30615-30675`.
- Done when: The test passes with all the findings, and fails if any of the three hint lines is removed from the refusal.

### D2 (P3) Keep both kinds of check output

- Change: Accept `lead-2`. When a failed `blt check` has output on both streams, show both the findings and the warnings in the refusal without a length cut. Keep the control byte cleaning, omit the leading `Registry:` line, and keep the `Verdict:` and `Next:` lines.
- Where: `loop/bin/loop:4827-4855`.
- Done when: An issue with a missing blocker on a base with a valid `memory.md` over 2048 bytes gives exit 2, the missing blocker and its hint, and the memory size warning. It does not merge or push.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings require changes. |

## Decided by the person

No contract point changed. CI on `main` still needs a check after the change reaches `main`.

## Sources

- `blt show B144`
- `handoff.md`
- `audit-lead.md` (the only audit report for this round)

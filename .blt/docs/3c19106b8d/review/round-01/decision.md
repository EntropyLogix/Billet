# Decision: B274, round 01

## Verdict

changes needed

## Changes

### D1 (P3) One clear line for the other write error

- Change: when `blt note` refuses the note for another cause, the refusal is one `blt-loop:` line with the cause: the error line of `blt note`, with one prefix and one period at the end. No `Usage:` or `See 'blt help note'` lines of `blt note`. (lead-1)
- Where: `src/loop/answer.rs:291-297`, `src/loop/engine.rs:1873-1876` (or where the error text is made); test `loop_answer_gives_the_cause_when_the_note_is_refused_for_another_reason`.
- Done when: the test asserts the full stderr for a reason with a line break: one `blt-loop:` line with the cause, then the `Next:` line, nothing else; `blt show` and `status` equal before and after.

### D2 (P3) Tests fix the room for each answer, counted in characters

- Change: tests show that the room depends on the text before the reason of this stop, and that it is counted in characters. (lead-2)
- Where: `tests/cli.rs`, next to the new `loop_answer_` tests.
- Done when: a test with another stop kind (for example `prepare designer=no architect=no contract-audit=no auditors=lead`: 403 refused with "takes at most 402.", 402 accepted) and a test with a multi-byte reason (one over refused, at the room accepted). Each mutant fails at least one test: room fixed to `NOTE_MAX - 23`; lengths in bytes.

## Rejected points

| Point | Reason |
| --- | --- |
| Length refusal comes before the line-break error for a reason with both | The contract asks for the cause; both causes are given, one after the other. Not a break. |

## Decided by the person

No contract point changed. No question to the person: both items are inside the contract.

## Sources

- `.blt/docs/3c19106b8d/review/round-01/audit-lead.md` (lead, finished). No other auditor reports.
- lead-1: D1. lead-2: D2.

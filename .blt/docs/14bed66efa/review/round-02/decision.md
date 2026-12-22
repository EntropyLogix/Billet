# Decision: B275, round 02

## Verdict

accepted

## Changes

none

Round 01 items, checked in `.blt/docs/14bed66efa/review/round-02/audit-lead.md`:

- D1 done: `shared_chapter_line` (`src/loop/navigate.rs:2483-2517`) names a chapter with a bad `about.md` and keeps the shared section; test `tests/cli.rs:81246-81302` passes; probes with `about.md` as a directory and an empty `about.md` keep the section.
- D2 done: `tests/cli.rs:81182-81241` checks real chapter text is not printed and that all closed chapters give no list; a closed-chapter mutant fails the test at `tests/cli.rs:81217`.
- D3 done: `Chapter:` comes right after `Notes:`, then `--- shared chapters ---`; test `tests/cli.rs:81198-81222` and a probe show this order.

## Rejected points

| Point | Reason |
| --- | --- |
| Chapter directory with mode `000` hides the shared section (`cannot recover ...`) | The error comes from `recover_notes` before the new code, not from this change; outside the contract of B275. Listed under "Not verified" in the audit. |

## Decided by the person

- No contract point changed. No question was needed: all points are inside the current contract.

## Sources

- Reports used: `.blt/docs/14bed66efa/review/round-02/audit-lead.md` (only report; `blt-loop status B275` listed no other).

# Decision: B275, round 01

## Verdict

changes needed

## Changes

### D1 (P2) A bad chapter `about.md` must not hide the shared section (lead-1)

- Change: when `about.md` of a shared chapter is missing, unreadable or not made by the tool, start and load still print the shared index, shared open threads and shared messages of the current chapter, as before this change. The list leaves out that chapter or names it with its file. Add a test for at least the "not made by the tool" case, and check that `Unread foreign messages` is still printed.
- Where: `src/loop/navigate.rs:2127-2153`; `tests/cli.rs`
- Done when: the probe from lead-1 (`garbage`, `chmod 000`, missing `about.md` in a non-current shared chapter) prints `Chapter:`, the shared index, threads and `Unread foreign messages`; the new test passes and fails with the old behavior.

### D2 (P2) Make the test prove the text rule and the "no open chapter" rule (lead-2)

- Change: put real text into an open shared chapter (for example `use shared:alpha`, then a topic and a decision there) and assert that this text is not in the start output. Add a case where all custom shared chapters are closed and assert no `--- shared chapters ---`.
- Where: `tests/cli.rs:81164-81203`
- Done when: the mutants `text` (print each chapter's index after its line) and `header` (header also with no open chapter) from lead-2 both fail the test.

### D3 (P3) Keep `Chapter:` a header line (lead-3)

- Change: print `Chapter: ...` right after `Notes:` as before, and the `--- shared chapters ---` list as its own section after it, ending before the next `---` heading. Update the test split and the documents if the place changes.
- Where: `src/loop/navigate.rs:2136-2161`; `tests/cli.rs:81184-81191`
- Done when: start output with shared chapters shows `Notes:`, `Chapter:`, then the chapter list section; the test asserts this order.

## Rejected points

| Point | Reason |
| --- | --- |
| List `general` in the shared chapter list | It always exists; the contract says "with no chapters it prints nothing", so the list is only for custom chapters. No change. |

## Decided by the person

- No contract point changed. No question was needed: all changes are inside the current contract.

## Sources

- Reports used: `.blt/docs/14bed66efa/review/round-01/audit-lead.md` (only report; `blt-loop status B275` listed no other).

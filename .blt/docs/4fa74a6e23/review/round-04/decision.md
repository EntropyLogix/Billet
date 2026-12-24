# Decision: B296, round 04

## Verdict

changes needed

## Changes

### lead-1 (P1) Check the stored draft before using whole for undecided sections

- Where: `src/loop/navigate/compact.rs:1330-1341`, `--write`.
- Change: Check the draft as stored against the day after refresh. Apply the `whole` rule for undecided sections only when that draft passes.
- Done when: A CLI test removes or changes an interior part quoted by an undecided `mixed` proposal, without changing the range ends. `--write` exits 2 with the quote error, leaves the old compact and draft bytes unchanged, and prints no success table. A passing undecided section still writes `whole`.

### lead-2 (P1) Keep the old draft when a later file write fails

- Where: `src/loop/navigate/compact.rs:1419-1427,1475-1483`, `--draft`.
- Change: Do not leave a new draft or a mismatched view or index when a draft save fails. Keep all three in step on success.
- Done when: Force the view write to fail, then the index write to fail, after a valid draft. In each case a refusal keeps the old draft and any old files that still exist after the forced failure. Repeat with no old draft and check that refusal creates none. A successful save still writes the draft, view and index.

### lead-3 (P2) Refuse a second unescaped `Text:` line

- Where: `src/loop/navigate/compact.rs:345-357,1728-1737`, draft parser and problem-line tests.
- Change: Apply the duplicate-field rule of architecture [7] to `Text:`. Keep `\Text:` as literal text under the existing escape rule. Name that escape in the role text.
- Done when: A test checks `line N: given twice` for a second `Text:`, that a refused save keeps the old draft, and that `\Text:` is kept as text.

### lead-4 (P2) Check the compact title day before rebuilding a draft

- Where: `src/loop/navigate/compact.rs:1139-1146,1429-1442`, load and Show.
- Change: Apply the same file-day check to Show as to load, before making a draft.
- Done when: Change only the title day in a valid compact, with no draft present. A test shows that load warns and reads normally, and Show warns and creates no draft. A matching compact still gives the same draft.

### lead-5 (P2) Keep the topic in one cell of the table

- Where: `src/loop/navigate/compact.rs:723-744`, compact table.
- Change: Print a topic as text in one cell even when it contains a `|`. The stored topic stays as given.
- Done when: A test with topic `A | B` shows seven columns and the right topic, sizes, proposal and choice in both the draft and final tables. The stored topic still reads `A | B`.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen the round-03 items or N4 | The approved [13] text is in the registry. The usage, refusal notice and time-zone tests pass. |
| Round-04 gate findings | None. The gate's `Not verified` note on `Text:` is confirmed and tracked as lead-3; the other limits are listed in the lead report. |

## Decided by the person

No new choice or contract text is needed. All five changes are within the current contract. Do not change the part ID rule or the approved `Loaded before` wording.

## Sources

- `blt show B296` and `.blt/docs/4fa74a6e23/architecture.md`
- `.blt/docs/4fa74a6e23/navigator-points.md` and `.blt/docs/4fa74a6e23/role-text-review.md`
- `.blt/docs/4fa74a6e23/review/round-03/decision.md`
- `.blt/docs/4fa74a6e23/review/round-04/handoff.md`
- `.blt/docs/4fa74a6e23/review/round-04/audit-gate.md`
- `.blt/docs/4fa74a6e23/review/round-04/audit-lead.md`

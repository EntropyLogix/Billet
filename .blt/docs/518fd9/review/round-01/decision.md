# Decision: B91, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Keep not-closed issues in "issues left" when another cause refuses (lead-1)

- Change: when the run is refused for another cause, `issues left:` names every given issue not archived, in the given order, also not-closed issues met before the cause (as before this change). The `Next:` line stays the old one (point 3).
- Where: `loop/bin/loop` (`archive_one`, `archive_left`); `tests/cli.rs` `loop_archive_next_names_command_without_issues_not_closed` (the `archive --finish X A` case with A edited).
- Done when: the test asserts `No issues were archived in this run; issues left: X A` for `archive --finish X A` with A edited, and the test fails when a not-closed issue is left out of that line.

### D2 (P2) With no ID left, `Next:` names only the issues and their status (lead-2)

- Change: when no ID is left, `Next:` is `Next: X is open` or `Next: X is open, Y is claimed`, with no "archive it after it is closed" text. The case with a command keeps `(... ; archive it after it is closed)`.
- Where: `loop/bin/loop` (`archive_refuse_open`); `tests/cli.rs` (`archive Y` and `archive X Y` cases, for `archive` and `archive --finish`).
- Done when: the test asserts `Next: {y} is claimed` and `Next: {x} is open, {y} is claimed` as whole lines; README paragraph agrees with the code.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed": another cause wins over not-closed issues | Accepted, not a change: agrees with contract point 3 ("only causes"). |
| Repeated closed ID stays twice in the command (`archive B1 B1 B3` gives `Next: blt-loop archive B1 B1 (...)`) | No change: the contract asks to leave out only not-closed issues; the old retry command kept repeats too. |

## Decided by the person

None. No contract point changed. lead-2 follows the contract text as written.

## Sources

- `.blt/docs/518fd9/review/round-01/handoff.md`
- `.blt/docs/518fd9/review/round-01/audit-lead.md` (the only report; no other auditors this round)

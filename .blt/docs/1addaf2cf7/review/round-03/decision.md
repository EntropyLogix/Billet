# Decision: B116, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Check the first conflict before saving the yes

- Change: Before the initial abort, record the target commit, stopped
  commit and unmerged index entries of the conflict shown to the
  person. Before saving the yes, check that the retry is on that
  target and stopped at the same conflict. If the target or conflict
  changed, stop without saving the yes or editing any conflict.
  Tell the closer to show the new conflict and wait for a new yes.
  Keep the check for the person's yes at each later stop.
- Where: `loop/bin/loop:2222-2248`, `loop/roles/closer-branch.md:10-16,31-41`,
  `tests/cli.rs`.
- Done when: A test stops first on `code.txt`, aborts, and moves
  `main` so the next conflict is only in `new.txt`. The old yes cannot
  save an approval or let the closer fix the new conflict. A fresh
  yes for that conflict works. The tests for the same conflict, later
  stops, aborts, gate failures and finish still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| A change for the one failed stable run | The full stable suite passed on retry, and the full 1.89 suite passed. The failure was in the contract auditor session test, not a closer test. |

## Decided by the person

No contract or scope change was asked for or made in this audit.
D1 keeps the existing rule: the person must say yes to the fix.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`.
- B116 contract, `handoff.md`, and the decisions from rounds 01 and 02.
  No other audit reports in this round.

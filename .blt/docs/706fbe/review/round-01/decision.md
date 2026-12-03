# Decision: B71, round 01

## Verdict

changes needed

## Changes

### D1 (P2) The supervisor runs again only the roles that `Next:` names (2-2)

- Change: In step 1 of `loop/roles/supervisor.md`, a designer or architect with `reviewed` runs again only when `Contract audit:` says `changes needed`, has no later note of that role, and `Next:` of `blt-loop status ID` names that role. When `Next:` says to change the contract by hand, the supervisor shows the findings to the person and asks what to do; it does not run the contract audit again. Update the Supervisor part of `loop/README.md` to say the same. Update the rule strings in `loop_work_shows_preparation_done_by_hand`.
- Where: `loop/roles/supervisor.md:40`-`45`; `loop/README.md` (Supervisor part, the new `work` header bullet); `tests/cli.rs` (the rule list at the end of `loop_work_shows_preparation_done_by_hand`).
- Done when: the rendered supervisor rules name `Next:` in the "run it again" rule and say to ask the person when `Next:` says to change the contract by hand. The test checks both texts. This follows the changed contract point "Supervisor", first bullet.

### D2 (P2) Test that `Designer:` in the `work` header comes from the designer note (2-1)

- Change: In `loop_work_shows_preparation_done_by_hand`, check `Designer: not reviewed` when only the architect has a note, and check the designer note text (`design ready: views`) after the designer note.
- Where: `tests/cli.rs:11609` and on.
- Done when: the mutant that prints `Designer: reviewed (%s)` from `$ARCHITECT` in `role_work` (`loop/bin/loop:3202`) fails the test.

### D3 (P2) Test for `later note: designer` (lead-1)

- Change: A test case where only a designer note is later than the contract-auditor note, and the header shows `Contract audit: ... (contract-auditor ...); later note: designer`.
- Where: `tests/cli.rs` (`loop_work_shows_preparation_done_by_hand`); code `loop/bin/loop:330`.
- Done when: the mutant that drops `d ? ": designer" :` from the `later` expression fails the test.

### D4 (P3) Test for `done by hand` in the `dev` header (2-3)

- Change: A test where the preparation note says `architect done by hand` (or the designer form) and there is no architect note, and the `dev` header shows `Architect: done by hand (supervisor `. The handoff names the test that checks it.
- Where: `tests/cli.rs`; code `loop/bin/loop:891` (`prepared_for`).
- Done when: the mutant that makes `prepared_for` print `not reviewed, not asked` for `$1 done by hand` fails the `cli` suite.

### D5 (P3) Wrap the README line (2-4)

- Change: Wrap the paragraph around `loop/README.md:361` like the lines around it.
- Where: `loop/README.md:361`.
- Done when: `awk 'length > 100 && !/^\|/ {print FNR": "length}' loop/README.md` prints only command lines (now `62: 105`).

All changes: the gates from the README pass (`cargo fmt`, `cargo clippy -D warnings`, the full test suite).

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings of report 2 and of the lead are accepted. |

## Decided by the person

Answers in `.blt/docs/706fbe/questions/03-lead.md`:

1. 2-2: (a). The contract is changed (point "Supervisor", first bullet). Now: "A designer or architect that already reviewed the issue is done. Do not run it again, unless the last contract audit says `changes needed`, is later than its note, and `Next:` names it. When `Next:` says to change the contract by hand, ask the person." The role is fixed in D1.
2. `Contract audit:` only in the `work` header, not in the `dev` header: accepted.
3. Both notes and no `Owner:` line: `Next:` names the designer, then the architect, `(no finding names an owner)`: accepted.
4. `contract-audit.md` with no contract-auditor note: `... (no contract-auditor note: the order is not known)`: accepted.
5. Supervisor step 1 also for an issue claimed by the designer, the architect or the contract auditor: accepted.
6. New value `done by hand` in `prepared_for` and `prepared_audit`: accepted, with the D4 test.

## Sources

- `.blt/docs/706fbe/review/round-01/handoff.md`
- `.blt/docs/706fbe/review/round-01/audit-2.md` (findings 2-1 to 2-4)
- `.blt/docs/706fbe/review/round-01/audit-lead.md` (finding lead-1)
- `.blt/docs/706fbe/questions/03-lead.md` (the person's answers)

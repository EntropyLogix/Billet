# Decision: B151, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Name the right Git version in the README (lead-1)

- Change: the rule in `loop/README.md` says that the merge needs Git 2.40 or newer (the first Git with `git merge-tree --merge-base`), and that with an older Git only the hash counts. No other text changes.
- Where: `loop/README.md:1003`
- Done when: `grep -n "Git 2.38" loop/README.md` prints nothing, and the rule names Git 2.40; the gates from the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| A rebase over a main that already holds a part of the change is refused | Not a finding: my fuzz probe (23 of 26 cases) and the handoff's probe show this only where main holds a part of the change; the code before B151 refuses these too, and the README says so. The contract asks for main changed near the change, which is accepted. |
| Tree check about 4 times slower per base than `change_of` | Not reproduced on a full command (see "Not verified" of `audit-lead.md`); the contract sets no time limit. |
| Main checkout mode stores no `Change tree:` | Rejected in round 01; not changed. |

## Decided by the person

No contract or scope point needs a decision: D1 is a text fix in the contract as it is. The contract is not changed.

## Sources

- `.blt/docs/8b19495caf/review/round-02/audit-lead.md` (lead, finished). No other auditor reports in this round.
- lead-1: D1.
- Round-01 decision D1, D2 and D3: done (see "Verified claims" of `audit-lead.md`).

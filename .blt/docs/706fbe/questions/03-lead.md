# Questions: B71, lead, round 01

## Question

Round 01 of B71: verdict `changes needed`. I used report 2 (`.blt/docs/706fbe/review/round-01/audit-2.md`) and my report (`.blt/docs/706fbe/review/round-01/audit-lead.md`). No report is in progress.

Fixes with no contract or scope question (I will put them in the decision):
- 2-1 (P2): test that `Designer:` in the `work` header comes from the designer note.
- lead-1 (P2): test for `Contract audit: ...; later note: designer`.
- 2-3 (P3): test for `Architect: done by hand (supervisor ...)` in the `dev` header.
- 2-4 (P3): wrap `loop/README.md:361`.

Please answer each point by number (yes / no / other):

1. **2-2: which roles the supervisor runs after a hand-run `changes needed`.** Now, with both notes and `- Owner: architect` only, step 1 of `loop/roles/supervisor.md` runs the designer again too, but `Next:` names only the architect. With no designer or architect note, step 1 runs the contract audit again on the same contract before it asks you. I recommend: step 1 runs only the roles that `Next:` names, and asks you when `Next:` says to change the contract by hand. I also recommend this change of the contract text, so its two rules agree (point "Supervisor", first bullet):
   - Now: "A designer or architect that already reviewed the issue is done. Do not run it again, unless the last contract audit says `changes needed` and is later than its note."
   - New: "A designer or architect that already reviewed the issue is done. Do not run it again, unless the last contract audit says `changes needed`, is later than its note, and `Next:` names it. When `Next:` says to change the contract by hand, ask the person."
   Answer: (a) yes, change the contract text as above and fix the role; (b) fix the role only, no contract change; (c) other.
2. **`Contract audit:` only in the `work` header**, not also in the `dev` header. I recommend: accept (the contract lists it under the `work` header only).
3. **Both notes and no `Owner:` line**: `Next:` names the designer, then the architect, `(no finding names an owner)`. I recommend: accept.
4. **`contract-audit.md` with no contract-auditor note**: `Contract audit: VERDICT (no contract-auditor note: the order is not known)`. I recommend: accept.
5. **Supervisor step 1 also for an issue claimed by the designer, the architect or the contract auditor** (a hand-run `changes needed` keeps its claim). I recommend: accept; without it Done when 2 and 3 cannot happen.
6. **New value `done by hand`** in `prepared_for` and `prepared_audit`, so `dev` and `status` show it and not `not decided`. I recommend: accept, with the 2-3 test.

## Answer

  1. a
  2. yes
  3. yes
  4. yes
  5. yes
  6. yes

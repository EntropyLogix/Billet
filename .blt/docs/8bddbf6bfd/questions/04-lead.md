## Question

B110, round 01, lead. Reports used: audit-2 (finished) and my own audit-lead. Gates pass; every contract point is done and tested, except one contract point that needs your decision.

Finding 2-1 (P3, I reproduced it): the contract says "Roles of blt-loop 1.4.4 keep working with this `blt`". The 1.4.4 roles say "V is its `Version:` line", but this `blt show` prints only a `Hash:` line (same value). `--if-version` and JSON `version` of the old roles still work. The release notes (`packaging/notes/v1.4.5.md`) repeat the claim without condition.

Choose one:

- A (my advice): change the contract point to: "Roles of blt-loop 1.4.4 keep working with this `blt`: their `--if-version` works, and they take V from the `Hash:` line." The developer changes the release notes to say the same. Reason: the installers put `blt` and blt-loop in place together, so a mix is rare, and the `Hash:` value is the same value.
- B: no contract change; the developer also prints the old `Version: HASH` line in text `blt show` for one release, hidden in the docs as the other old names. Cost: the old word stays visible in every `blt show` output.
- C: no contract change and no work: accept 2-1 as it is.

If A: do you approve this new contract text, so the lead runs `blt update B110` with it? (yes/no)

## Answer

A, tak

---
id: "4fd2a46bda"
number: 195
title: "Audit later rounds by kind, with a full round after a tail"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-17T16:01:37Z"
updated_at: "2026-12-17T16:01:37Z"
closed_at: null
release: null
claim_id: null
---

Later audit rounds check the previous decision and the fix, and look little past it. When a fix touches a path that has more cases, each round finds one new case next to the last fix, and the dev fixes only that case; fixes can break earlier ones (B190 rounds 03 to 05). The rule "judge the whole change; one finding for a kind of cases" is not in the role texts.

## Change

- Auditing rules (`loop/roles/auditing.md`), later rounds: for each fix in the previous decision, find its cause and check all cases of the same kind on that path, also the cases fixed in earlier rounds. A finding names the kind and lists its cases; one finding for one kind.
- Lead (`loop/roles/lead.md`): judge the change as a whole; join findings of one kind into one decision item.
- Dev (`loop/roles/dev.md`): fix the cause of a finding and all cases of its kind, not only the named case. The handoff names the kind and the tests that cover each case.
- Fuse in blt-loop (code): when the decisions of the two last rounds both have a P1 or P2 item, the next round is a full round. The header gives a `Round kind:` value that says so, and the auditing rules for a full round are the first-round rules (all cases of the list, a mutant for every contract point about behavior). blt-loop takes the counts from the decision files; no agent counts them.
- README: the round kinds and the fuse.

## Done when

- The three role texts have the rules above, in Basic English.
- A round after two rounds with P1 or P2 decision items gets the full round kind; a round after one such round, or after rounds with only P3 items, gets the later round kind. Tests cover both, and a reopened issue starts with a first round as now.
- The README names the full round and when it comes.
- The gates from the README pass.


## History

- 2026-12-17 16:01:37 UTC approved

## Notes


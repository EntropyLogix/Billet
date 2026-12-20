---
id: "4fd2a46bda"
number: 195
title: "Audit later rounds by kind, with a full round after a tail"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-17T16:01:37Z"
updated_at: "2026-12-20T05:06:41Z"
closed_at: "2026-12-18T00:22:51Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Add the round kind fuse and full round rules, use case group rules in the role texts and README, and cover the P3-only round in tests.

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
- 2026-12-17 23:47:55 UTC submitted for review by dev
  summary: round 01: round kind fuse, full round rules and role rules for kind audits
- 2026-12-18 00:04:11 UTC rework requested: round 01: see .blt/docs/4fd2a46bda/review/round-01/decision.md
- 2026-12-18 00:12:10 UTC submitted for review by dev
  summary: round 02: use case group term and test fuse after P3-only last decision
- 2026-12-18 00:22:51 UTC closed: accepted in round 02

## Notes

- 2026-12-18 00:01:08 UTC navigator: Final lead audit by Opus: the DeepSeek lead accepted; its report is now report 2 of round-01 (copy in tmp/night/final-B195-round-01). Opus decides.
- 2026-12-18 00:18:47 UTC navigator: Final lead audit by Opus: the DeepSeek lead accepted; its report is now report 2 of round-02 (copy in tmp/night/final-B195-round-02). Opus decides.
- 2026-12-18 00:22:51 UTC closer: code commits: f256e221324707631e2a9384e51fd07bec5770bb 010ebea3cce8de9c7703bf3834ccc45705f812bc
- 2026-12-20 05:06:41 UTC archivist: archive: summary written


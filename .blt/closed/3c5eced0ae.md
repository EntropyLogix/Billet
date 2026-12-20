---
id: "3c5eced0ae"
number: 198
title: "Check agent texts changed since v1.5.2 for Basic English"
status: closed
priority: 2
depends_on: ["027a195ef7", "8b56b8750b", "3118e0c4c3", "11a9f1496a"]
assignee: "dev"
defer_until: null
created_at: "2026-12-18T03:32:23Z"
updated_at: "2026-12-20T05:06:41Z"
closed_at: "2026-12-18T19:10:15Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Rewrote agent texts changed since v1.5.2 into Basic English and updated their tests; no behavior change.

Release 1.5.3 changes many texts that agents read, and most of the code was written by DeepSeek. AGENTS.md asks for Basic English in all such texts: few tokens, clear, one meaning.

## Change

- Read every text agents read that changed since tag v1.5.2: `loop/SKILL.md`, `loop/roles/*.md`, `loop/templates/*.md`, `src/instructions.rs`, and help, refusals and `Next:` lines in `src/*.rs` and `src/loop/*.rs`.
- Rewrite each sentence that is not Basic English, has more than one meaning, says the same thing twice, or uses more words than it needs. Keep the meaning; change no behavior.
- Make names of the same thing the same in all texts (for example gate, lead, extra auditor, round kind, stop).
- Update tests that check the changed text.

## Done when

- A list of the changed texts with what was changed is in this issue's documents.
- No behavior changes: the full test suite passes with only text changes in tests.
- The gates from the README pass.


## History

- 2026-12-18 03:32:23 UTC approved
- 2026-12-18 18:08:54 UTC submitted for review by dev
  summary: round 01: text-only rewrites of agent texts changed since v1.5.2; gates pass
- 2026-12-18 18:18:19 UTC rework requested: round 01: see .blt/docs/3c5eced0ae/review/round-01/decision.md
- 2026-12-18 18:28:04 UTC submitted for review by dev
  summary: round 02: D1-D6 done and agent texts swept again; gates pass
- 2026-12-18 18:35:25 UTC rework requested: round 02: see .blt/docs/3c5eced0ae/review/round-02/decision.md
- 2026-12-18 18:47:54 UTC submitted for review by dev
  summary: round 03: D1-D3 done, text only; gates pass
- 2026-12-18 18:55:32 UTC rework requested: round 03: see .blt/docs/3c5eced0ae/review/round-03/decision.md
- 2026-12-18 19:04:20 UTC submitted for review by dev
  summary: round 04: D1-D2 done, text only; gates pass
- 2026-12-18 19:10:15 UTC closed: accepted in round 04

## Notes

- 2026-12-18 18:08:54 UTC dev: flaky test loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream seen once; proposed as a new issue
- 2026-12-18 19:09:53 UTC person: accepted round 04 with no audit: Round 04 fixes round 03 D1 and D2 (P2 text only); checked by the navigator; audit cut to save Codex (run by the navigator with Adam's yes)
- 2026-12-18 19:10:15 UTC closer: code commits: 03e5e44707844b8d0b1637cae603e64e4f6fae71 a3c0512c55abc8f8dcfa6cc73b4667100fe068b0
- 2026-12-20 05:06:41 UTC archivist: archive: summary written


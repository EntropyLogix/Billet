---
id: "3c5eced0ae"
number: 198
title: "Check agent texts changed since v1.5.2 for Basic English"
status: open
priority: 2
depends_on: ["027a195ef7", "8b56b8750b", "3118e0c4c3", "11a9f1496a"]
assignee: null
defer_until: null
created_at: "2026-12-18T03:32:23Z"
updated_at: "2026-12-18T03:32:26Z"
closed_at: null
release: null
claim_id: null
---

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

## Notes


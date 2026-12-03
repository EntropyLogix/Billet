---
id: "8e6ffc"
number: 52
title: "Run blt start only when the workflow is not in context"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-02T12:37:39Z"
updated_at: "2026-12-03T20:44:22Z"
closed_at: "2026-12-02T13:22:25Z"
release: "1.3.1"
claim_id: null
---

## Closing Summary

> New AGENTS.md line runs blt start only when the workflow is not in context; check accepts old and new line; init replaces or removes the old line with exact byte rules; README and SPEC say the hook outputs memory

## Problem

The SessionStart hook puts the `blt start` workflow in the agent context. Then the agent reads the `AGENTS.md` line "run `blt start` before you begin" and runs it. The same text goes into the context a second time (about 600 tokens or more).

## Change

1. New fixed `AGENTS.md` line, the same with and without hooks:

   ```text
   This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): if the `blt` workflow is not already in your context, run `blt start` and follow its rules; if `blt` is missing, ask a person to install it.
   ```

2. `blt check` accepts the new line and the old line.
3. `blt init` replaces the old line with the new line. It changes no other bytes. If the file has the new line and the old line, `init` removes each old line with its line ending and changes no other bytes. A file with only the new line stays byte-for-byte.
4. The hook adds `memory.md` to its output, but README and SPEC say it reads no memory. Make README and SPEC match the code.
5. Update README, SPEC, the `AGENTS.md` of this repository, and the tests.

## Rules

Write all text for agents in simple Basic English: few tokens, clear, one meaning.

## Done when

- `blt init` writes the new line in a new project and replaces the old line in an old project.
- `blt init` removes the old line from a file that also has the new line.
- `blt check` reports no problem for the old line or the new line.
- README and SPEC say what the hook outputs, memory included.
- `cargo fmt`, `cargo clippy -D warnings` and the full test suite pass.



## History

- 2026-12-02 12:37:39 UTC approved
- 2026-12-02 12:42:01 UTC submitted for review by dev
  summary: round 01: new AGENTS.md line for hook and no-hook clients; check accepts old line; init replaces it; docs say hook includes memory
- 2026-12-02 12:52:47 UTC rework requested: round 01: see .blt/docs/8e6ffc/review/round-01/decision.md
- 2026-12-02 12:54:35 UTC submitted for review by dev
  summary: round 02: init removes old AGENTS.md line when new line is present; tests for LF/CRLF; README and SPEC state the rule
- 2026-12-02 12:59:06 UTC rework requested: round 02: see .blt/docs/8e6ffc/review/round-02/decision.md
- 2026-12-02 13:01:50 UTC submitted for review by dev
  summary: round 03: one rule for old line in check, replace and remove; trailing \r characters ignored; exact-byte tests
- 2026-12-02 13:15:22 UTC rework requested: round 03: see .blt/docs/8e6ffc/review/round-03/decision.md
- 2026-12-02 13:18:09 UTC submitted for review by dev
  summary: round 04: tests for exact match of old and current line (OLD extra, NEW extra); mutants M7, M10, M11 fail
- 2026-12-02 13:22:25 UTC closed: accepted in round 04

## Notes

- 2026-12-02 12:41:38 UTC dev: found B53 (proposed): the workflow text itself says 'Run blt start', so the hook payload can still cause a second run
- 2026-12-02 12:52:36 UTC lead: contract changed with the person's approval: init removes the old line when the new line is also present
- 2026-12-03 20:44:22 UTC archivist: archive: summary written


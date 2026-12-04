---
id: "0ca2dd"
number: 60
title: "Show the issues an issue blocks in blt show"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-02T14:20:09Z"
updated_at: "2026-12-04T05:22:24Z"
closed_at: "2026-12-02T15:16:07Z"
release: "1.4.0"
claim_id: null
---

## Closing Summary

> blt show now lists the issues that an issue blocks.

## Problem

Dependencies are stored only on the waiting issue (`depends_on`). `blt show ID` does not show which issues wait for ID, for example a release issue. The person must read other issues to see this.

## Change

`blt show ID` shows a `Blocks:` line with the IDs of all issues whose `depends_on` has ID, in any status. The line is computed when the command runs; it is not stored in the file. `blt show --json` has the same list in a `blocks` field. With no such issues, show no line and an empty list. The MCP tool gives the same data. Update SPEC.md and README.md.

## Done when

- `blt show` and `blt show --json` list the waiting issues of ID.
- No issue file changes.
- `cargo fmt`, `cargo clippy -D warnings` and the full test suite pass.


## History

- 2026-12-02 14:20:09 UTC approved
- 2026-12-02 15:07:56 UTC submitted for review by dev
  summary: round 01: Blocks line and blocks JSON field in show, with test and docs
- 2026-12-02 15:10:31 UTC rework requested: round 01: see .blt/docs/0ca2dd/review/round-01/decision.md
- 2026-12-02 15:12:29 UTC submitted for review by dev
  summary: round 02: test checks number order every run; README paragraph wrapped
- 2026-12-02 15:16:07 UTC closed: accepted in round 02

## Notes

- 2026-12-02 15:05:50 UTC supervisor: preparation: designer not needed, architect not needed: the description fixes the visible output (Blocks: line, blocks field); the work is small and clear
- 2026-12-04 05:22:24 UTC archivist: archive: summary written


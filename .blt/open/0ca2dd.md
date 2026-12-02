---
id: "0ca2dd"
number: 60
title: "Show the issues an issue blocks in blt show"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-02T14:20:09Z"
updated_at: "2026-12-02T14:20:09Z"
closed_at: null
release: null
claim_id: null
---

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

## Notes


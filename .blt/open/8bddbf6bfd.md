---
id: "8bddbf6bfd"
number: 110
title: "Name the issue hash Hash, not Version"
status: open
priority: 0
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-06T07:25:53Z"
updated_at: "2026-12-06T07:25:53Z"
closed_at: null
release: null
claim_id: null
---

`blt show` prints `Version: HASH` and `blt update` takes `--if-version HASH` (B99, release 1.4.4). The word "version" already means the program version (`blt --version`) and the release of an issue (`--release`, `blt release`), so people and agents can mix them up.

## Change

- `blt show` prints `Hash: HASH`, and its JSON has the same value under `hash`.
- `blt update` takes `--if-hash HASH`. A refusal and its `Next:` use the new words.
- `--if-version` and the JSON key `version` stay for one release as hidden old names: they work as before, they are not in the help, and the docs name them only in the release notes. Roles of blt-loop 1.4.4 keep working with this `blt`.
- Every text that names the old words uses the new ones: `src/` (help, messages, `src/instructions.rs`, MCP argument), `loop/` (roles, templates, `loop/README.md`), README and SPEC.
- Release notes for 1.4.5 say the new names and that the old ones go away in a later release.

## Done when

- Tests cover `Hash:` in text, `hash` in JSON, `--if-hash` write and refusal, the old `--if-version` still working, and no old word in help or role texts.
- The gates from the README pass.


## History

- 2026-12-06 07:25:53 UTC approved

## Notes


---
id: "8bddbf6bfd"
number: 110
title: "Name the issue hash Hash, not Version"
status: closed
priority: 0
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-06T07:25:53Z"
updated_at: "2026-12-09T14:40:45Z"
closed_at: "2026-12-06T11:56:43Z"
release: "1.5.0"
claim_id: null
---

## Closing Summary

> The loop notes now say that blt-loop 1.4.4 roles keep working: --if-version works and V comes from the Hash line.

`blt show` prints `Version: HASH` and `blt update` takes `--if-version HASH` (B99, release 1.4.4). The word "version" already means the program version (`blt --version`) and the release of an issue (`--release`, `blt release`), so people and agents can mix them up.

## Change

- `blt show` prints `Hash: HASH`, and its JSON has the same value under `hash`.
- `blt update` takes `--if-hash HASH`. A refusal and its `Next:` use the new words.
- `--if-version` and the JSON key `version` stay for one release as hidden old names: they work as before, they are not in the help, and the docs name them only in the release notes. Roles of blt-loop 1.4.4 keep working with this `blt`: their `--if-version` works, and they take V from the `Hash:` line.
- Every text that names the old words uses the new ones: `src/` (help, messages, `src/instructions.rs`, MCP argument), `loop/` (roles, templates, `loop/README.md`), README and SPEC.
- Release notes for 1.4.5 say the new names and that the old ones go away in a later release.

## Done when

- Tests cover `Hash:` in text, `hash` in JSON, `--if-hash` write and refusal, the old `--if-version` still working, and no old word in help or role texts.
- The gates from the README pass.


## History

- 2026-12-06 07:25:53 UTC approved
- 2026-12-06 07:30:35 UTC submitted for review by dev
  summary: round 01: issue hash named Hash (--if-hash, hash); old names hidden; notes v1.4.5
- 2026-12-06 11:51:26 UTC rework requested: round 01: see .blt/docs/8bddbf6bfd/review/round-01/decision.md
- 2026-12-06 11:52:25 UTC submitted for review by dev
  summary: round 02: release notes say how roles of blt-loop 1.4.4 keep working (D1)
- 2026-12-06 11:56:43 UTC closed: accepted in round 02

## Notes

- 2026-12-06 07:26:56 UTC supervisor: preparation: designer not needed, architect not needed, contract audit not needed: the person wrote the contract; it names every visible change (Hash:, hash, --if-hash, hidden old names, release notes); the work is clear rename work
- 2026-12-06 11:51:17 UTC lead: contract changed with the person's approval: 1.4.4 roles keep working: their --if-version works, and they take V from the Hash: line


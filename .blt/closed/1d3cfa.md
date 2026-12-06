---
id: "1d3cfa"
number: 96
title: "Use ten-character keys for new issues"
status: closed
priority: 0
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-05T18:12:47Z"
updated_at: "2026-12-06T05:49:04Z"
closed_at: "2026-12-05T19:48:33Z"
release: "1.4.4"
claim_id: null
---

## Closing Summary

> Use ten-character keys for new issues; six-character keys stay valid, tests and 1.4.4 notes added

A key is six hex digits (about 9.5 million values). `add` checks local collisions under the lock, but copies of the registry in forks make keys on their own, and two copies can make the same key. With 1000 issues made in different copies, the chance of a collision is about 5%. When people send issues from forks (B95), this becomes a real risk.

## Change

- New issues get a ten-character key: lowercase hex, starts with a digit, has at least one letter. The rest of the key rules stay.
- Six-character keys stay valid everywhere: file names, `.blt/docs/KEY/`, `depends_on`, commands that take a key. No existing file is renamed.
- `blt check`, `show`, `list` and the other commands accept both lengths. A key of any other length is invalid, as now.
- An older `blt` that reads a ten-character key must not lose data: find what 1.4.x does with such a file, and write it in the release notes, with the version that is needed.
- SPEC, README and the help text say the new rule.

## Done when

- Tests cover a new key of ten characters, a registry with both lengths, `depends_on` with both lengths, and a key of a wrong length.
- The gates from the README pass.


## History

- 2026-12-05 18:12:47 UTC approved
- 2026-12-05 18:24:05 UTC submitted for review by dev
  summary: round 01: ten-character keys for new issues, six-character keys stay valid, tests, docs, release notes
- 2026-12-05 18:29:07 UTC rework requested: round 01: see .blt/docs/1d3cfa/review/round-01/decision.md
- 2026-12-05 18:31:51 UTC submitted for review by dev
  summary: round 02: release notes for 1.4.4, test for the full 40-bit key space, wrapped docs
- 2026-12-05 19:43:02 UTC rework requested: round 02: see .blt/docs/1d3cfa/review/round-02/decision.md
- 2026-12-05 19:44:25 UTC submitted for review by dev
  summary: round 03: test of all ten key positions, notes warn about the old check hint
- 2026-12-05 19:48:33 UTC closed: accepted in round 03

## Notes

- 2026-12-05 18:18:57 UTC supervisor: preparation: designer not needed, architect not needed, contract audit not needed: the person wrote a clear contract; the change is the key format, with no new user interface
- 2026-12-05 18:20:00 UTC owner: The release is 1.4.4, not 1.5. Release notes for 1.4.4 must say: a registry with ten-character keys needs blt 1.4.4 or later; say what older versions do with such a file.


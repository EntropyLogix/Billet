---
id: "1d3cfa"
number: 96
title: "Use ten-character keys for new issues"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-05T18:12:47Z"
updated_at: "2026-12-05T18:12:47Z"
closed_at: null
release: null
claim_id: null
---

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

## Notes


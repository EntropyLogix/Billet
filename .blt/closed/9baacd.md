---
id: "9baacd"
number: 76
title: "Let blt-loop config show the current settings"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-03T19:26:22Z"
updated_at: "2026-12-04T05:23:45Z"
closed_at: "2026-12-03T19:37:44Z"
release: "1.4.0"
claim_id: null
---

## Closing Summary

> Add config --show to print the loop mode, file, invoke, role rows per profile and problems; the config header shows the same block; other arguments are refused with the usage

## Problem

`blt-loop config` shows only a short line about the loop file: `invoke`, the profile names and the default. To see the agent, model and effort of each role, the person must ask the configurator or read `loop.json`.

## Change

- New form `blt-loop config --show`. It prints the settings that `work` uses to stdout and exits 0, also when there are problems. It starts no role, claims nothing and writes nothing. It works with every `invoke` value.
- Output, in this order (exact texts and mock-ups: `.blt/docs/9baacd/design.md`):
  - `Loop mode:` as now, with its problems as now;
  - `Loop file: PATH`, or `Loop file: PATH (does not exist)`;
  - `Invoke: VALUE`; `off (not set)` when the key is missing; `off (the loop file is not valid)` when the file has problems;
  - for each profile, in the order of the file: `Profile NAME`, with ` (default)` for the default; then one row for each role in the form `work` prints now: `  %-10s AGENT, MODEL, EFFORT`, `default model` / `default effort` for an empty value, roles `designer`, `architect`, `dev`, `lead`, `audit-2`..., `closer`;
  - no loop file, or no `"supervisor"` key: no profile rows, the line `Profile: none: work runs every role in the agent of its own session, with that agent's default model and effort`;
  - a file with problems: no profile rows, the line `Profile: none: work refuses the file until its problems are corrected`;
  - `Problems: none`, or `Problems:` and one `  - TEXT` line for each problem of the loop file, with the texts `work` uses. When the file has no such problems, also the agent problems that `work` checks (not on PATH, no blt-loop skill), for every agent a profile names.
- The header of `blt-loop config` shows the same block, from `Loop file:` to `Problems:`, in place of today's `Loop file:` line.
- Other arguments: refusal `usage: blt-loop config [--show]`, exit 2.

## Docs

`loop/README.md`, the usage in `loop/bin/loop` and the syntax in `loop/SKILL.md` (`description`, `argument-hint`): `config [--show]`. Usage text in the design document. Basic English.

## Done when

- Tests show the exact `config --show` output for: no loop file, a file with one profile, a file with two profiles and a default, a file with a problem in the file, a valid file with an agent problem, a file without `"supervisor"`.
- The exit code is 0 in all these tests.
- `config --show` writes no file (tested).
- The `config` header has the same block (tested).
- `config X` is refused with the new usage (tested).
- `loop_shows_people_only_the_usage_forms` passes with the new form.
- The gates from the README pass.


## History

- 2026-12-03 19:26:22 UTC approved
- 2026-12-03 19:32:24 UTC submitted for review by dev
  summary: round 01: config --show prints mode, loop file, invoke, role rows of each profile and problems; config header shows the same
- 2026-12-03 19:34:56 UTC rework requested: round 01: see .blt/docs/9baacd/review/round-01/decision.md
- 2026-12-03 19:36:11 UTC submitted for review by dev
  summary: round 02: config with one empty argument is refused with the usage, exit 2; test added
- 2026-12-03 19:37:44 UTC closed: accepted in round 02

## Notes

- 2026-12-03 19:27:00 UTC supervisor: preparation: designer needed, architect not needed, contract audit not needed: new output the person sees; the work is clear and not large
- 2026-12-03 19:29:31 UTC designer: design ready: config --show prints loop mode, loop file, invoke, role rows of each profile and problems; config header shows the same
- 2026-12-04 05:23:45 UTC archivist: archive: summary written


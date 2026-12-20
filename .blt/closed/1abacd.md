---
id: "1abacd"
number: 103
title: "Make role sessions end with one short line"
status: closed
priority: 2
depends_on: ["50887669ec"]
assignee: "dev"
defer_until: null
created_at: "2026-12-05T20:30:13Z"
updated_at: "2026-12-20T05:01:01Z"
closed_at: "2026-12-17T06:06:16Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Supervised role sessions end with one English line and Codex role sessions get low verbosity and no reasoning summary; B98 report B103 shows no sessions yet, so no before/after output token comparison

A role session that the supervisor starts ends with a long chat message in the person's language (for example a list of changes after the handoff). Nobody reads it: the supervisor reads only `session wait` and `blt-loop status`, and the log is read only after a failure. These are output tokens for nothing.

## Change

- A role started by `blt-loop session start` ends with one line in English, for example `Done: handoff written. Next: ...`, and no summary. Its documents (handoff, reports, decision, design, architecture) do not change. Questions to the person stay in the person's language.
- A role that a person starts by hand (`/blt-loop dev ID`) works as now.
- Codex role sessions get `-c model_verbosity="low"` and `-c model_reasoning_summary="none"`, if the Codex version takes them.
- Use the report of B98 to compare output tokens of a role before and after, and write the result in the closing summary.

## Done when

- Tests show the role text for supervised and hand-started roles, and the Codex flags in the command line.
- The gates from the README pass.


## History

- 2026-12-13 20:36:44 UTC approved
- 2026-12-17 05:18:49 UTC submitted for review by dev
  summary: round 01: supervised roles end with one English line; Codex flags in command line; gates pass
- 2026-12-17 05:49:53 UTC rework requested: round 01: see .blt/docs/1abacd/review/round-01/decision.md
- 2026-12-17 05:56:12 UTC submitted for review by dev
  summary: round 02: fix D1 supervised last-message rule and update prompt snapshots
- 2026-12-17 06:06:16 UTC closed: accepted in round 02

## Notes

- 2026-12-17 06:06:16 UTC closer: code commits: 93898d97c3110081d13607cabb3a573c08107a97 a14204399697bc55e11a4552b515748dbdb1232b
- 2026-12-20 05:01:01 UTC archivist: archive: summary written


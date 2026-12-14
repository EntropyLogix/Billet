---
id: "1abacd"
number: 103
title: "Make role sessions end with one short line"
status: open
priority: 2
depends_on: ["50887669ec"]
assignee: null
defer_until: null
created_at: "2026-12-05T20:30:13Z"
updated_at: "2026-12-13T20:36:44Z"
closed_at: null
release: null
claim_id: null
---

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

## Notes


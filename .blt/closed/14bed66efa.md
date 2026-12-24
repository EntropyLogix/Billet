---
id: "14bed66efa"
number: 275
title: "Show the chapters of the shared notebook at the navigator start"
status: closed
priority: 3
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-22T20:25:50Z"
updated_at: "2026-12-24T03:31:18Z"
closed_at: "2026-12-22T22:24:31Z"
release: "1.5.7"
claim_id: null
---

## Closing Summary

> List open shared notebook chapters with summaries and read command at navigator start.

What is wrong: the navigator start shows the shared notes, but not which chapters the shared notebook has. A navigator does not learn that there is more to read.

What must change: the shared part of the start lists the open chapters, each with its name and summary on one line, and the command that reads one. With no chapters it prints nothing about them. The text of the chapters is not printed.

Done when: tests cover no chapter, two chapters and a closed chapter (not listed); snapshots and documentation are updated; the README gates pass.


## History

- 2026-12-22 20:25:50 UTC approved
- 2026-12-22 21:12:32 UTC submitted for review by dev
  summary: round 01: list open shared notebook chapters at navigator start
- 2026-12-22 21:25:58 UTC rework requested: round 01: see .blt/docs/14bed66efa/review/round-01/decision.md
- 2026-12-22 21:32:46 UTC submitted for review by dev
  summary: round 02: keep shared section on bad chapter about, fix list order, strengthen tests
- 2026-12-22 22:24:31 UTC closed: accepted in round 02

## Notes

- 2026-12-22 22:24:31 UTC closer: code commits: 56e169c203b51ee4d90616a48d2c87de3a94c5d5 8da004800327485ec4a045bfc84ed4d11353064f
- 2026-12-24 03:31:18 UTC archivist: archive: summary written


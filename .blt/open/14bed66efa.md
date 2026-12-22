---
id: "14bed66efa"
number: 275
title: "Show the chapters of the shared notebook at the navigator start"
status: claimed
priority: 3
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-22T20:25:50Z"
updated_at: "2026-12-22T20:54:51Z"
closed_at: null
release: null
claim_id: "3b7d2545948406480d0007d248ecf8e1"
---

What is wrong: the navigator start shows the shared notes, but not which chapters the shared notebook has. A navigator does not learn that there is more to read.

What must change: the shared part of the start lists the open chapters, each with its name and summary on one line, and the command that reads one. With no chapters it prints nothing about them. The text of the chapters is not printed.

Done when: tests cover no chapter, two chapters and a closed chapter (not listed); snapshots and documentation are updated; the README gates pass.


## History

- 2026-12-22 20:25:50 UTC approved

## Notes


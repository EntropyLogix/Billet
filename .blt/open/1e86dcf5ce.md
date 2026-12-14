---
id: "1e86dcf5ce"
number: 139
title: "Check local issue numbers before receive"
status: open
priority: 2
depends_on: ["50887669ec"]
assignee: null
defer_until: null
created_at: "2026-12-08T17:07:41Z"
updated_at: "2026-12-13T20:36:44Z"
closed_at: null
release: null
claim_id: null
---

B134 checks local changes by issue key and path. A local issue added before receive can have the same number as a new issue from a fork, with a different key and file. Git can fast-forward, but blt check then finds a duplicate. B126 covers number changes during receive; this case starts before the hold.

Check numbers already in the local registry before taking a pull request with a new issue. Do not leave two issues with the same number. Test with a new local issue added before receive starts.

## History

- 2026-12-13 20:36:44 UTC approved

## Notes


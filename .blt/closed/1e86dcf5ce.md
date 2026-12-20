---
id: "1e86dcf5ce"
number: 139
title: "Check local issue numbers before receive"
status: closed
priority: 2
depends_on: ["50887669ec"]
assignee: "dev"
defer_until: null
created_at: "2026-12-08T17:07:41Z"
updated_at: "2026-12-20T05:01:48Z"
closed_at: "2026-12-16T21:50:13Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Receive now stops when a pull request adds a new issue whose number is already used in the local registry.

B134 checks local changes by issue key and path. A local issue added before receive can have the same number as a new issue from a fork, with a different key and file. Git can fast-forward, but blt check then finds a duplicate. B126 covers number changes during receive; this case starts before the hold.

Check numbers already in the local registry before taking a pull request with a new issue. Do not leave two issues with the same number. Test with a new local issue added before receive starts.

## History

- 2026-12-13 20:36:44 UTC approved
- 2026-12-16 21:39:26 UTC submitted for review by dev
  summary: round 01: stop receive when a new issue number is already used in the local registry
- 2026-12-16 21:50:13 UTC closed: accepted in round 01

## Notes

- 2026-12-16 21:50:13 UTC closer: code commits: cb21ae31777bd72fba53d7643d23967d16d0a418 07726457aeb8fa9d06f05b28b6b25e65c552e65d
- 2026-12-20 05:01:48 UTC archivist: archive: summary written


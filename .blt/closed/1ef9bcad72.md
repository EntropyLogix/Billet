---
id: "1ef9bcad72"
number: 187
title: "Make the number hold atomic at acquire"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-16T21:17:52Z"
updated_at: "2026-12-20T05:04:19Z"
closed_at: "2026-12-17T05:14:24Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Make hold::acquire create the hold atomically and stop on a left-behind hold, with tests and docs

hold::acquire checks the state, then writes the file. Two runs that start together can both pass; then the first run loses its hold on Drop. Found in B126 (lead-3), not reproduced. Change: make the create atomic (create new file, fail if it exists). Done when: a test starts two acquires together and one refuses.

## History

- 2026-12-17 04:48:01 UTC approved
- 2026-12-17 04:51:56 UTC submitted for review by dev
  summary: round 01: atomic hold create with concurrent acquire test
- 2026-12-17 05:04:36 UTC rework requested: round 01: see .blt/docs/1ef9bcad72/review/round-01/decision.md
- 2026-12-17 05:07:18 UTC submitted for review by dev
  summary: round 02: cover left-behind hold stop and document it
- 2026-12-17 05:14:24 UTC closed: accepted in round 02

## Notes

- 2026-12-17 05:04:36 UTC lead: lead-2 accepted: hold::acquire uses fs::hard_link, so the registry file system must support hard links
- 2026-12-17 05:14:24 UTC closer: code commits: fc2df8f812fceebbf282dcd314b2cf689a98fa63 95dae47463d99517902a87bead0858ab958a901f
- 2026-12-20 05:04:19 UTC archivist: archive: summary written


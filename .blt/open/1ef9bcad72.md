---
id: "1ef9bcad72"
number: 187
title: "Make the number hold atomic at acquire"
status: proposed
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-16T21:17:52Z"
updated_at: "2026-12-16T21:17:52Z"
closed_at: null
release: null
claim_id: null
---

hold::acquire checks the state, then writes the file. Two runs that start together can both pass; then the first run loses its hold on Drop. Found in B126 (lead-3), not reproduced. Change: make the create atomic (create new file, fail if it exists). Done when: a test starts two acquires together and one refuses.

## History

## Notes


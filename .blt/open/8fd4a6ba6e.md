---
id: "8fd4a6ba6e"
number: 145
title: "Show when the receive registry check times out"
status: open
priority: 2
depends_on: ["50887669ec"]
assignee: null
defer_until: null
created_at: "2026-12-08T19:46:03Z"
updated_at: "2026-12-13T20:36:44Z"
closed_at: null
release: null
claim_id: null
---

In `receive_check_registry` in `loop/bin/loop`, `cr_rc=$?` reads the exit status after an `if` with no `else`. When `blt check` exits 124, the `if` returns 0, so `receive` gives a check failure instead of the time limit message. Save the failed command status inside `else`. Test that exit 124 gives the time limit message and does not merge or push.

## History

- 2026-12-13 20:36:44 UTC approved

## Notes


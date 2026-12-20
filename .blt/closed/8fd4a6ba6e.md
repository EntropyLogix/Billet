---
id: "8fd4a6ba6e"
number: 145
title: "Show when the receive registry check times out"
status: closed
priority: 2
depends_on: ["50887669ec"]
assignee: "dev"
defer_until: null
created_at: "2026-12-08T19:46:03Z"
updated_at: "2026-12-20T05:01:48Z"
closed_at: "2026-12-16T21:56:03Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Add a receive test that exit 124 shows the time limit message and does not merge or push.

In `receive_check_registry` in `loop/bin/loop`, `cr_rc=$?` reads the exit status after an `if` with no `else`. When `blt check` exits 124, the `if` returns 0, so `receive` gives a check failure instead of the time limit message. Save the failed command status inside `else`. Test that exit 124 gives the time limit message and does not merge or push.

## History

- 2026-12-13 20:36:44 UTC approved
- 2026-12-16 21:39:27 UTC submitted for review by dev
  summary: round 01: test receive registry check timeout; Rust port already handles exit 124
- 2026-12-16 21:56:03 UTC closed: accepted in round 01

## Notes

- 2026-12-16 21:56:03 UTC closer: code commits: e61278991950b8dc9dfaf4c569a6e67f7069f7f1 3795ba371b88e797759cd5532e4f0c4092c9761f
- 2026-12-20 05:01:48 UTC archivist: archive: summary written


---
id: "87ab6d2dae"
number: 181
title: "Stop a new-group test child on billet-mac in output_with_limit"
status: closed
priority: 1
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-16T14:46:25Z"
updated_at: "2026-12-20T05:03:43Z"
closed_at: "2026-12-17T05:12:27Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Run output_with_limit commands in a new session and stop new-group children by session ID.

## Problem

`output_with_limit_stops_child_that_keeps_stdout_open` (`tests/cli.rs`, from B164) fails on billet-mac (Mac arm64) 5 of 5 runs: `hanging output did not finish within 500ms` (`tests/cli.rs:388`) and `new group: child N survived the timeout` (`tests/cli.rs:35418`). It passes on macos-latest in CI (run 49814552874), Linux and Windows. Log: Billet `tmp/remote/billet-mac-20261216-154025.log`.

## Change

Find why the cleanup does not stop a child in a new process group on that Mac, and fix the test harness so the case passes there. Keep the case.

## Done when

1. The test passes 5 of 5 runs on billet-mac (`tmp/remote-test.sh billet-mac WORKTREE`), and still passes in CI on all three systems.
2. The handoff gives the cause.
3. The gates from the README pass.


## History

- 2026-12-16 14:49:22 UTC approved
- 2026-12-17 04:59:22 UTC submitted for review by dev
  summary: round 01: kill new-group test children by session on macOS
- 2026-12-17 05:12:27 UTC closed: accepted in round 01

## Notes

- 2026-12-17 05:12:27 UTC closer: code commits: a3c68bd71859fba210965bcf12a89648cb95888e 30570c378301884cec3878facec7e84d6b2beb74
- 2026-12-20 05:03:43 UTC archivist: archive: summary written


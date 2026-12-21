---
id: "9cddf9c38e"
number: 240
title: "Make the cruise end retry output test stable on macOS"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-21T06:05:01Z"
updated_at: "2026-12-21T15:02:22Z"
closed_at: "2026-12-21T07:15:28Z"
release: "1.5.5"
claim_id: null
---

## Closing Summary

> Shut down stdout write side in loop_cruise_end_retry_and_second_reader and format stderr with Debug

## Problem

On billet-mac, the full `cargo test --locked` at 7b30a1d failed one test: tests/cli.rs `loop_cruise_end_retry_and_second_reader`, at line 23529: "the failed output write succeeded" (stderr empty). The command `navigate cruise` with stdout on a Unix socket whose peer is closed ended with success. Run alone, the test passed 21 of 21 times. Log: tmp/remote/billet-mac-20261221-065537.log. Linux and Windows pass.

## Change

1. Find why the command can end with success under load: no write to stdout, a write that does not fail, or another cause. Show the cause in the handoff.
2. If the code has a fault (a failed output write is lost), fix the code. If only the test is wrong, make the test sure of a failed write, without a sleep.

## Done when

- The cause is named with proof.
- The test passes in a full `cargo test --locked` on billet-mac, and on Linux.
- The README gates pass.


## History

- 2026-12-21 06:05:36 UTC approved
- 2026-12-21 06:43:02 UTC submitted for review by dev
  summary: round 01: shut down stdout write side in loop_cruise_end_retry_and_second_reader
- 2026-12-21 06:51:05 UTC rework requested: round 01: see .blt/docs/9cddf9c38e/review/round-01/decision.md
- 2026-12-21 07:02:13 UTC submitted for review by dev
  summary: round 02: record billet-mac full test and inherited-peer probe evidence for D1
- 2026-12-21 07:15:28 UTC closed: accepted in round 02

## Notes

- 2026-12-21 06:36:02 UTC navigator: preparation: designer not needed, architect not needed, contract audit not needed, auditors lead: Navigator under decision 366 (prepare: lead only): small, clear contract.
- 2026-12-21 07:00:55 UTC navigator: D1 evidence, run by the navigator on billet-mac: (1) full cargo test --locked on the B240 worktree: exit 0, 963 passed, 0 failed; log tmp/remote/billet-mac-20261221-075137.log (main checkout). (2) Probe tmp/b240-probe/probe.rs (main checkout) on billet-mac: leaked peer, drop only: write Ok(()); shutdown(Write) then drop: Err BrokenPipe (os 32). Dev: put these in the handoff for D1; no new code. A dev session cannot reach billet-mac.
- 2026-12-21 07:00:55 UTC navigator: changes needed round 01: rework: Navigator under decision 320: lead advice, no contract change; billet-mac evidence is in a navigator note on B240.
- 2026-12-21 07:15:28 UTC closer: code commits: 3b1e40d750c1dc45b71fad9a5063c5896d18740d 6fa8b80a20d9fc85839fc355da00832977bef6c9
- 2026-12-21 15:02:22 UTC archivist: archive: summary written


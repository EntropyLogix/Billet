---
id: "9cddf9c38e"
number: 240
title: "Make the cruise end retry output test stable on macOS"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-21T06:05:01Z"
updated_at: "2026-12-21T06:05:36Z"
closed_at: null
release: null
claim_id: null
---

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

## Notes


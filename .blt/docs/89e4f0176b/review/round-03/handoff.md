# Handoff: B236, round 03

## Summary

Fixed the two findings from round 02:

1. The cruise driver passes its saved run ID to developer preparation. Preparation no longer reads the run kind or run ID from the issue state after the driver drops the issue lock.
2. Developer preparation takes the cruise end lock before its run check and holds it through the claim or claim transfer and the worktree and handoff writes. It returns before any write if the old run is gone, and it no longer undoes a claim by role name.

## Changes

- `src/loop/engine/driver.rs`: `start_named_role` passes the driver's saved cruise run ID to `prepare_engine_role`.
- `src/loop/session.rs`: `prepare_engine_role` and `prepare_dev` take the run ID as a parameter; `prepare_dev` sets `BLT_LOOP_PREPARE_RUN_ID` from it and adds the test gate `BLT_LOOP_TEST_DEV_PREPARE_GATE` at `dev-prepare.lock`.
- `src/loop/review_role.rs`: `dev` holds one `hold_cruise_run` guard from before the claim or claim transfer through the worktree and handoff writes; removed the second check and the claim rollback by role name.
- `tests/cli.rs`: extended the old preparation test to both new cruise and new work runs with a later claim by `dev`; added the end lock and blocked removal checks; moved existing claim-pause preparation tests to the `dev-prepare.lock` gate so the end lock is not held during their setup.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): pass the driver run ID to preparation | `tests/cli.rs:24017` (`loop_cruise_old_driver_prepare_leaves_the_new_run`): pauses old preparation at `dev-prepare.lock` via `BLT_LOOP_TEST_DEV_PREPARE_GATE`, finishes the old cruise, then starts the same issue in a new cruise or a new work run with no driver. After release it asserts the old driver exits `0`, the issue is `claimed` by `dev`, the later `claim_id` is the same, the `blt` trace has no `claim` or `unclaim` call, no worktree, no handoff, no session, and the new run ID or work kind is unchanged. Source: `src/loop/session.rs:1166`, `src/loop/engine/driver.rs:1846`. |
| D2 (lead-2): hold the cruise end lock through claim and writes | `tests/cli.rs:24169` (`loop_cruise_old_driver_prepare_holds_the_run_lock_for_claim`): pauses `blt claim` with the claim wait script, then asserts `cruise.end.lock` `try_lock` returns `WouldBlock`. On Linux it starts `navigate cruise stop` with lock observation and waits for `nav-blocked`, then creates a later claim by `dev`, releases the claim wait, and asserts the stop succeeds with `Stopped:` after release and the later `claim_id` stays the same. Source: `src/loop/review_role.rs:773`. |
| D1 and D2 full case group: old preparation on a gone or replaced run | Preparations for both new cruise and new work runs are covered by `tests/cli.rs:24017`; claim in progress is covered by `tests/cli.rs:24169`; no role-name rollback is covered by the unchanged later `claim_id` in both tests. Existing preparation-pause tests now use the `dev-prepare.lock` gate: `tests/cli.rs:69041` (`loop_engine_cruise_stop_while_role_starts_starts_no_session`), `tests/cli.rs:69669` (`loop_engine_role_start_reads_issue_again_after_preparation`), `tests/cli.rs:71042` (`loop_cruise_change_while_engine_prepares_start`). |
| Round 01 D1 and D2 tests still pass | Full suite passed, including `loop_cruise_failed_events_read_keeps_the_end` and `loop_cruise_old_answer_starts_no_new_driver`. |
| Normal start, add, answer, stop and end print the same | `cargo test --locked --offline --quiet --test cli loop_cruise`: 92 passed. Full suite passed. |
| No new lock or state file | Uses the existing cruise end lock through `hold_cruise_run` and the existing run ID. Only a test gate env name was added. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0
- `cargo test --locked --offline --quiet`: exit 0 (14 lib, 79 bin, 884 cli passed / 1 ignored, 23 loop_prompts)
- `cargo test --locked --offline --quiet --test cli loop_cruise`: 92 passed
- `git diff --check`: exit 0
- `blt-loop fingerprint`: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff e13fb2a376b6 untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b236
Branch: b236-keep-a-cruise-answer-start-and-end-in-their-own-run
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff e13fb2a376b6 untracked e69de29bb2d1

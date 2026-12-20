# Handoff: B236, round 02

## Summary

Fixed the three findings from round 01:

1. A live cruise read that sees `end` no longer saves an offset past the end text. If the strict end read then fails, the retry still shows the end once and signals once.
2. `answer` saves the run kind and run ID under the issue lock. It chooses the driver and the `Next:` line from that saved kind. A gone cruise starts no driver, also when the same issue is now in a work run.
3. Developer preparation carries the cruise run ID. It checks run ownership before the claim writes and again after the claim, before the worktree and handoff writes. If the run is gone, it restores the claim and writes no worktree, handoff or role.

## Changes

- `src/loop/engine.rs`: added `ConsumedInRun` with `ended`; `consume_in_run` reads the end state under the run lock and skips the offset write when `end` exists; `consume_events_strict` does not save the offset; added `hold_cruise_run`.
- `src/loop/cruise.rs` and `src/loop/engine.rs`: both cruise wait loops ignore the redundant live batch when the run has ended and let `take_cruise_end` read from the old offset.
- `src/loop/answer.rs`: saved `run_kind` with the run ID before the unlock; used it for the driver choice and the `Next:` line.
- `src/loop/session.rs`: passed the cruise run ID to `blt-loop dev` preparation as `BLT_LOOP_PREPARE_RUN_ID`.
- `src/loop/review_role.rs`: held the cruise run lock across the claim check, worktree and handoff writes; restored the previous claim when the run is gone after the claim.
- `src/loop/engine/driver.rs`: checked run ownership before releasing the issue lock for preparation.
- `tests/cli.rs`: extended the answer test and the end read test; added the old preparation test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1) Keep the end text on a late read failure | `tests/cli.rs:24172` helper `late_failed_events_read_keeps_the_end`, called by `tests/cli.rs:24256` (`loop_cruise_failed_events_read_keeps_the_end`): live reader pauses before take, run finishes, reader pauses at the third `cruise.events.guard` lock, `events` moves away; asserts exit `2`, path in stderr, no bell, `end` and run stay. Restore asserts retry prints `Run ended: 1 issue: 0 closed, 1 stopped` once (`tests/cli.rs:24242`), `id`, `Next: none`, one bell, run removed. With `consume_in_run` saving the offset as before, the test fails at `tests/cli.rs:24242`. |
| D2 (lead-2) Keep a cruise answer with its original run | `tests/cli.rs:23678` (`loop_cruise_old_answer_starts_no_new_driver`): three swap cases (`other-cruise`, `same-cruise`, `same-work`) and one same-live case. It asserts the answer keeps `Next: run blt-loop navigate cruise again` (`tests/cli.rs:23810`), starts no new cruise or work driver, keeps the new run ID, and the same live cruise still restarts its own driver. With `state.run_kind()` read after the unlock, the test fails at `tests/cli.rs:23810`. |
| D3 (lead-3) Keep developer preparation with the old driver's run | `tests/cli.rs:24017` (`loop_cruise_old_driver_prepare_leaves_the_new_run`): old driver pauses at `blt claim` through `BLT_TEST_CLAIM_WAIT`; the test removes its PID, finishes the old run, starts a new cruise with the same issue and no driver, then releases the pause. Asserts the issue is `open` (`tests/cli.rs:24087`), no worktree, no handoff, no session, same new run ID and no new driver. Without the run ownership checks, the test fails at `tests/cli.rs:24087`. |
| Contract point 2: fresh start joins; driver acts only on its own run | Existing `loop_cruise_two_fresh_starts_join_one_run` (`tests/cli.rs:24109`) and `loop_cruise_old_driver_acts_only_on_its_own_run` (`tests/cli.rs:23915`) pass. |
| Normal start, add, answer, stop and end print the same | `cargo test --locked --offline --quiet --test cli loop_cruise`: 91 passed. Full suite passed. |
| No new lock or state file | Uses the existing cruise end lock and run ID. No new lock or state file. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0
- `cargo test --locked --offline --quiet`: exit 0 (14 lib, 79 bin, 883 cli passed / 1 ignored, 23 loop_prompts)
- `cargo test --locked --offline --quiet --test cli loop_cruise`: 91 passed
- Old-code checks: D1, D2 and D3 tests each failed with exit 101 at the assertions named above when the matching fix was reverted. Files restored and SHA256 checked.
- `blt-loop fingerprint`: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 3aa4c9d1184d untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b236
Branch: b236-keep-a-cruise-answer-start-and-end-in-their-own-run
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 3aa4c9d1184d untracked e69de29bb2d1

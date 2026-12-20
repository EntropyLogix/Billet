# Handoff: B236, round 01

## Summary

Fixed the three cruise run faults:

1. `navigate answer` keeps the run ID of the answered issue and gives it to the driver start after it drops the issue lock. An old answer starts no driver of a new run, and starts no driver when its run is gone.
2. A fresh start keeps the live-run check and queue write under the existing end lock and queue lock, and a second fresh start joins the live run by the add path. A cruise driver keeps its run ID and acts only while that run is current: queue reads, event and stop writes, finish writes, and issue actions check the run and exit when it changed.
3. A failed read of `events` returns an error with the file path. The ended run stays for the next call, and no end signal is sent. I/O errors are printed as `blt-loop: ...` by the command entry point.

The fresh-start lock and join behavior was already in `main` from B226; this round kept it and added a test for two fresh starts. The missing part of point 2 was the driver run guard. The new tests use locks or gates for process order and no fixed sleep as the only order.

## Changes

- `src/loop/answer.rs`: save `state.run_value("run-id")` before unlocking and pass it to `ensure_cruise_driver`; added the `BLT_LOOP_TEST_ANSWER_DRIVER_GATE` test pause after the unlock.
- `src/loop/engine/driver.rs`: store the cruise `run_id` in `Driver`; added run-checked helpers for queue reads, event writes, stop blocks and issue actions; finish only its own run; added the `BLT_LOOP_TEST_DRIVER_START_GATE` test pause.
- `src/loop/engine.rs`: added `read_events_file` with the path in read errors; missing `events` stays empty only for live reads; ended cruise and end-of-work reads fail on a missing or unreadable events file.
- `src/loop/main.rs`: print returned I/O errors on stderr with exit code 2.
- `tests/cli.rs`: added `loop_cruise_old_answer_starts_no_new_driver`, `loop_cruise_old_driver_acts_only_on_its_own_run`, `loop_cruise_two_fresh_starts_join_one_run` and `loop_cruise_failed_events_read_keeps_the_end` (moved and unreadable events cases).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Answer starts only the driver of the answered run | `tests/cli.rs:23678` (`loop_cruise_old_answer_starts_no_new_driver`): old run ends, new run starts with `BLT_LOOP_INTERNAL=1` and no driver, old answer resumes and leaves no `driver.pid`; `src/loop/answer.rs:305` saves the issue run ID before the unlock. Old code fails the test at `the old answer started the new run's driver`. |
| 2. Fresh start checks and joins the live run | `tests/cli.rs:23890` (`loop_cruise_two_fresh_starts_join_one_run`): second fresh start waits at the run lock, first publishes, second joins with `Added` and both IDs have the live run ID in the queue and state files. Existing end and queue locks in `src/loop/cruise.rs:1642` and `1660` already hold this path. |
| 2. Driver acts only on the run it was started for | `tests/cli.rs:23788` (`loop_cruise_old_driver_acts_only_on_its_own_run`): old driver pauses after writing its PID, old run ends, new run starts; after the pause the old driver exits 0 and writes no events or stop for the new run. `src/loop/engine/driver.rs:151` and helpers guard all run reads/writes and `src/loop/engine/driver.rs:135` catches the run-gone result. Old code fails at `the old driver acted on the new run`. |
| 3. Failed events read keeps end, prints path, no signal | `tests/cli.rs:23954` (`loop_cruise_failed_events_read_keeps_the_end`): moved and unreadable `events` make `navigate cruise` exit nonzero with the path in stderr and no bell, `end` and directory stay; restoring access gives `Run ended`, `Next: none`, one bell and removes the run. `src/loop/engine.rs:1240`, `1362`, `2025`; `src/loop/main.rs:286` prints the error. Old code fails at `the failed events read succeeded`. |
| Done when: each point test fails on old code and passes on new | I reverted the three product fixes alone in the worktree and ran the named tests: answer failed at `the old answer started the new run's driver`, driver failed at `the old driver acted on the new run`, events failed at `the failed events read succeeded`. After restoring the fixes all three passed. |
| Normal start, add, answer, stop and end print the same | Existing `cargo test --quiet --test cli loop_cruise` (89 passed) and full `cargo test --locked --offline --quiet` passed; no normal cruise output changed. |
| README gates | All commands under Checks run exited 0. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0
- `cargo test --locked --offline --quiet`: exit 0 (14 lib, 79 bin, 882 cli passed / 1 ignored, 23 loop_prompts)
- `cargo test --quiet --test cli loop_cruise`: 89 passed
- `blt-loop fingerprint`: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 1a808a8f138d untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b236
Branch: b236-keep-a-cruise-answer-start-and-end-in-their-own-run
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 1a808a8f138d untracked e69de29bb2d1

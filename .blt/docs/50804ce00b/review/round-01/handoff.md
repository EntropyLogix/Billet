# Handoff: B291, round 01

## Summary

Lock probes in the channel wait test now repeat with a time limit. Fixed sleeps that stood for "the waiter started" now wait for a visible sign. Only `tests/cli.rs` changes.

## Changes

- New helpers near `wait_until`: `wait_lock_free_often` (the lock must be free 5 times, each try 20 ms apart, limit 20 s) and `wait_lock_held` (waits until a try_lock gets WouldBlock).
- In `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`: the notes lock probe, the reader lock probe and `writer_lock_retry` use `wait_lock_free_often`. The 200 ms and 150 ms sleeps before the waiters are replaced by a wait for the shared `<writer>.listen` lock (set in `begin_listen` before the poll loop).
- One free try is not enough: with the temporary fault the lock is free only for an instant, so one hit by chance could pass. 5 free tries make the fault fail.

## Evidence

| Item | Evidence |
| --- | --- |
| 1 probes repeat to a limit | `wait_lock_free_often` used at the 3 probes in the test |
| 2 fixed sleeps | both waiter starts wait on the `.listen` lock (`wait_lock_held` / `wait_until`). Kept the 200 ms sleep after the race, it only backs a negative assert (waiter not ended), which cannot fail by slowness |
| 3 other tests | grep of `try_lock` in tests/cli.rs: other uses are already in `wait_until` or assert a lock the test itself holds. The other `inbox --wait` tests use "listens now" polling or sleeps whose later asserts hold also when the waiter starts late (message is read at start). No change there |
| 4 only tests | git diff: only tests/cli.rs |
| delay 40 ms in program (sleep before drop(lock) in wait_unread) | old test 9/30 pass, new test 30/30 pass (30 runs of `cargo test --test cli loop_navigator_channel_concurrency_wait_race`) |
| fault: lock kept while sleeping | new test fails: "inbox --wait must not hold reader lock while polling: lock was free only 3 times" |
| 30 of 30 under load | 6 busy loops running: 30/30 pass |
| temporary changes not in diff | src/ is unchanged (git status: only tests/cli.rs) |
| gates | `cargo fmt --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; same with `--target x86_64-pc-windows-msvc` ok; `cargo test --locked` all ok (1050 passed in cli) |

## Contract notes

none

## Checks run

See Evidence.

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b291
Branch: b291-let-the-channel-wait-test-probe-the-reader-lock-until-a-time-limit
Fingerprint: HEAD c09255fe8d72e9a51dcbeddff4ec0b80b796a368 diff ff13b5b77a6c untracked e69de29bb2d1

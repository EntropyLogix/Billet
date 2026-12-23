# Handoff: B291, round 02

## Summary

D1 done. `wait_lock_free_often` in `tests/cli.rs` now takes 60 samples, 7 ms apart, and needs at least a quarter of them free. A lock taken only for reads passes. A lock kept while the waiter sleeps fails. No program change.

## Changes

- `tests/cli.rs`: `wait_lock_free_often` samples 60 times (7 ms gap, not a divisor of the 50 ms poll) and asserts `free * 4 >= tries`. The 20 s deadline loop is gone. The 3 uses are unchanged. Other round 01 changes stay (`wait_lock_held`, listen sign waits).

## Evidence

Measured free share (reader lock probe, 60 tries, temporary program changes):

| Program | Free of 60 |
| --- | --- |
| right | 59-60 |
| right + 40 ms delay before `drop(lock)` | 31-32 |
| fault (`drop(lock)` after the sleep) | 0-1 |

The limit, 15 of 60, is well between 1 and 31.

Runs of `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`, test binary run 30 times each. Load = 44 busy loops on 22 cores.

| Program | Idle | Load |
| --- | --- | --- |
| fault, new test | 0 pass / 30 fail | 0 pass / 30 fail |
| right, new test | 30 pass | 30 pass |
| 40 ms delay, new test | 30 pass | 30 pass |
| 40 ms delay, old test (main) | 0 pass / 30 fail (idle) | not run |

The fault failure is the expected assert ("lock was free only 0 of 60 times"), checked in one run. Each program variant was built before its runs, because the test calls the built `blt` binary.

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok. Same with `--target x86_64-pc-windows-msvc`: ok.
- `cargo test --locked`: all ok (1050 passed, 1 ignored in cli; 23, 159, 14 in others).
- Earlier full runs failed with "No space left on device" in /tmp (full disk from other sessions); the run after the space came back passed.
- Temporary program changes and scratch files are removed; `git status` shows only `tests/cli.rs`. Left-over `blt-loop navigate inbox --wait` processes of the fault runs were stopped.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b291
Branch: b291-let-the-channel-wait-test-probe-the-reader-lock-until-a-time-limit
Fingerprint: HEAD c09255fe8d72e9a51dcbeddff4ec0b80b796a368 diff 7ef93081f146 untracked e69de29bb2d1
Change: 024c1187b7d1d42f660a9b1b0cb17d3278e242e5
Change base: c09255fe8d72e9a51dcbeddff4ec0b80b796a368
Change tree: 89a4bb932b2e9f2bea93656d5af961a13fc3bb1e

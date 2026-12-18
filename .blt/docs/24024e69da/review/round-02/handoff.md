# Handoff: B199, round 02

## Summary

Round 02 fixes D1-D3. A work driver now exits when a cruise run owns the issue, before it writes any work end file or work events. Two new tests cover a work driver that meets a cruise run and a cruise driver that meets a run file with no `kind`. Both tests fail on the named mutants and pass on the unchanged code. The round 01 stop block fix and wait changes stay in the tree.

## Changes

- `src/loop/engine/driver.rs`, `tick_work`: the work driver exits when `issue_terminal` is true and the run kind is not `work`. It checks this before and after `drive_issue`. It writes no work end file, no work events and no run state for that issue.
- `src/loop/engine/driver.rs`, `issue_terminal`: still checks only a written `kind` against the other mode, then the terminal run state.
- `tests/cli.rs`: new `loop_engine_work_driver_leaves_a_cruise_run` (tests/cli.rs:58973) and `loop_engine_cruise_driver_drives_run_without_kind` (tests/cli.rs:59035).
- Round 01 changes stay: `settled_stop` in `src/loop/engine.rs` and `src/loop/cruise.rs`, the waits and `CRUISE_GATE` in `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: work driver leaves a cruise run | `loop_engine_work_driver_leaves_a_cruise_run` (tests/cli.rs:58973) runs work start, claim wait, `session stop`, `navigate cruise`, release, then asserts the work engine is gone before the cruise run ends. It finishes the cruise run and asserts `Run ended: 1 issue: 1 closed, 0 stopped`, no work `end` file, no work `events` file, `state=closed` in the run file, and issue status `closed`. Test passes. |
| D2: test fails on the `Mode::Work => "one"` mutant | With `Mode::Work => "one"` in `issue_terminal` (`src/loop/engine/driver.rs:294`), `cargo test --locked --test cli loop_engine_work_driver_leaves_a_cruise_run --quiet` failed (`FAILED`, exit code 101). Unchanged code: passes. |
| D3: test fails on the `run_kind()` mutant | With `state.run_kind() == other_mode` in `issue_terminal` instead of the written `kind` check, `cargo test --locked --test cli loop_engine_cruise_driver_drives_run_without_kind --quiet` failed (`FAILED`, exit code 101; output had `Run ended: 1 issue: 1 closed, 0 stopped` and no role for the kind-less issue). Unchanged code: passes. |
| D3: cruise driver drives a run file with no `kind` | `loop_engine_cruise_driver_drives_run_without_kind` (tests/cli.rs:59035) starts a cruise run, adds an issue with a run file without `kind`, and asserts the cruise starts dev for it, closes it, and reports `Run ended: 2 issues: 2 closed, 0 stopped`. Test passes. |
| Contract: cause in product, not a time limit | Round 01 fix `settled_stop` is still in `src/loop/engine.rs` and `src/loop/cruise.rs`; `loop_engine_session_wait_takes_the_stop_block_that_is_being_written` (tests/cli.rs:58637) passes in the full suite. The round 02 product change in `tick_work` is for the D1 driver takeover cause. |
| Contract: other loop engine tests wait for a state | Round 01 changed the fixed waits to `wait_until`, `work_wait_until`, `cruise_wait_until`, `CRUISE_GATE` or `LONG_WAIT`; the two new tests also use these helpers. |
| Contract: 200 runs on a busy machine | Round 01 handoff records 58 tests 200 of 200 with 4 full `cli` suites in a loop. Round 02 did not repeat that full matrix. The two new tests passed 200 of 200 each, 40 test processes at a time (400 direct test binary runs, exit code 0). |
| Contract: no product change unless the cause is in product | See Changes; the only round 02 product change is the D1 driver exit. |
| Gates | See Checks run. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: passes.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passes.
- `cargo test --locked --quiet`: exit code 0 (`cli`: 742 passed, 1 ignored; library: 63 passed; other: 14 and 23 passed).
- `cargo +1.89 test --locked --quiet`: exit code 0 (same counts).
- New tests 200 times each, 40 at a time: exit code 0.

## Disputed

None.

## Unrelated problems recorded

- None new. B200 (proposed) from round 01 remains: the `receive` tests have a 30 second limit under load.

Worktree: /config/workspace/Billet-b199
Branch: b199-make-the-repeated-stop-block-test-stable-under-load
Fingerprint: HEAD 991c46e1013b737bc83d3f97edfc5c36cacf2e13 diff f93849d7dad6 untracked e69de29bb2d1
Change: e30e203f3cb21c108884b362dad29da04ba5d99a
Change base: 991c46e1013b737bc83d3f97edfc5c36cacf2e13
Change tree: f4f6013d8192148355402308e9eba9db0c8d52e9

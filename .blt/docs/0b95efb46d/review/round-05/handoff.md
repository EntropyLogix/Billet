# Handoff: B228, round 05

## Summary

Fixed round 04 D1. A cruise issue now saves its run ID in its state when the cruise starts with it or adds it (src/loop/cruise.rs:557,709; src/loop/engine.rs:1319). `session wait ID` uses that saved run ID (src/loop/engine.rs:1810-1811). If the current cruise run ID is different, the issue wait does not read another run's events or end and prints `Next: none\n` with no bell (src/loop/engine.rs:1830-1840). The end read still checks the run ID under the shared end lock (src/loop/engine.rs:1133). An issue without a saved run ID keeps the round 04 behavior (src/loop/engine.rs:1811).

## Changes

- `src/loop/cruise.rs`: pass the run ID to `new_issue_state` for a new run and for adding to a running run.
- `src/loop/engine.rs`: write `run-id` in the issue run file, return the new run ID from `write_run_id`, and use the saved run ID in `wait_cruise_issue` with a mismatch guard.
- `tests/cli.rs`: add `loop_session_wait_keeps_its_own_cruise_run` from D1 `Done when`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 04 D1, case group: an issue wait reads or takes the end of another cruise run | `tests/cli.rs:23075` `loop_session_wait_keeps_its_own_cruise_run`. Start and stop B1, `navigate cruise` prints the B1 end, rings once and removes the run. Start and stop B2; B2 prints its stop block and leaves its end. `session wait B1 --timeout 1` exits 0, prints no B2 stop and no `Run ended:`, has empty stderr, and leaves the B2 `end` file in place. `navigate cruise` then prints `Run ended: 1 issue: 0 closed, 1 stopped`, ends with `Next: none\n`, gives one bell (`\x07`), does not print the old B2 stop again, and removes the run. Test passes in the full suite. |
| Round 04 D1: save the run ID on start and add | Code: `src/loop/cruise.rs:557` reads the run ID for an added issue; `src/loop/cruise.rs:709` returns the new run ID on start; `src/loop/engine.rs:1319` writes `run-id` in the issue run file. `tests/cli.rs:62408` `loop_engine_cruise_add_options_and_ended_read` (add to a running cruise) passes in the full suite. |
| Round 04 D1: keep the run ID check under the end lock and old-reader tests | `src/loop/engine.rs:1133` keeps the run ID check in `take_cruise_end` under the shared end lock. `tests/cli.rs:22998` `loop_cruise_old_end_reader_keeps_a_new_run` passes for both `cruise` and `session` reader kinds in the full suite. |
| Round 04 D1: old run without a saved run ID | `src/loop/engine.rs:1811` falls back to `read_run_id(&paths)` when `run-id` is absent. Full suite passes. |
| Contract points 1 to 4 | No contract change. Full suite passes the signal, setting, wrong-value, configurator and README tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: 14 + 76 + 823 passed, 1 ignored; 23 passed; 0 failed.
- `cargo +1.89 test --offline --locked --quiet`: 14 + 76 + 823 passed, 1 ignored; 23 passed; 0 failed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff 8eddc51773a3 untracked e69de29bb2d1

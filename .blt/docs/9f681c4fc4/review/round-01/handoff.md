# Handoff: B278, round 01

## Summary

Fixed the four load races in `tests/cli.rs` and the same test forms in other tests. No product code changed.

## Changes

- Test 1, `loop_cruise_handles_dead_sessions_without_reporting_running` (line 22903): the loop now breaks only after all expected `Stop:` lines are in the collected output (line 22961), within `LONG_LIMIT` as before.
- Test 2, `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs` (line 16843): its cleanup stop now uses the new helper `cruise_stop_or_ended` (line 14398), which accepts either a normal stop result ending with `Next: none\n` or the `no cruise run is running.` refusal of an ended run.
- Test 3, `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` (line 16806): waits for the full `Step: closer ... waits for the close of ...` line (lines 16819-16835) instead of the table phrase, and uses `cruise_stop_or_ended` for its cleanup stop.
- `engine_start_saved` (line 63948): also requires the last line of `engine` to be `started=1`, the last write of the start sequence. Its three callers (lines 63999, 64302, 64440) use it unchanged.
- Same forms:
  - Cleanup `navigate cruise stop` calls at the end of cruise tests now use `cruise_stop_or_ended` (103 call sites), so an ended run is accepted.
  - Other waits for the close wait line now wait for the full `Step: closer` line: `loop_engine_closer_waits_for_close_lock` (line 71292) and `loop_engine_close_wait_reads_issue_again` (line 75057).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Test 1 waits for printed `Stop:` lines, not stop files | `tests/cli.rs:22959-22963`, `tests/cli.rs:22970-22974`. With a temporary 1500 ms sleep in `wait_cruise` after events and stops were read, `loop_cruise_handles_dead_sessions_without_reporting_running --exact` passed (exit 0, 5.66 s). |
| Test 1 still fails when a stop is never printed | With temporary empty `render_stop_block`, `loop_cruise_handles_dead_sessions_without_reporting_running --exact` failed at `tests/cli.rs:22965` with `dead sessions were not handled` after 120.83 s (exit 101). |
| Test 2 accepts an ended run at its end | `tests/cli.rs:14398-14412`, `tests/cli.rs:16918`. With temporary `CRUISE_SLEEP=audit-extra:4 closer:2` and a 2500 ms sleep before the stop, the test passed (exit 0, 8.97 s). The old guarded `s.ok(stop)` failed under the same delay with `blt-loop: no cruise run is running.` (exit 101). |
| Test 3 waits for the full `Step: closer` line | `tests/cli.rs:16819-16838`. With the temporary 1500 ms `wait_cruise` delay, the test passed (exit 0, 3.35 s). |
| `engine_start_saved` waits for the last start write | `tests/cli.rs:63948-63954`; users `tests/cli.rs:63999`, `64302`, `64440`. With a temporary 800 ms sleep between `answered=0` and `started=1` in the driver, all three accept refusal tests passed (exit 0). The old helper failed `loop_accept_changes_needed_refuses_in_work_run` under the same delay with an engine file difference (exit 101). |
| Sibling full `Step: closer` waits | `tests/cli.rs:71292-71308`, `tests/cli.rs:75057-75070`; both tests passed in the full suites. |
| Four tests pass many times under load | 12 rounds x 4 tests in parallel with 24 busy CPU loops: 48 runs, 0 failures. |
| Product code unchanged | `git status --short` shows only `M tests/cli.rs`. Temporary probe changes in `src/` were reverted. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (cli 1015 passed, 1 ignored; total 1169 passed).
- `cargo +1.89 test --locked`: pass (cli 1015 passed, 1 ignored; total 1169 passed).
- Forced delay probes at all four points: pass for the fixed tests; old forms failed as listed above.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b278
Branch: b278-fix-four-loop-tests-that-fail-under-load
Fingerprint: HEAD e5f6f502eaedd8825f9005f1cf57278662be4a50 diff c46255fd15ef untracked e69de29bb2d1

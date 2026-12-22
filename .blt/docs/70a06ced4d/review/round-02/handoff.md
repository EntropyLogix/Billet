# Handoff: B262, round 02

## Summary

Fixed D1, D2 and D3 from round 01. When a closer session ends (normal exit, failed start, prepare failure, or launch failure) and a `rework requested:` history line exists after that closer started, the engine writes no `failed` stop and no stop block, releases the close lock, and goes on to the next developer round while keeping the round limit stop. The draft round 02 edits already in the worktree had `skip(0)` in `rework_requested_after_closer_started` and a `CRUISE_CLOSER_REWORK` test gap; this round restored `skip(line_count)`, fixed stale `closer-started-history` handling across `prepare_engine_role` and `launch_engine_role`, made `CRUISE_CLOSER_REWORK` exit 0 after `blt rework`, and added the tests for D1, D2 and D3.

## Changes

- `src/loop/engine/driver.rs:477`: kept `clear_reworked_closer_stop` in `tick_work` (`:186`) and `tick_cruise` (`:259`) for a rework made after a closer `failed` stop.
- `src/loop/engine/driver.rs:883`, `:928`: in `process_completed`, skip writing a `failed` stop and stop block when `role == "closer"` and `rework_requested_after_closer_started` is true, mark the session done, release the close lock, and continue so the next developer round starts (or the round limit stops the run).
- `src/loop/engine/driver.rs:2038`, `:2075`, `:2088`: in `start_named_role`, save `history_before` before `prepare_engine_role` and check `rework_requested_after_line(&fresh, history_before)` on prepare failure; write `closer-started-history` before `launch_engine_role` (instead of after) and reload the issue before checking `rework_requested_after_closer_started` on launch failure so an older round's marker is not reused.
- `src/loop/engine/driver.rs:2220`, `:2248`: extracted `rework_requested_after_line` using `issue.history.lines().skip(line_count)` (restored from `skip(0)` in the draft) and called it from `rework_requested_after_closer_started`.
- `loop/roles/closer.md:33` and `tests/snapshots/loop/close/*`: unchanged from round 01 (closer rework guidance).
- `tests/cli.rs:14120`: in `CRUISE_AGENT` `closer)`, exit 0 after `blt rework` when `CRUISE_CLOSER_REWORK` is set (do not fall through to `blt-loop close --finish`).
- `tests/cli.rs:17900`, `:17928`, `:17963`, `:17998`: added/fixed tests for D1 (cruise and work, with closer rework inside the session and round limit check), D2 (work with rework after the closer `failed` stop), and D3 (older round 01 rework keeps round 02 closer `failed` stop when `navigate cruise` runs again).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case group (closer rework during session: exit, failed start, prepare failure, launch failure) | Normal exit covered in cruise (`tests/cli.rs:17900`, `loop_cruise_rework_from_closer_session_starts_next_round`) and work (`tests/cli.rs:17928`, `loop_work_rework_from_closer_session_starts_next_round`): both pass, assert `Step: dev {id}, agent claude, round 02, handoff written`, no `Stop: {id} round 01: failed`, no `: failed`, and round limit stop (`Count: 2 of 2` in work, `: round limit` in cruise). Failed-start, prepare-failure, and launch-failure paths in `src/loop/engine/driver.rs:883`, `:2038`, `:2088` are not covered by a dedicated deterministic test because injecting a concurrent `blt rework` inside those windows is not wired in the test harness. |
| D1 fails on round 01 behavior | In a copy in `tmp/b262-mutants` with the four D1 checks removed from `src/loop/engine/driver.rs` (`CARGO_TARGET_DIR=.../target`), `cargo test --locked --test cli -- loop_cruise_rework_from_closer_session_starts_next_round loop_work_rework_from_closer_session_starts_next_round` exited 101 (`0 passed; 2 failed; finished in 1.53s`), printing `Stop: B1 round 01: failed` in both tests and `Stop: B1 round 02: failed` in work. |
| D2 work run after closer stop | `tests/cli.rs:17963` (`loop_work_rework_after_closer_stop_starts_next_round`) passes: closer stops with `Stop: {id} round 01: failed`, `blt rework` runs, and `session wait` shows `Step: dev {id}, agent claude, round 02, handoff written`. |
| D2 fails on mutant M3 | In `tmp/b262-mutants` with `self.clear_reworked_closer_stop(0)?;` removed from `tick_work`, `timeout -k 5s 30s cargo test --locked --test cli -- loop_work_rework_after_closer_stop_starts_next_round` exited 124 (timed out waiting for round 02 dev). When the full suite later hit that cached `blt-loop` binary before `cargo clean -p blt`, the test failed after >60s repeating `Stop: B1 round 01: failed`. |
| D3 older rework keeps `failed` stop | `tests/cli.rs:17998` (`loop_cruise_keeps_failed_closer_stop_for_older_rework`) passes: round 01 ends with `changes needed` and `rework` answer, round 02 closer stops with `Stop: {id} round 02: failed`, running `navigate cruise` again prints `  {id}  stop: failed` with no round 03 dev, and `status` keeps `Stop: {id} round 02: failed`. |
| D3 fails on mutant M2 | In `tmp/b262-mutants` with `skip(line_count)` changed to `skip(0)` in `rework_requested_after_line`, `timeout -k 5s 30s cargo test --locked --test cli -- loop_cruise_keeps_failed_closer_stop_for_older_rework` exited 124 (timed out because the round 01 rework matched in round 02 and looped on the closer). |
| Rework after closer stop (cruise) | `tests/cli.rs:17868` (`loop_cruise_rework_after_closer_stop_starts_next_round`) passes in the full suite. |
| Closer with no rework stays `failed` | `tests/cli.rs:18046` (`loop_cruise_closer_without_finish_is_not_done`) and `tests/cli.rs:17815` (`loop_cruise_stops_when_closer_ends_without_closing`) pass in the full suite. |
| Closer role and stop text | Unchanged from round 01; `tests/cli.rs:17815` and `tests/loop_prompts` (23 passed) pass. |

## Contract notes

## Checks run

- `cargo test --locked --test cli -- loop_cruise_rework_after_closer_stop_starts_next_round loop_cruise_rework_from_closer_session_starts_next_round loop_work_rework_from_closer_session_starts_next_round loop_work_rework_after_closer_stop_starts_next_round loop_cruise_keeps_failed_closer_stop_for_older_rework` — exit 0 (`5 passed; 0 failed`).
- Removed `tmp/b262-mutants` and checked `tmp/` is empty and no mutant processes remain.
- `cargo clean -p blt && cargo fmt --all -- --check && cargo clippy --locked --all-targets -q -- -D warnings && cargo test --locked -q` — exit 0 (`14 passed`, `0`, `91 passed`, `950 passed; 0 failed; 1 ignored` in `cli`, `23 passed` in `loop_prompts`, `0`, `0`).

## Disputed

None.

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b262
Branch: b262-let-cruise-go-on-after-a-rework-from-the-closer-stop
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 845a39a8d025 untracked e69de29bb2d1
Change: 1e80eee77d1cd6024b3e2f9e26efdf85fb5c36c8
Change base: 80a28fa35867602a3d688df8bf74bf607e9c5c64
Change tree: 2042951a3b3f11b1a82ca69d652366cce8613515

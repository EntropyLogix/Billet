# Handoff: B190, round 07

## Summary

Round 07 fixes D1 (lead-1) and D2 (lead-2). `navigate cruise stop` writes
the stopped states before the queue change, so the driver cannot end the
run with running states. The stop block tests now check that reader output
has no internal `# blt-loop stop ` mark line.

## Changes

- `src/loop/cruise.rs`: `stop_command` reads the target IDs, loads the
  issues, then in one queue lock writes the stopped state of each issue
  (`write_stopped`, `state=stopped`, clear stop and answer) and removes
  the target IDs from the queue. The queue no longer becomes empty before
  the stopped states exist.
- `tests/cli.rs`: new test
  `loop_engine_cruise_stop_writes_states_before_queue_change`; helper
  `assert_no_stop_mark`; assertions in
  `loop_engine_cruise_prints_stop_block_when_event_is_lost`,
  `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost`,
  `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`
  and `loop_engine_repeated_stop_block_appended_and_printed_once` (cruise
  and `work`, wait, `navigate cruise`, `status`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): `navigate cruise stop` writes stopped states before queue removal | `src/loop/cruise.rs:658-724`: targets are read first, then inside `with_queue_lock` each target still in the queue gets `write_stopped` and `set_value(..., "state", "stopped")`, then `write_queue` writes the remaining queue. |
| D1 (lead-1): next `navigate cruise` prints the full end report after stop | `tests/cli.rs:56245` `loop_engine_cruise_stop_writes_states_before_queue_change`: two prepared issues run `dev` with `CRUISE_SLEEP=dev:30 --parallel 2`; with a `blt` wrapper that sleeps 1 s on `blt show` when `BLT_TEST_STOP_DELAY=1`, `navigate cruise stop` runs; the next `navigate cruise` prints `Run ended: 2 issues: 0 closed, 2 stopped`, both `ID  stopped: stopped, round 01` rows and `Next: none`. Test passed. |
| D1 mutant: queue removal first | In a worktree mutant of `src/loop/cruise.rs` (restored after; sha256 matches), the first queue lock wrote the remaining queue before loading issues and the state loop wrote all entries; `loop_engine_cruise_stop_writes_states_before_queue_change` failed at `tests/cli.rs:56289` with `Run ended: 0 issues: 0 closed, 0 stopped`; restored code passes. |
| Existing add/options/ended test still passes | `tests/cli.rs:56193` `loop_engine_cruise_add_options_and_ended_read`: 1 passed. |
| D2 (lead-2): reader output has no stop mark line | `tests/cli.rs:57083` `assert_no_stop_mark` checks no line starts with `# blt-loop stop `. Assertions are in `tests/cli.rs:57524,57536` (lost stop cruise wait and `status`), `:57597,57614` (repeated lost stop cruise wait and `status`), `:57681,57695` (between append and marker cruise wait and `status`), and `:57715,57740,57752,57755,57765,57786,57789` (cruise first/wait/again/status, `work` wait and `status`). The four stop block tests pass. |
| D2 mutant: `strip_stop_marks` returns raw bytes | In a worktree mutant of `src/loop/engine.rs` (restored after; sha256 matches), `strip_stop_marks` returned `bytes.to_vec()`; all 4 `stop_block` tests failed at `tests/cli.rs:57084` with a `# blt-loop stop ...` line in the output; restored code has 4 passed. |
| Gates and suite | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14 passed; blt-loop unit 62 passed; cli 704 passed, 1 ignored; loop_prompts 23 passed). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: lib 14 passed; blt-loop unit 62 passed; cli 704 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0.
- One earlier full test run failed once in `loop_modes_same_steps_and_stops` at `tests/cli.rs:56808` with a repeated `Step: closer B1, agent claude, round 01, started` line in the `work` `accepted_closed` scenario; the test alone and the next full run passed; not reproduced.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff fb3fd585f4c1 untracked e69de29bb2d1

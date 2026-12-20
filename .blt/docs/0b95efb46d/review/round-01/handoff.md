# Handoff: B228, round 01

## Summary

Implemented the optional loop file `"signal"` setting and signal calls for
engine runs and cruise. The signal is off by default.

## Changes

- `src/loop/signal.rs`: signal modes `all`, `bell` and `off`, with separate
  bell and desktop notification paths.
- `src/loop/config.rs`: accepts `"signal"` in the loop file, reads it as a
  signal mode, and shows it in `blt-loop config --show`. A wrong value gives
  `off` and is not a loop file problem.
- `src/loop/engine.rs`: `session wait` of `work` and cruise engine runs
  signals for a new stop block only, and remembers the shown stop occurrence.
- `src/loop/cruise.rs`: `navigate cruise` signals for a new stop block once
  and also at the end of the run; `ended_run_read` signals the end too.
- `src/loop/session.rs`: loop by hand uses the same signal setting.
- `loop/README.md`: added the Signal section and updated `session wait`.
- `loop/roles/config.md`: asks for the signal setting in one question.
- `tests/cli.rs`, `tests/snapshots/loop/*/expected.json` and
  `src/loop/config.rs` tests: new signal tests and updated config output.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Signal for a new stop in `work`, once | `tests/cli.rs:22552` `loop_engine_work_signals_a_new_stop_once`: bell and notification for the stop; second wait has empty stderr and no notification. |
| Signal for a new stop in cruise, once | `tests/cli.rs:22592` `loop_engine_cruise_signals_a_new_stop_and_the_end`: bell and notification for the stop; second call prints no stop block, empty stderr and no notification. |
| Signal for a new stop in cruise `session wait`, once | `tests/cli.rs:22691` `loop_engine_cruise_session_wait_signals_a_new_stop_once`: bell and notification once; second wait is silent. |
| One signal at the end of a cruise run | `tests/cli.rs:22592`: after the stop is answered, the end call has `Next: none`, one bell and the `cruise run ended` notification. |
| No signal for a stop already shown | `tests/cli.rs:22552` and `tests/cli.rs:22592`: repeated waits have empty stderr and no notification. |
| No signal for waiting, steps or closes | `tests/cli.rs:22737` `loop_engine_cruise_waiting_does_not_signal`: waiting call has empty stderr and no notification. Only the stop-block and run-ended paths call the signal (`src/loop/cruise.rs:382-388`, `src/loop/engine.rs:1547-1584`, `src/loop/engine.rs:1686-1725`). |
| Each `"signal"` value, no key and a loop by hand | `tests/cli.rs:22452` `loop_session_wait_signals_follow_the_signal_setting`: no key and `"off"` silent; `"bell"` bell only; `"all"` bell and notification; `"loud"` silent and `config --show` shows `Signal: off (unknown value "loud"; use "all", "bell" or "off")`. `tests/cli.rs:27586` covers the `config --show` lines. |
| A wrong value counts as off and does not stop an engine run | `tests/cli.rs:22651` `loop_engine_wrong_signal_counts_as_off_and_does_not_stop_the_run`: cruise stops normally with no bell and no notification; `Problems: none`. `src/loop/config.rs:1338` checks wrong values are not loop file problems. |
| Configurator asks in one question and README explains it | `loop/roles/config.md:120` step 4; `loop/README.md:498` `## Signal`; `tests/cli.rs:16933` checks both texts. |
| README gates | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`: all passed (815 passed, 1 ignored in `tests/cli.rs`; 23 in `tests/loop_prompts.rs`). |

## Contract notes

none

## Checks run

- `cargo fmt --check`: pass
- `cargo clippy --all-targets -- -D warnings`: pass
- `cargo test --quiet`: pass
- `blt-loop fingerprint`: `HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff dd7abd5eca25 untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff dd7abd5eca25 untracked e69de29bb2d1

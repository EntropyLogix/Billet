# Handoff: B228, round 02

## Summary

Fixed D1 to D5. Readers now share one list of shown stop occurrences per
event stream. Each call prints its output first, then records the printed
stops and signals once if any printed stop is new. A failed shown-state
write no longer hides output.

## Changes

- `src/loop/engine.rs`: `consume_events` returns `NewEvents` with display
  text and `StopRef` values parsed from stop marks. `record_shown` stores
  all shown occurrences in `stop-shown` next to the event log, returns the
  first new stop id, and ignores write errors. Removed the old per-issue
  single-occurrence helpers.
- `src/loop/engine.rs`: `wait_work` and `wait_cruise_issue` signal once
  when any printed stop block is new, including stops of other issues, and
  mark every printed stop shown after stdout is written.
- `src/loop/cruise.rs`: `wait_cruise` and `ended_run_read` use the same
  shared record and occurrence list. The end signal stays separate.
- `tests/cli.rs`: added D1, D2, D3 and D5 tests; turned on signals in the
  D4 close test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: shared shown stops across readers | `tests/cli.rs:22839` `loop_engine_cruise_signals_new_stops_across_readers`: cruise rings once for the old stop; `session wait` of the other issue reprints it with empty stderr; later `session wait` prints the old stop and a new stop of the other issue with one bell. |
| D2: end read ignores an already shown stop | `tests/cli.rs:22894` `loop_engine_cruise_end_read_skips_a_stop_already_shown`: issue wait shows the question stop, cruise stops, `navigate cruise` replays the stop and emits only the end bell (`stderr == b"\x07"`). `src/loop/cruise.rs:400` always calls `signal::ended`. |
| D3: failed signal state write keeps output | `tests/cli.rs:22940` `loop_signal_state_write_failure_keeps_stop_output`: blocks `stop-shown.loop-tmp` with a directory in work and cruise, signals off; wait exits 0, prints the stop block and `Next: blt-loop ...`, empty stderr. `src/loop/engine.rs:557` ignores save errors; all waits write stdout before calling it. |
| D4: no signal for a close before cruise end | `tests/cli.rs:14570` `loop_cruise_wait_stops_at_a_close_while_another_issue_runs`: signal `all` and notifier on; every call that prints the close has empty stderr and no notification. |
| D5: one signal for two new stops | `tests/cli.rs:22786` `loop_engine_cruise_signals_two_new_stops_once`: one cruise wait prints two new stop blocks with signal `bell` and has exactly one bell (`stderr == b"\x07"`). |
| Contract point 1: new stop signals in work and cruise, once; end signal; none for waiting | `tests/cli.rs:22569`, `22609`, `22708`, `22754`, `22786`, `22839`, `22894`. `src/loop/engine.rs:1535` and `1658`, `src/loop/cruise.rs:280`. |
| Contract point 2: `"signal"` all, bell, off, no key; manual loop follows it | `tests/cli.rs:22469` `loop_session_wait_signals_follow_the_signal_setting` checks no key and `off` silent, `bell` bell only, `all` bell plus notification, and the second wait silent. |
| Contract point 3: wrong value counts as off and `config --show` names it | `tests/cli.rs:22469` wrong value case checks `Signal: off (unknown value "loud"; use "all", "bell" or "off")` and `Problems: none`; `tests/cli.rs:22668` checks a wrong value does not stop cruise; `src/loop/config.rs:1338` unit test. |
| Contract point 4: configurator and README | `loop/roles/config.md:120` one signal question; `loop/README.md:498` `## Signal`; `tests/cli.rs:16950` `loop_role_texts_name_stats_and_quality_notes`. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: pass
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: pass
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: pass
- `cargo test --offline --locked --quiet`: pass (14, 76, 819 passed 1 ignored, 23)
- `cargo +1.89 test --offline --locked --quiet`: pass (same counts)
- `git diff --check`: pass

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff d1408c4bcbea untracked e69de29bb2d1

# Handoff: B186, round 06

## Summary

Fix round-05 D1 to D4: a started issue keeps no parallel place after its peak
wait ends until a place is free, its table row says `waits for a free place`,
`start_due_extras` stops on a fingerprint mismatch before it starts an extra
auditor, and the evidence names the correct probe lines.

## Changes

- `src/loop/engine.rs`: split the marker checks into `peak_wait_needed` (current
  round and role still needed) and `peak_wait_active` (also time in the
  future). Add `peak_wait_pending`, true when a needed marker exists even if
  its time passed.
- `src/loop/engine/driver.rs`: `issue_waiting_peak` uses `peak_wait_pending`,
  so an expired peak wait marker still keeps the issue from an active place
  until a place is free and the role starts. `start_due_extras` takes the
  issue lock and checks `fingerprint_stop` before it starts pending extra
  auditors; on a mismatch it writes the fingerprint stop and starts none.
- `src/loop/cruise.rs`: `table_row` shows `waits for a free place` when
  `peak_wait_pending` is true, after active peak waits and close waits.
- `tests/cli.rs`: add `cruise_setup_lead` and three CLI tests for D1, D2 and
  D3. No existing test changed, so the round-05 probe lines stay 14389, 14455
  and 14524.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): a started issue keeps no place after its peak wait ends | `tests/cli.rs:14563` `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`: two prepared issues, lead in peak `mon-fri 01:00-04:00`, fixed clock `2026-12-21T01:30:00Z`, `CRUISE_SLEEP=dev:6`, `--parallel 1`; waits for the lead wait line of the first issue and `Step: dev` started of the second; kills the driver and restarts at `2026-12-21T04:30:00Z`. Asserts `tests/cli.rs:14607` and `14608` that the second issue's `Step: dev ... handoff written` is before the first issue's `Step: lead ... started` and `Step: closer ... started`; both issues close. Passes. Probe (round-05 `issue_waiting_peak` using `peak_wait_active`): fails at `tests/cli.rs:14607:5` with `Step: lead B1 ... started`, `accepted`, `Step: closer B1 ... started`, `closed` before `Step: dev B2 ... handoff written`. |
| D2 (lead-2): table row of a started issue after its peak wait | `tests/cli.rs:14616` `loop_cruise_peak_hours_table_shows_a_free_place_wait_for_a_started_issue`: same started first issue with an expired lead wait marker and the second issue running dev at `2026-12-21T04:30:00Z`. Asserts `tests/cli.rs:14660` shows `  <id>  waits for a free place` for the waiting issue, the holder row is `dev, round 01, running (claude)`, and no `waits until` appears. Passes. Probe (drop the `peak_wait_pending` branch in `table_row`): fails at `tests/cli.rs:14660:5` with table rows `B1  dev, round 01, running (claude)` and `B2  dev, round 01, running (claude)`. |
| D3 (lead-3): `start_due_extras` checks the fingerprint | `tests/cli.rs:14671` `loop_cruise_peak_hours_extra_after_the_peak_stops_on_a_fingerprint_mismatch`: audit-2 runs (`CRUISE_SLEEP=audit-extra:8`) and audit-3 waits in peak at `2026-12-21T01:30:00Z`; kills the driver, writes `code.txt` in the worktree named by the handoff, restarts at `2026-12-21T04:01:00Z`. Asserts `tests/cli.rs:14727` has `Stop: <id> round 01: fingerprint`, no `Step: audit-3 ... started`, and no codex call in `cruise-calls`. Passes. Probe (drop the `fingerprint_stop` block in `start_due_extras`): fails at `tests/cli.rs:14727:5` with `Step: audit-3 B1, agent codex, round 01, started` and no stop. |
| D4 (lead-4): probe lines in the evidence | Three probes ran in a copy of the worktree (deleted after): remove `self.start_due_extras(idx, &events)?` -> `tests/cli.rs:14389:5`, output has `Step: audit-2 B1, agent claude, round 01, no findings` then `Step: audit-3 B1, agent codex, round 01, started`; drop `.filter(|wait| wait.time > now)` in `peak_wait_active` -> `tests/cli.rs:14455:5`, table has `B2  waits until 2026-12-21 04:00 UTC (claude)`; drop the `peak_wait_role_needed` check in `peak_wait_needed` -> `tests/cli.rs:14524:5`, output has `Step: lead B1, agent claude, round 01, accepted` then table `B1  waits until 2026-12-21 04:00 UTC (claude)`. These are the lines, not 14393, 14461 and 14531. |
| Round-05 D1 and D2 tests | `tests/cli.rs:14328`, `14411` and `14466` pass in the `peak_hours` test run. |
| Earlier contract items and round-01 to round-05 decisions | The full test suite passes; the earlier evidence in `.blt/docs/8b56b8750b/review/round-01/handoff.md` through `round-05/handoff.md` still applies, with the corrected probe lines above. |
| Gates from the README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 18 tests.
- `cargo test --locked --quiet`: pass; 14, 0, 68, 758 (757 passed, 1
  ignored), 23, 0, 0.
- `cargo +1.89 test --locked --quiet`: final run pass; 14, 0, 68, 758 (757
  passed, 1 ignored), 23, 0, 0. Two earlier runs failed 4 then 2 timing
  sensitive tests with a 1 second `BLT_LOOP_WAIT`
  (`loop_engine_closer_waits_for_close_lock`,
  `loop_engine_cruise_parallel_and_stop`,
  `loop_engine_cruise_stop_writes_states_before_queue_change`,
  `loop_engine_auditors_after_preparation_and_first_part`); each passed
  alone, and the full rerun passed.
- Probes ran in a copy of the worktree under `/config/workspace/Billet/tmp/`;
  the copy and scratch files were deleted after the probes.
- `blt-loop fingerprint` warned that untracked `src/loop/peak.rs` is a work
  file; it stays in the change.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 0a47fd9d14e0 untracked 441e26ddc6de

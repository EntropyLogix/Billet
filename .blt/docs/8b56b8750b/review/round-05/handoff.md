# Handoff: B186, round 05

## Summary

Fix round-04 D1 to D3: start a waiting extra auditor when its peak ends
while another extra auditor runs, show a peak wait in the Issues table
only while it is true, and correct the text about a usage limit in peak.

## Changes

- `src/loop/engine.rs`: add `pending_extra_roles`, `role_round` and the
  marker filter `peak_wait_active`. A marker counts only when its role and
  round are current, its end time is in the future, and the role is still
  needed for the issue. Extra roles and the lead use the pending extra
  reports.
- `src/loop/engine/driver.rs`: add `start_due_extras`. While an issue has a
  running session, cruise checks pending extra auditors that have no active
  session and starts them when they are free, also while another extra
  auditor runs. Lead still starts only after all extra auditors finish.
  `issue_active_place` and `issue_waiting_peak` use active markers, so a
  stale marker changes no parallel place.
- `src/loop/cruise.rs`: `table_row` and `issue_table` take the loop name and
  show `waits until` only for active markers. Expired or no-longer-needed
  markers fall through to the normal row, such as `waits for a free place`.
- `loop/README.md`, `loop/roles/navigator.md`: state that after a usage
  limit cruise takes the next entry that is not in peak and did not hit a
  usage limit; only if there is none, it prints the wait line and waits
  until the peak ends, then starts the entry. Removed "waits for the peak
  of".
- `tests/snapshots/loop/navigate/place/expected.json`,
  `tests/snapshots/loop/navigate/start/expected.json`: follow the navigator
  role text.
- `tests/cli.rs`: three new CLI tests for D1 and D2.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-2): start a waiting extra auditor when its peak ends while another runs | `tests/cli.rs:14328` `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs`: `audit-2` free and running with `CRUISE_SLEEP=audit-extra:4`, `audit-3` in peak; after the wait line the driver is killed and started at `2026-12-21T04:01:00Z`. Asserts the `audit-3` start line is before the `audit-2` result line, both result lines are before `Step: lead`, and `cruise-calls` has one start of each auditor. Passes. Round-04 probe (removed `start_due_extras` call): fails at `tests/cli.rs:14393` because events have `Step: audit-2 ... no findings` before `Step: audit-3 ... started`. |
| D2 (lead-1): table shows a peak wait only while true | `tests/cli.rs:14411` `loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak`: two issues, `--parallel 1`, both in peak; after restarting at `2026-12-21T04:30:00Z` with `CRUISE_SLEEP=dev:5`, asserts the first row is running `dev`, the second row is `waits for a free place`, and the output has no `waits until`. Passes. Round-04 probe (raw marker block in `table_row`): fails at `tests/cli.rs:14461` with `B2  waits until 2026-12-21 04:00 UTC (claude)`. |
| D2 (lead-1): marker of a role not needed any more changes neither row nor place | `tests/cli.rs:14466` `loop_cruise_peak_hours_table_hides_a_wait_of_a_role_not_needed`: the waiting extra auditor's report is written by hand, the lead starts and pauses after completion with `BLT_LOOP_TEST_PAUSE_FILE`; the table from `navigate cruise` with `BLT_LOOP_WAIT=0` has no `waits until` row. Passes. Round-04 probe: fails at `tests/cli.rs:14531` with `B1  waits until 2026-12-21 04:00 UTC (claude)`. |
| D3 (lead-3): text about a usage limit in peak | `loop/README.md:719-721` and `loop/roles/navigator.md:155-159` now say cruise takes the next entry that is not in peak and did not hit a usage limit, and only if there is none prints the wait line and waits until the peak ends, then starts the entry. `grep -rn "waits for the peak of" . --exclude-dir=target --exclude-dir=.git` exits 1 with no output. `cargo test --locked --quiet` passes, including the navigator snapshot tests. |
| Earlier contract items and round-01 to round-04 decisions | The full test suite passes; the earlier evidence in `.blt/docs/8b56b8750b/review/round-01/handoff.md` through `round-04/handoff.md` still applies. |
| Gates from the README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 15 tests.
- `cargo test --locked --quiet`:
  - first run: exit 101; 14, 0, 68, 755 (753 passed, 1 ignored, 1 failed),
    23, 0, 0. The failure is the known base fault in
    `loop_modes_same_steps_and_stops`, scenario `round_limit`, with two
    `Stop: B1 round 00: preparation` lines in work mode.
  - second run: pass; 14, 0, 68, 755 (754 passed, 1 ignored), 23, 0, 0.
- `cargo +1.89 test --locked --quiet`: pass; 14, 0, 68, 755 (754 passed,
  1 ignored), 23, 0, 0.
- Round-04 probes ran from `/config/workspace/Billet-b186`; the two probe
  files were restored from a temporary backup byte for byte (`cmp`) before
  the final gates. The backup was deleted after the probes.
- `blt-loop fingerprint` warned that untracked `src/loop/peak.rs` is a work
  file; it stays in the change.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 6b69da096fcf untracked 441e26ddc6de

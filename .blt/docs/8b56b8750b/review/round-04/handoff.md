# Handoff: B186, round 04

## Summary

Fix round-03 D1 to D4: one peak wait line for each waiting role, an issue
with a running session keeps its parallel place, an entry in peak waits
after its replacement ends with a usage limit, and the close-wait line
names the entry that the peak check found.

## Changes

- `src/loop/engine.rs`: keep one peak wait marker for each waiting role and
  round in `waiting-peak`, with helpers to read, add, clear one role and
  clear all.
- `src/loop/engine/driver.rs`: track entries that ended with a usage limit
  in `tried-{role}-{round}`; choose the first untried entry not in peak,
  wait for the peak of an untried entry, and stop with `no agent left` only
  when every entry ran to a usage limit. `Agents tried` lists only entries
  that ran. An `again` answer clears `tried`. Keep the parallel place while
  a session runs, also when another role waits for peak. Resolve the closer
  entry before the close lock and use its agent in the close-wait line.
- `src/loop/cruise.rs`: `table_row` reads the peak wait markers and shows
  the earliest wait time.
- `loop/README.md`, `loop/roles/navigator.md`: describe the parallel place,
  the wait line of each role, and peak hours after a usage limit in Basic
  English.
- `tests/cli.rs`: five new CLI tests for D1 (two), D2, D3 and D4.
- `tests/snapshots/loop/navigate/place/expected.json`,
  `tests/snapshots/loop/navigate/start/expected.json`: follow the navigator
  role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): one wait line for each waiting role | `tests/cli.rs:14081` `loop_cruise_peak_hours_extra_auditors_print_each_wait_line_once`: two extra auditors in peak at a fixed clock, waits 1.2 s, asserts `events.matches(first_wait).count() == 1` and `second_wait` count 1. `tests/cli.rs:14123` `loop_cruise_peak_hours_extra_auditor_wait_line_stays_once_after_the_other_ends`: first auditor in peak and second free; after the second ends and 600 ms of ticks, asserts `first_wait` count 1, `second_done` count 1, and no `Step: lead`. Both pass. Round-03 probe with the same tests: first fails at `tests/cli.rs:14117` with left 16, right 1; second fails at `tests/cli.rs:14158` with left 2, right 1. |
| D2 (lead-2): a running session keeps its parallel place | `tests/cli.rs:14165` `loop_cruise_peak_hours_running_auditor_keeps_its_parallel_place`: `--parallel 1`, audit-2 free with `CRUISE_SLEEP=audit-extra:3` and audit-3 in peak; asserts no `Step: dev B2` after audit-2 starts and 500 ms, no `cruise-calls` line for B2, then `done_at < dev_at` after audit-2 ends. Passes. Round-03 probe: fails at `tests/cli.rs:14200` with `Step: dev B2, agent claude, round 01, started` in the events while audit-2 runs. |
| D3 (lead-3): wait for an entry in peak after a replacement hits a usage limit | `tests/cli.rs:14216` `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit`: dev is `claude` in peak then `codex` free, `CRUISE_LIMIT=dev:codex`; asserts codex usage limit, claude wait line, no `no agent left` and no `Agents tried`; restarts at `2026-12-21T04:00:00Z`, asserts claude starts, handoff written, closer closed, status `closed`, and one call each for `dev codex` and `dev claude`. Passes. Round-03 probe: fails at `tests/cli.rs:14239`; events have `Stop: B1 round 01: no agent left` and no wait line. `loop_cruise_stops_when_all_agents_are_limited` and `loop_modes_same_steps_and_stops` pass in the full suite. |
| D4 (lead-4): the close-wait line names the found entry | `tests/cli.rs:14297` `loop_cruise_peak_hours_close_wait_names_the_next_free_agent`: closer is `claude` in peak then `codex` free, two issues, `CRUISE_SLEEP=closer:3`; finds the line with `waits for the close of`, asserts it contains `agent codex`, and starts with `Step: closer`. Passes. Round-03 probe: fails at `tests/cli.rs:14320`; the line is `Step: closer B2, agent claude, round 01, waits for the close of B1`. |
| Earlier contract items and round-01, round-02 decisions | The full test suite passes; the earlier evidence in `.blt/docs/8b56b8750b/review/round-01/handoff.md`, `round-02/handoff.md` and `round-03/handoff.md` still applies. |
| Gates from the README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass; results 14, 0, 68, 752 (751 passed,
  1 ignored), 23, 0, 0.
- `cargo +1.89 test --locked --quiet`: pass; results 14, 0, 68, 752 (751
  passed, 1 ignored), 23, 0, 0.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 12 tests.
- Round-03 probes ran from `/config/workspace/Billet-b186`; the round-04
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
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff ae95e7f42e87 untracked 441e26ddc6de

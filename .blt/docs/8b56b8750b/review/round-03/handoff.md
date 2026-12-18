# Handoff: B186, round 03

## Summary

Fix round-02 D1 (lead-1): a closer peak wait runs before the close lock, so it
prints only the peak wait line and keeps the peak wait row. Add test
assertions for no close-wait line for B2 and for the peak wait row.

## Changes

- `src/loop/engine/driver.rs`: move the cruise peak choice into
  `peak_role_entry`; call it in the close step before `busy_holder` and
  `acquire_run`. While no closer agent is free, clear `waiting-close` and
  return. When a closer agent is free, clear `waiting-peak` and go on to the
  close lock.
- `src/loop/cruise.rs`: `table_row` shows `waiting-peak` before
  `waiting-close`.
- `tests/cli.rs`: `loop_cruise_peak_hours_close_wait_releases_the_close_lock`
  asserts that B1 has no `waits for the close of B2` line and that its row is
  `waits until 2026-12-21 04:00 UTC (codex)`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): a closer peak wait prints no close-wait line and stays out of the close lock | `tests/cli.rs:13973` `loop_cruise_peak_hours_close_wait_releases_the_close_lock`: B1 prints `Step: closer B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC`, no `waits for the close of B2`, row `B1  waits until 2026-12-21 04:00 UTC (codex)`, B2 closes with `claude`, status `closed`. Mutant: remove the early peak guard in `src/loop/engine/driver.rs:1195-1213`; the test fails at `tests/cli.rs:14014` with `Step: closer B1, agent codex, round 01, waits for the close of B2` in the output. Source restored byte for byte (`cmp`). |
| Round-02 D1 to D4 and round-01 contract items | The full test suite passes; the earlier evidence in `.blt/docs/8b56b8750b/review/round-01/handoff.md` and `round-02/handoff.md` still applies. |
| Gates from the README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass; results 14, 0, 68, 747 (746 passed,
  1 ignored), 23, 0, 0.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 7 tests.
- Mutant probe for D1 ran from `/config/workspace/Billet-b186`; the source was
  restored byte for byte after the probe.
- `blt-loop fingerprint` warned that untracked `src/loop/peak.rs` is a work
  file; it stays in the change.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff db471db34402 untracked 441e26ddc6de

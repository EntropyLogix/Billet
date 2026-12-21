# Handoff: B244, round 01

## Summary

Found why `loop_cruise_peak_hours_close_wait_releases_the_close_lock` showed `  B1  waits for a free place` under load and why it waited over 60s (about 123s). Both causes are in `tests/cli.rs`:

1. `cruise_wait_until_parts` passed `BLT_LOOP_TEST_NOW` only to its first `s.ok` call; follow-up polls dropped it. `added` and `rest` in this test also omitted `BLT_LOOP_TEST_NOW`. In `table_row` (`src/loop/cruise.rs:246-274`), `engine::peak_wait_active` (`src/loop/engine.rs:579-590`) checks `wait.time > now` via `billet::clock::unix_now()` (`src/clock.rs:52-55, 75-82`), while `engine::peak_wait_pending` (`src/loop/engine.rs:592-596`) ignores `now`. Once real UTC time is at or after `2026-12-21 04:00 UTC`, any call without `BLT_LOOP_TEST_NOW` prints `  B1  waits for a free place` instead of `  B1  waits until 2026-12-21 04:00 UTC (codex)`. Under load, when `first_out`'s first 1s call timed out before `first_wait`, the assertion at original `tests/cli.rs:15335` failed.
2. `added` ran with `BLT_LOOP_WAIT=1` and consumed `second_closed`, while `rest` waited for `second_closed` only in its own output. `rest` then polled until `LONG_LIMIT` (120s) before `format!("{first_out}{added}{rest}")` passed using `second_closed` from `added`.

Fixed both in `tests/cli.rs`.

## Changes

- `tests/cli.rs:14281-14292` (`cruise_wait_until_parts`): forward the last `BLT_LOOP_TEST_NOW` pair from `env` (if present) to every follow-up `navigate cruise` poll call. Do not forward other env vars.
- `tests/cli.rs:15303-15336` (`loop_cruise_peak_hours_close_wait_releases_the_close_lock`):
  - Keep `now = [("BLT_LOOP_TEST_NOW", "2026-12-21T01:30:00Z")]` and pass it to `env`, `added`, and `rest`.
  - Skip the `rest` wait loop when `added` already contains `second_closed`.

Left `src/loop/engine/driver.rs:1637-1638` (`note_wait_until`) unchanged: it writes `events` before `peak_wait_add` like `note_waiting_agent` (`driver.rs:1609`) and `start_named_role` (`driver.rs:1968`), and that gap cannot produce `waits for a free place` here because `peak_wait_pending` would be false and `last-role` is `closer`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Cause of `waits for a free place` | `src/loop/cruise.rs:246-274` prints `waits for a free place` when `peak_wait_active` is empty and `peak_wait_pending` is true (`src/loop/engine.rs:579-596`). `src/clock.rs:52-55, 75-82` falls back to real wall time when `BLT_LOOP_TEST_NOW` is unset. `rg -n 'waits until.*\(\|\badded\b\|\bcruise_wait_until\(' tests/cli.rs` showed only this test among `loop_cruise_peak_hours_*` relied on `cruise_wait_until`/`added`/`rest` without `BLT_LOOP_TEST_NOW` for a `waits until ... (agent)` row assertion (original `tests/cli.rs:15335`, now `tests/cli.rs:15349`). |
| Cause of >60s wait | Before edit: `cargo test --locked --test cli loop_cruise_peak_hours_close_wait_releases_the_close_lock -- --nocapture` passed in `123.65s`; rerun with `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` and `loop_cruise_peak_hours_wait_until_a_peak_ends` passed in `123.86s` (`user 1.761s`), while `ps` showed 6 defunct agent children and `blt-loop navigate cruise` still polling. |
| Fix (fast path) | After edit: `cargo test --locked --test cli -- loop_cruise_peak_hours_close_wait_releases_the_close_lock --exact --nocapture` exited 0 in `2.05s`. |
| Fix (multi-poll and `rest` path) | After edit: `CRUISE_SLEEP=dev:2 cargo test --locked --test cli -- loop_cruise_peak_hours_close_wait_releases_the_close_lock --exact --nocapture` exited 0 in `6.13s` (vs `2.05s` without sleep, showing `dev` slept 2s for both issues). |
| No other `added`+`rest` bug | `rg -n 'let added = s\.ok\(&\["navigate", "cruise"' tests/cli.rs -A 6` found no other test checking `second_closed` only in `rest`. |
| Unmodified failure reproduction | Not re-run on unmodified code with `CRUISE_SLEEP=dev:2`; proved from code paths and baseline 123s runs. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `git diff --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 0 + 80 + 888 (1 ignored) + 23 + 0 + 0 passed, 0 failed (`tests/cli.rs` finished in 65.22s, no 60s notice).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b244
Branch: b244-fix-flaky-loop-cruise-peak-hours-close-wait-releases-the-close-lock-test
Fingerprint: HEAD 02b80c93c9668917311b8f42aedd6e9e3932d262 diff 95780ba19342 untracked e69de29bb2d1
Change: 2d49726c3f85faafb77b74156ced182d1b909fda
Change base: 02b80c93c9668917311b8f42aedd6e9e3932d262
Change tree: 6620a9ebaacb980153a4b68e9920f65940dc0584

# Handoff: B186, round 02

## Summary

Fix the four round-01 decision points: a peak wait takes no parallel place
(D1), a peak wait at close releases the close lock (D2), and add CLI tests
for work mode ignoring peak hours (D3) and for the `--allow-peak` refusal on
a running run (D4). Also add an issue-specific usage limit hook in the CLI
agent shim for the D2 test.

## Changes

- `src/loop/engine/driver.rs`: add `issue_waiting_peak`; `issue_active_place`
  returns false while `waiting-peak` is set; `start_named_role` returns
  `Ok(true)` when it returns early to wait for a peak; the close step calls
  `close_lock::release_run` in that case.
- `tests/cli.rs`: add `CRUISE_LIMIT_ISSUE` (`role:agent:id`) to `CRUISE_AGENT`;
  add tests `loop_cruise_peak_hours_wait_takes_no_parallel_place`,
  `loop_cruise_peak_hours_close_wait_releases_the_close_lock`,
  `loop_work_peak_hours_start_the_agent_without_a_wait`,
  `loop_cruise_refuses_allow_peak_on_a_running_run`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): a peak wait takes no parallel place | `tests/cli.rs:13932` `loop_cruise_peak_hours_wait_takes_no_parallel_place`: two prepared issues, `--parallel 1`, fixed clock `2026-12-21T01:30:00Z`, `closer` `claude` with peak `mon-fri 01:00-04:00`; asserts the B1 closer wait line comes before the B2 dev start line and the B2 closer wait line, and `cruise-calls` has `dev claude B2` and `lead claude B2`. Mutant: remove the `issue_waiting_peak` check in `issue_active_place`; the test fails with B2 `waits for a free place`. |
| D2 (lead-2): a peak wait at close releases the close lock | `tests/cli.rs:13973` `loop_cruise_peak_hours_close_wait_releases_the_close_lock`: two prepared issues, `--parallel 2`, fixed clock `2026-12-21T01:30:00Z`, `closer` `claude` then `codex` with peak `mon-fri 01:00-04:00`, and a `closer:claude` usage limit for B1; B2 is added to the same running `--parallel 2` run after B1 prints its peak wait so B2 reaches close while B1 waits. Asserts `Step: closer B1, agent claude, round 01, usage limit`, `Step: closer B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC`, `Step: closer B2, agent claude, round 01, closed`, no `waits for the close of B1`, B2 status `closed`, and `closer claude B1` and `closer claude B2` in `cruise-calls`. Mutant: remove the close-step `release_run`; the test fails and B2 prints `waits for the close of B1`. |
| D3 (lead-3): work mode ignores peak hours | `tests/cli.rs:14030` `loop_work_peak_hours_start_the_agent_without_a_wait`: `dev` peak `mon-fri 01:00-04:00`, fixed clock `2026-12-21T02:00:00Z`, `work ID`; asserts `Step: dev ID, agent claude, round 01, started`, `Step: closer ID, agent claude, round 01, closed`, no `waits until`, `Next: none`, status `closed`. Mutant: change `if self.mode == Mode::Cruise && !self.allow_peak` to `if !self.allow_peak`; the test fails with `Step: dev B1, agent claude, round 01, waits until 2026-12-21 04:00 UTC`. |
| D4 (lead-4): `--allow-peak` refusal on a running run | `tests/cli.rs:14066` `loop_cruise_refuses_allow_peak_on_a_running_run`: starts a cruise run with `CRUISE_SLEEP` `dev:30`, runs `navigate cruise --allow-peak`, asserts exit code 2, empty stdout, the stderr refusal names `--allow-peak`, and the queue is unchanged. Mutant: remove `|| options.allow_peak` from `any_option` in `src/loop/cruise.rs`; the test fails with exit code 0 instead of 2. |
| Round-01 contract items | Round-01 evidence in `.blt/docs/8b56b8750b/review/round-01/handoff.md` still applies; the code changes in round 02 only affect the four points above. |
| Gates from the README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass; results 14, 0, 68, 747 (746 passed,
  1 ignored), 23, 0, 0.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 7 tests.
- `cargo test --locked --quiet --test cli loop_cruise_refuses_allow_peak_on_a_running_run`:
  pass.
- Mutant probes for D1 to D4 ran from `/config/workspace/Billet-b186`; the
  source was restored byte for byte after each probe.
- `blt-loop fingerprint` warned that untracked `src/loop/peak.rs` is a work
  file; it stayed in the change.

## Disputed

None.

## Unrelated problems recorded

None fixed. The first full test run failed the existing
`loop_engine_repeated_stop_block_appended_and_printed_once` test at
`tests/cli.rs:58837`; it passed alone and on two later full runs.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 6b0de8851b2e untracked 441e26ddc6de

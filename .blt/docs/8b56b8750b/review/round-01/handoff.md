# Handoff: B186, round 01

## Summary

Add optional `peak_hours` to cruise profile agent entries: `days` in UTC day
names and ranges, and `hours` as UTC time ranges inside one day. In cruise,
if the chosen agent is in peak at role start, take the next agent entry of
the role list that is not in peak. If none is free, wait until the earliest
peak ends, print one `Step:` line with the agent and time, and keep the issue
out of a parallel place. `--allow-peak` starts a new cruise run without peak
rules. A role that started before the peak goes on. Work mode ignores peak
hours. Added `BLT_LOOP_TEST_NOW` as a fixed clock for tests.

## Changes

- `src/loop/peak.rs`: parse and validate peak blocks, match UTC days and
  minutes, compute the earliest non-peak minute, make canonical table text.
- `src/loop/config.rs`: allow and validate `peak_hours` in a profile entry;
  keep it in the roles table; show it in `config --show`.
- `src/clock.rs`: UTC conversion helpers and the fixed test clock.
- `src/loop/engine/driver.rs`, `src/loop/engine.rs`, `src/loop/session.rs`,
  `src/loop/session/worker.rs`: carry peak hours in `Setting`; choose the
  next free entry in cruise; wait with a `waiting-peak` marker; clear it on
  start and stop; skip peak handling in `work` and with `--allow-peak`.
- `src/loop/cruise.rs`, `src/loop/navigate.rs`, `src/loop/text.rs`:
  `--allow-peak` option and setting, usage text, table row for a peak wait,
  refusal on a running run.
- `loop/README.md` (`## Supervisor`, `## Navigator`), `loop/roles/navigator.md`,
  `loop/roles/config.md`: document the profile key, next agent, wait line,
  switch, and cruise-only behavior in Basic English.
- `src/loop/peak.rs` and `src/loop/config.rs` unit tests; fixed-clock CLI
  tests in `tests/cli.rs`; snapshot expected outputs updated for role texts
  and usage.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Profile entry has peak hours: days and UTC ranges | `src/loop/peak.rs` `Peak::from_json`; `peak::tests::json_validation_accepts_and_refuses_peak_hours` checks valid `mon-fri`, `01:00-04:00`, `06:00-10:00` and refusals; `config::tests::peak_hours_are_a_profile_entry_key` checks validation, table field and `config --show` text; `loop_cruise_peak_hours_choose_the_agent_at_a_fixed_clock` asserts `config --show` shows the peak text. |
| Start before, in and after peak; next agent in peak | `tests/cli.rs` `loop_cruise_peak_hours_choose_the_agent_at_a_fixed_clock`: with `claude` in peak `mon-fri 01:00-04:00,06:00-10:00` and `codex` next, at `2026-12-21T00:59:00Z` and `2026-12-21T04:00:00Z` dev is `claude`; at `2026-12-21T01:00:00Z` dev is `codex`; each run asserts the `dev` handoff line, no line for the other agent, and the closer closed. |
| Wait when no agent is free; print one line with agent and time | `tests/cli.rs` `loop_cruise_peak_hours_wait_until_a_peak_ends`: single `claude` peak `mon-fri 01:00-04:00`, clock `2026-12-21T01:30:00Z`; asserts `Step: dev <id>, agent claude, round 01, waits until 2026-12-21 04:00 UTC`, table row `waits until 2026-12-21 04:00 UTC (claude)`, no `started` line and no agent call; a second wait call adds no wait line; after driver restart at `2026-12-21T04:00:00Z` dev starts and the run closes with no new wait line. |
| Switch for one run starts agents in peak; refused on a running run | `tests/cli.rs` `loop_cruise_peak_hours_allow_peak_switch`: clock `2026-12-21T02:00:00Z` with `--allow-peak` starts `claude`, has no `waits until`, closes. `loop_engine_cruise_add_options_and_ended_read` asserts the running-run refusal names `--allow-peak` and the usage text includes `[--allow-peak]`. |
| Role started before the peak goes on | `tests/cli.rs` `loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak`: dev starts at `2026-12-21T00:59:00Z` with a sleep; driver is killed and restarted at `2026-12-21T01:30:00Z` (in peak); dev still finishes its handoff, the closer closes, and `cruise-calls` has one dev claude call. |
| README `## Navigator` and navigator role text describe it | `loop/README.md` lines 668-718; `loop/roles/navigator.md` Issues section; `loop/roles/config.md` loop file section; `cargo test --locked --test loop_prompts --quiet`: 23 passed, including `all_prompt_sources_have_snapshot_output`. |
| Work mode ignores peak hours | Driver condition `self.mode == Mode::Cruise && !self.allow_peak` in `src/loop/engine/driver.rs`; the code path for `work` does not call the peak wait or switch branches. Not separately tested in CLI. |
| Gates from README pass | See Checks run below. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass; results 14, 0, 68, 743 (742 passed,
  1 ignored), 23, 0, 0; 848 tests total, 847 passed, 1 ignored.
- `cargo +1.89 test --locked --quiet`: pass; same counts.
- `cargo test --locked --test loop_prompts --quiet`: pass; 23 passed.
- `blt-loop fingerprint` warned about untracked `src/loop/peak.rs`: it is a
  work file, not a tool file; kept in the change and covered by the
  `untracked` fingerprint.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff e80e3f7674ff untracked 441e26ddc6de

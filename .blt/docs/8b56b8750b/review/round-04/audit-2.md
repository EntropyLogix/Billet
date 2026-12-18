# Audit: B186, round 04 (2)

## Verdict

accepted

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `ae95e7f42e87`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. I read the full diff against that HEAD, the new file `src/loop/peak.rs`, the changed driver, cruise, engine, config and clock code, the round-04 tests and the documentation changes. No other auditor report exists in round 04; this is the only report.

## Findings

None.

## Verified claims

- Gates in `/config/workspace/Billet-b186`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0, results 14, 0, 68, 752 (751 passed, 1 ignored), 23, 0, 0, matching the handoff; `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo test --locked --quiet --test cli peak_hours` exit 0, 12 tests passed. `loop_cruise_stops_when_all_agents_are_limited` and `loop_modes_same_steps_and_stops` pass in the full suite.
- Previous decision D1 (lead-1, one wait line for each waiting role): `tests/cli.rs:14081` `loop_cruise_peak_hours_extra_auditors_print_each_wait_line_once` and `tests/cli.rs:14123` `loop_cruise_peak_hours_extra_auditor_wait_line_stays_once_after_the_other_ends` pass. I read the assertions: both wait lines occur once, and in the second test audit-3 ends with `no findings`, the first wait line still occurs once and `Step: lead` is absent. Mutant M1 in a copy (the `if !engine::peak_wait_has(state, &marker)` guard removed at `src/loop/engine/driver.rs:1474`) makes both tests fail at `tests/cli.rs:14117` and `tests/cli.rs:14158` because the wait lines repeat. Caught.
- Previous decision D2 (lead-2, a running session keeps its parallel place): `tests/cli.rs:14165` `loop_cruise_peak_hours_running_auditor_keeps_its_parallel_place` passes. I read the assertions: with `--parallel 1`, while audit-2 sleeps, B2's dev does not start and `cruise-calls` has no B2 line; after audit-2 ends, its done event is before B2's dev start. Mutant M2 in a copy (`&& !self.issue_has_running(state)` removed at `src/loop/engine/driver.rs:335`) makes the test fail at `tests/cli.rs:14200` with B2's dev line in the events. Caught.
- Previous decision D3 (lead-3, wait for the replaced agent in peak after a usage limit): `tests/cli.rs:14216` `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit` passes. I read the assertions: dev codex hits a usage limit, the wait line for claude until `2026-12-21 04:00 UTC` appears, there is no `no agent left` and no `Agents tried`; after the restart at 04:00 claude starts and writes the handoff, the closer closes, status is `closed`, and each of `dev codex` and `dev claude` has one call. Mutant M3 in a copy (`.all(` changed to `.any(` in the `all_tried` check at `src/loop/engine/driver.rs:763`) makes the test fail at `tests/cli.rs:14239` with `Stop: ... no agent left` instead of the wait. Caught.
- Previous decision D4 (lead-4, the close-wait line names the next free agent): `tests/cli.rs:14297` `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` passes. I read the assertions: the `waits for the close of` line contains `agent codex` and starts with `Step: closer`. Mutant M4 in a copy (`settings.get(launch_entry)` changed to `settings.first()` at `src/loop/engine/driver.rs:1195`) makes the test fail at `tests/cli.rs:14320`. Caught.
- Handoff claim that an `again` answer clears `tried`: code read at `src/loop/engine/driver.rs:517-525` clears `tried-{role}-{round}` and resets `retry-{role}-{round}`. Probe in a copy: claude and codex shims both hit a usage limit, stop `no agent left`, then a marker let them run; `answer B1 again` followed by `navigate cruise` started claude, wrote the handoff and closed without a new `no agent left`.
- Past-handoff probes in a copy: two extra auditors with peaks ending at 04:00 and 06:00 print each wait line once and show the 04:00 row; after the 04:00 restart and audit-2's `no findings`, neither wait line repeats and the row shows `waits until 2026-12-21 06:00 UTC (codex)`. With dev entries claude (peak), codex (free), agy (free) at 01:30 and a usage limit of codex, agy starts and writes the handoff, claude is not started and there is no wait line.
- Earlier contract items and round-01/round-02 decisions: the full test suite passes, including the fixed-clock start before/in/after peak, next-agent, wait, switch, role-started-before-peak, close-lock release, work-mode ignore and running-run `--allow-peak` refusal tests.
- Documentation: I read `loop/README.md` (`## Navigator`, profile section), `loop/roles/navigator.md` and `loop/roles/config.md`. They describe the profile key, the next free entry, the wait line, the switch, the parallel-place rule, the usage-limit rule and cruise-only behavior in Basic English. The usage snapshots follow the changed text. Text and configuration points: no mutant.
- Mutants M1 to M4 ran in a copy at `/tmp/opencode/b186-audit-r4/copy` with its own target; product sources were restored byte for byte after each mutant and the copy matched the worktree (`diff -rq --exclude=target --exclude=.git` exit 0). The copy and scratch files were deleted at the end.
- `Contract notes`: empty in the handoff; `blt show B186` has no contract note IDs.

## Not verified

- A real wall-clock run crossing a peak boundary in one driver process without a restart: the tests use the fixed clock and restart the driver at the next clock; `Peak::peak_end` unit assertions cover the minute boundary.
- A peak wait that ends while every parallel place is held by another issue: read in `src/loop/engine/driver.rs` and `src/loop/cruise.rs`; the issue keeps its marker until the driver next has a free place, and its Issues row can show the old wait time while it waits for a place. To confirm: a probe with a clock that moves past the peak end while another issue holds the only place.
- Windows, macOS and other operating systems: not run; the peak CLI tests are `#[cfg(unix)]`. The new peak and clock code uses integer/string UTC logic and no OS-specific calls.

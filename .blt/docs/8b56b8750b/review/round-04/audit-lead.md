# Audit: B186, round 04 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `ae95e7f42e87`, untracked `441e26ddc6de`). Worktree `/config/workspace/Billet-b186`. The fingerprint was the same after the audit. Later round: I read the diff against the merge base, the new `src/loop/peak.rs`, and the round-04 tests.

Clock for the probes: `BLT_LOOP_TEST_NOW`. 2026-12-21 is a Monday.

## Findings

### lead-1 (P3) The Issues row shows a wait time that is past

- Kind: normal use
- Where: `src/loop/cruise.rs:216-226` (`table_row`), `src/loop/engine/driver.rs:1448-1486` (the only places that clear the marker of a role at its start)
- Problem: the marker of a waiting role goes away only when that same role is looked at again. When the peak ends and another issue holds the last place, the row stays `waits until <past time>`, but the issue waits for a free place. The same occurs when the waiting role is not needed any more: the marker stays until the end of the issue. The navigator reads this table to see what an issue waits for.
- Reproduce: (a) `dev` = `claude` peak `mon-fri 01:00-04:00`, then `codex` peak `mon-fri 01:00-02:00`; `navigate cruise B1 B2 --parallel 1` at `2026-12-21T01:30:00Z`; kill the driver; `navigate cruise` at `2026-12-21T02:30:00Z` with `CRUISE_SLEEP=dev:8`; kill the driver; `navigate cruise` at `2026-12-21T04:30:00Z`. While B1 runs, the table at 02:30 and at 04:30 has `B2  waits until 2026-12-21 02:00 UTC (codex)`. (b) One extra auditor in peak; write its report `review/round-01/audit-2.md` by hand during the wait, with `CRUISE_SLEEP="lead:3 closer:3"`. The lead then runs and ends, and the table between lead and closer has `B1  waits until 2026-12-21 04:00 UTC (claude)` again.
- Expected: the row shows `waits until` only for a role that waits for a peak now. After the peak ends, an issue with no place shows `waits for a free place`. A marker of a role that is not needed any more has no effect on the row or on the place.

### lead-2 (P2) An extra auditor does not start when its peak ends, if another auditor runs

- Kind: normal use
- Where: `src/loop/engine/driver.rs` `tick_cruise` (both loops go past an issue with `issue_has_running`) and `drive_issue` (returns when `issue_has_running`)
- Problem: the contract says that cruise waits until the peak ends. When `audit-3` waits for peak and `audit-2` runs, the engine does not look at the issue until `audit-2` ends. `audit-3` then starts late, by up to the full run of `audit-2`, and the printed time is wrong. If the next peak starts before `audit-2` ends, `audit-3` misses the full free time between the peaks.
- Reproduce: `audit.extra` = `claude` with no peak, then `codex` peak `mon-fri 01:00-04:00`; note `auditors extra`; `navigate cruise B1` at `2026-12-21T03:59:00Z` with `CRUISE_SLEEP=audit-extra:8`; after the wait line of `audit-3`, kill the driver and run `navigate cruise` at `2026-12-21T04:01:00Z`. Three seconds later `audit-2` runs and there is no start line for `audit-3`. The events have `audit-2 ... no findings` before `audit-3 ... started`.
- Expected: `audit-3` starts when its peak ends, also while `audit-2` runs, as extra auditors with no peak do (`loop/README.md`: "all at once"). The issue still takes one place.

### lead-3 (P3) The text about a usage limit in peak is not true for three entries and has two meanings

- Kind: normal use
- Where: `loop/README.md:719-721`, `loop/roles/navigator.md:155-157`
- Problem: the text says that when the entry that replaced one in peak ends with a usage limit, cruise waits. The code first takes another entry that is free (`src/loop/engine/driver.rs:1452`), which is correct. Also, "waits for the peak of the entry" can mean that cruise waits for the peak to start. AGENTS.md asks for text with one meaning.
- Reproduce: `dev` = `claude` in peak, `codex` free, `agy` free; `CRUISE_LIMIT=dev:codex`; clock `2026-12-21T01:30:00Z`. Output: `codex` usage limit, then `agy` started and `handoff written`; no wait.
- Expected: both texts say that after a usage limit cruise takes the next entry that is not in peak and did not hit a limit, and only if there is none waits until the peak ends.

## Verified claims

- Round-03 D1 (one wait line for each role): done. Read the assertions at `tests/cli.rs:14081` and `tests/cli.rs:14123`. Mutant m2 (`peak_wait_add` keeps only one marker, as in round 03) fails at `tests/cli.rs:14117`.
- Round-03 D2 (a running session keeps its place): done. Mutant m3 (a peak wait never gives the place back) fails `loop_cruise_peak_hours_wait_takes_no_parallel_place` and `loop_cruise_peak_hours_running_auditor_keeps_its_parallel_place`. Report 2 has the opposite mutant (no check of a running session), also caught.
- Round-03 D3 (wait after a usage limit): done. Mutant m1 (`peak_role_entry` ignores the tried entries) fails `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit` and `loop_cruise_peak_hours_close_wait_releases_the_close_lock`.
- Round-03 D4 (close-wait line names the found entry): done. Read `src/loop/engine/driver.rs:1178-1240` and the assertions at `tests/cli.rs:14297`; the test passes. No mutant of my own; report 2 has one, caught.
- Points with no mutant: text and documents (no behavior).
- Contract, read in code and covered by passing tests: start before, in and after peak; next agent; wait; `--allow-peak`; a role that started before the peak goes on.
- Gates in the worktree, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo +1.89 test --locked --quiet` exit 0; `cargo test --locked --quiet` exit 101 in the first run and exit 0 in the second (14, 0, 68, 751 passed and 1 ignored, 23, 0, 0).
- The failure of the first run is not from this change: `loop_modes_same_steps_and_stops`, scenario `round_limit`, has the line `Stop: B1 round 00: preparation` two times in work mode. I ran this test 60 times on the base commit and 60 times on the branch, at the same time: 2 failures on the base, 1 on the branch, all with the same wrong line. Round 01 saw the same sign in `loop_engine_answer_reads_issue_again_under_lock`.
- `Contract notes`: empty in the handoff; the header and `blt show B186` give no contract note IDs.

## Not verified

- CPU use of a long peak wait. Measured in a release build on a very small test repository, over 10 s: 2.15 s of CPU when the lead waits, 1.31 s when the developer waits, 0.45 s in a control with a running session. The engine does its full check every 100 ms, with the fingerprint for the lead. The contract has no limit for this, so it is not a finding. The cost in a large repository was not measured; the same measurement there would show it.
- A real clock that crosses the end of a peak in one driver process; the probes start the driver again at the next clock.
- Windows and macOS.

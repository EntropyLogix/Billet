# Audit: B186, round 05 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `6b69da096fcf`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. The fingerprint was the same after the audit. Later round: I read the diff against the merge base, the new helpers in `src/loop/engine.rs`, `src/loop/engine/driver.rs` and `src/loop/cruise.rs`, the round-05 tests, and the changed text. No other auditor report exists in round 05; this is the only report.

Clock for the probes: `BLT_LOOP_TEST_NOW`. 2026-12-21 is a Monday.

## Findings

### lead-1 (P1) A peak wait that ends restores a place for a started issue and runs it over `--parallel`

- Kind: normal use
- Where: `src/loop/engine/driver.rs:323-325` (`issue_waiting_peak`), `src/loop/engine/driver.rs:341-359` (`issue_active_place`), `src/loop/engine.rs:247-271` (`peak_wait_active`), `src/loop/engine/driver.rs:195-223` (`tick_cruise`)
- Problem: `issue_waiting_peak` uses `peak_wait_active`, which drops a marker when its time is not in the future (`time <= now`). For an issue that already ran a role, `issue_active_place` then returns true again (`started=1` or session dirs exist), although it has no running session and no place. `tick_cruise`'s first loop drives active issues without the `active_places >= parallel` check (only the close wait has that check). So when a peak ends while another issue holds the only place, the started issue runs its next roles over the limit. Round-01 D1 and round-04 D2 say the issue waits for a free place after the peak ends.
- Reproduce: probe in a copy with the test shims and a fixed clock: `dev` = `claude` free, `lead` = `claude` in peak `mon-fri 01:00-04:00`, `closer` = `claude` free; two prepared issues B2 then B1. Run `navigate cruise B2 B1 --parallel 1` at `2026-12-21T01:30:00Z` with `CRUISE_SLEEP=dev:4`. Wait until `Step: lead B2, agent claude, round 01, waits until 2026-12-21 04:00 UTC` and `Step: dev B1, agent claude, round 01, started`. Kill the driver and run `navigate cruise` at `2026-12-21T04:30:00Z` with `CRUISE_SLEEP=dev:4`. Observed in the restarted run: `Step: lead B2, agent claude, round 01, started`, then `accepted`, `Step: closer B2, agent claude, round 01, started`, `closed`, and the table has `B2  closed` while `B1  dev, round 01, running (claude)`. Expected: B2 waits for a free place until B1 releases the place; with `--parallel 1`, no B2 lead or closer starts while B1's dev runs.

### lead-2 (P3) After its peak wait ends, a started issue's row says its last role is running

- Kind: normal use
- Where: `src/loop/cruise.rs:216-244` (`table_row`), `src/loop/cruise.rs:229-244`
- Problem: round-04 D2 expects `waits for a free place` for an issue with no place after the peak ends. `table_row` prints that only when `session_dirs` is empty and `started != 1` (line 229). For an issue that ran a role before the peak wait, the expired marker makes `peak_wait_active` empty, then the row falls to the last-role branch (line 234) and says the old role is `running`, although no session runs. The navigator reads this table to know what an issue waits for.
- Reproduce: same probe as lead-1, after the restart at `2026-12-21T04:30:00Z`, run `navigate cruise` with `BLT_LOOP_WAIT=0` before the driver's next tick. Observed table: `B2  dev, round 01, running (claude)` and `B1  dev, round 01, running (claude)`, although only B1's dev runs and B2 waits for a free place. Expected: `B2  waits for a free place` and no `waits until`.

### lead-3 (P2) `start_due_extras` starts an extra auditor without the fingerprint stop

- Kind: normal use
- Where: `src/loop/engine/driver.rs:362-393` (`start_due_extras`), compare `src/loop/engine/driver.rs:1189-1199` (`decide_and_act`, which calls `fingerprint_stop` before pending extra auditors)
- Problem: the new path that starts a pending extra auditor while another session runs never calls `fingerprint_stop`. The normal path checks the handoff fingerprint before starting pending extra auditors and before the lead. When the worktree changes while one extra auditor runs and another's peak ends, the waiting extra auditor starts on the changed code. Later the lead step stops with `fingerprint`, but the extra report was written for code that does not match the handoff.
- Reproduce: probe in a copy with the D1 test setup (`dev` free, extras `claude` free then `codex` peak `mon-fri 01:00-04:00`). Start at `2026-12-21T01:30:00Z` with `CRUISE_SLEEP=audit-extra:8`; wait until audit-2 starts and audit-3 prints its wait line; kill the driver; append a byte to `code.txt` in the worktree named by the handoff; run `navigate cruise` at `2026-12-21T04:01:00Z`. Observed: `Step: audit-3 B1, agent codex, round 01, started` and `Issues: B1  audit-2, round 01, running (claude)`, with no `Stop: B1 round 01: fingerprint`. Expected: the same `Stop: B1 round 01: fingerprint` and no audit-3 start as when no other auditor runs.

### lead-4 (P3) The round-05 handoff probe lines are wrong

- Kind: normal use
- Where: `.blt/docs/8b56b8750b/review/round-05/handoff.md:39-41`
- Problem: the evidence table says the three probes fail at `tests/cli.rs:14393`, `tests/cli.rs:14461` and `tests/cli.rs:14531`. Re-running the three changes in a copy fails at other lines, and the cited lines are later assertions whose messages do not match the stated failure. Removing `self.start_due_extras(idx, &events)?` fails at `tests/cli.rs:14389` (`assert!(audit3_at < audit2_at)`); removing the time check in `peak_wait_active` fails at `tests/cli.rs:14455` (`table.contains("... waits for a free place")`); removing the role-needed check fails at `tests/cli.rs:14524` (`!table.contains("waits until")`).
- Reproduce: in a copy of the worktree make the three changes named on handoff lines 39-41 and run the named tests; the panic lines and messages are the ones above.
- Expected: the handoff cites the line and message that actually fail.

## Verified claims

- Round-04 decision D1 (start a waiting extra auditor while another runs): `tests/cli.rs:14328` `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs` passes. I read the assertions at `tests/cli.rs:14388-14397`: `audit-3` starts before `audit-2` ends, both end before `Step: lead`, and `cruise-calls` has one call for each auditor. Mutant M1 (remove `self.start_due_extras(idx, &events)?` in `tick_cruise`) fails at `tests/cli.rs:14389`. Done for the point the test covers; lead-1 and lead-3 are new faults in the same path.
- Round-04 decision D2 (peak wait row only while true): `tests/cli.rs:14411` `loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak` and `tests/cli.rs:14466` `loop_cruise_peak_hours_table_hides_a_wait_of_a_role_not_needed` pass. I read the assertions at `tests/cli.rs:14450-14459` and `tests/cli.rs:14517-14524`. Mutant M2 (drop `|| time <= now` at `src/loop/engine.rs:263`) fails at `tests/cli.rs:14455` with the table showing `B2  waits until 2026-12-21 04:00 UTC (claude)`. Mutant M3 (drop `|| !peak_wait_role_needed(...)` at `src/loop/engine.rs:264`) fails at `tests/cli.rs:14524` with the table showing `B1  waits until 2026-12-21 04:00 UTC (claude)`. Done for these two test scenarios; lead-1 and lead-2 show the started-issue case still fails.
- Round-04 decision D3 (text about a usage limit in peak): I read `loop/README.md:715-724` and `loop/roles/navigator.md:151-161`. Both say that after a usage limit cruise takes the next entry that is not in peak and did not hit a usage limit, and only if there is none prints the same wait line and waits until the peak ends, then starts the entry. `grep -rn "waits for the peak of" loop src tests --exclude-dir=target` exits 1 with no output. The snapshot tests pass in the full suite. Done.
- Gates in `/config/workspace/Billet-b186`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet --test cli peak_hours` exit 0, 15 tests passed; `cargo +1.89 test --locked --quiet` exit 0. `cargo test --locked --quiet` first run exit 101: 14, 0, 68, 755 (753 passed, 1 ignored, 1 failed), 23, 0, 0; the failure is `loop_engine_answer_reads_issue_again_under_lock` at `tests/cli.rs:61700` with an old preparation stop block, a known flaky test also seen in the round-01 audit, unchanged by this diff. It passed five times alone; the second full run exit 0 (14, 0, 68, 755 (754 passed, 1 ignored), 23, 0, 0).
- Round-05 tests exist at the lines the handoff names: `tests/cli.rs:14328`, `14411`, `14466`. D1 and D2 test claims pass; only the probe failure lines in the handoff are wrong (lead-4).
- `Contract notes`: empty in the handoff; `blt show B186` has no contract note IDs.
- Mutants M1 to M3 and the probes for lead-1 to lead-3 ran in `/tmp/opencode/b186-mut`, a copy of the worktree with its own target. The worktree was not changed. The copy and scratch files were deleted at the end.

## Not verified

- A real wall-clock run crossing the end of a peak in one driver process: the probes set `BLT_LOOP_TEST_NOW` and restart the driver. `peak_wait_active` reads `unix_now` on each tick, so the same state occurs on the first tick after the peak in one process. To confirm: a real-time probe that runs the driver across the peak end.
- Windows and macOS: not run; the peak CLI tests are `#[cfg(unix)]`. The changed code has no OS-specific calls.

# Audit: B186, round 06 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `0a47fd9d14e0`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. The fingerprint was the same after the audit. Later round: I read the round-06 changes in `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/cruise.rs` and `tests/cli.rs`, the round-06 tests, the round-05 decision, and the changed text. No other auditor report exists in round 06; this is the only report.

## Findings

### lead-1 (P2) A preparation role that waits for peak takes a place and has the wrong table row

- Kind: normal use
- Where: `src/loop/engine.rs:217-245` (`peak_wait_role_needed`), `src/loop/engine/driver.rs:323-325` (`issue_waiting_peak`), `src/loop/engine/driver.rs:341-360` (`issue_active_place`), `src/loop/cruise.rs:216-243` (`table_row`), `src/loop/engine/driver.rs:1104-1128` (`decide_and_act`, `NextStep::Dev`)
- Problem: `peak_wait_role_needed` maps `designer` only to `NextStep::Design`, `architect` only to `NextStep::Arch` and `contract-audit` only to `NextStep::ContractAudit`. On an open issue, `decide_and_act` starts these preparation roles from `NextStep::Dev` when the preparation note asks for them, and `next_step_kind` stays `Dev` (for example after designer when the next line is `dev, optionally after ...`). So a peak wait marker of designer, architect or contract-audit is treated as not needed. `peak_wait_active` and `peak_wait_pending` drop it. The table row falls to the last-role branch and says that old role is running, and a started issue (`started=1` or an old session dir) keeps an active parallel place while it only waits for peak. This breaks round-01 D1 and round-03 D2 ("an issue that only waits takes no place") and round-04 D2 for these roles.
- Reproduce: probe in a copy with `cruise_setup` and a profile where designer is `claude` free, architect is `claude` with `peak_hours` `mon-fri 01:00-04:00`, and dev, lead and closer are `claude` free. Two prepared issues: B1 with note `preparation: designer needed, architect needed, contract audit not needed, auditors lead: small`, and B2 with the note from `cruise_prepare`. Run `navigate cruise B1 B2 --parallel 1` at `2026-12-21T01:30:00Z` with `BLT_LOOP_WAIT=1`; wait for `Step: architect B1, agent claude, round 00, waits until 2026-12-21 04:00 UTC`; then run `navigate cruise` with `BLT_LOOP_WAIT=0` at the same clock. Observed table: `  B1  designer, round 00, running (claude)` and `  B2  waits for a free place`; observed events: no `Step: dev B2, agent claude, round 01, started`. Expected: `  B1  waits until 2026-12-21 04:00 UTC (claude)` and no old role as running; with `--parallel 1`, B2 starts `dev` while B1 waits for peak.

### lead-2 (P2) The round-05 D1 test does not check that the waiting issue starts after the holder frees its place

- Kind: normal use
- Where: `tests/cli.rs:14598-14611` (`loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`)
- Problem: round-05 D1 says "B2 waits for a free place and starts its lead only after B1 ends" and its "Done when" says "B2 starts after B1 frees the place". The test only asserts that the holder's dev `handoff written` line is before the waiting issue's lead start and closer start (`tests/cli.rs:14607-14608`). After the dev handoff the holder still runs its lead and closer and keeps its place. A code change that freed the place when the dev role ends, or let the waiting issue start while the holder runs lead or closer, would still pass this test.
- Reproduce: read `tests/cli.rs:14598-14611`: the ordering assertions use `holder_done`, the `Step: dev <holder> ... handoff written` line, not the holder close or its terminal state. I added an assertion that `Step: closer <holder>, agent claude, round 01, closed` is before the waiting lead start in the copy; the test passes with it.
- Expected: the test checks that the holder's close line (or closed state) comes before the waiting issue's lead start, and still fails on the code of round 05.

### lead-3 (P3) The full test gate did not pass in this audit run under host load

- Kind: rare system
- Where: command `cargo test --locked --quiet` in `/config/workspace/Billet-b186`
- Problem: the handoff says the full suite passes. Two runs in this audit exited 101: the first had 739 passed and 18 failed, the second 736 passed and 21 failed, with different sets. All failures are timing-sensitive tests with a 1 second `BLT_LOOP_WAIT`: for example the table shows both issues `waits for a free place` before the driver tick, or a test sees `running` where it expects a stop. The host load average was 122 to 171 on 22 cores from processes of other work. The two peak tests and `loop_engine_answer_refusals_and_cruise_stop_named` from the second failure set pass alone (3/3, 8 s and 19 s). The handoff's full-suite claim was not confirmed.
- Reproduce: run `cargo test --locked --quiet` while the host load average is above 100; read the failures; rerun each failed test alone.
- Expected: the full gate passes on a quiet host, or the base tests with 1 second waits are sturdier. This is not caused by the B186 diff and names no B186 code change.

## Verified claims

- Round-05 D1 (`tests/cli.rs:14563` `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`): passes in `cargo test --locked --quiet --test cli peak_hours`. I read assertions `tests/cli.rs:14607-14608`. Mutant (change `issue_waiting_peak` to use `!peak_wait_active(...).is_empty()`) fails at `tests/cli.rs:14607:5` with `Step: lead B1, agent claude, round 01, started`, `accepted` and `Step: closer B1, agent claude, round 01, started` before the other issue's dev handoff. Done for the point the test covers; lead-1 is the preparation role case.
- Round-05 D2 (`tests/cli.rs:14616` `loop_cruise_peak_hours_table_shows_a_free_place_wait_for_a_started_issue`): passes. I read assertions `tests/cli.rs:14656-14664`. Mutant (drop the `peak_wait_pending` branch in `table_row`) fails at `tests/cli.rs:14660:5` with table rows `B1  dev, round 01, running (claude)` and `B2  dev, round 01, running (claude)`. Done; lead-1 is the preparation role case.
- Round-05 D3 (`tests/cli.rs:14671` `loop_cruise_peak_hours_extra_after_the_peak_stops_on_a_fingerprint_mismatch`): passes. I read assertions `tests/cli.rs:14727-14740`. Mutant (drop the `fingerprint_stop` block in `start_due_extras`) fails at `tests/cli.rs:14727:5` with `Step: audit-3 B1, agent codex, round 01, started` and no `Stop: B1 round 01: fingerprint`. Done.
- Round-05 D4 (probe lines in the handoff evidence): I reran the three probes in the copy. Removing `self.start_due_extras(idx, &events)?` fails `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs` at `tests/cli.rs:14389:5` with `Step: audit-2 B1, agent claude, round 01, no findings` before `Step: audit-3 B1, agent codex, round 01, started`; dropping `.filter(|wait| wait.time > now)` in `peak_wait_active` fails `loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak` at `tests/cli.rs:14455:5` with `B2  waits until 2026-12-21 04:00 UTC (claude)`; dropping the `peak_wait_role_needed` check in `peak_wait_needed` fails `loop_cruise_peak_hours_table_hides_a_wait_of_a_role_not_needed` at `tests/cli.rs:14524:5` with `Step: lead B1, agent claude, round 01, accepted` then table `B1  waits until 2026-12-21 04:00 UTC (claude)`. The lines in the round-06 handoff match. Done.
- Round-05 decision D1 to D4 are all confirmed. The round-06 code claims match the code I read: `peak_wait_needed` and `peak_wait_active` are split, `peak_wait_pending` exists, `issue_waiting_peak` uses it, `start_due_extras` takes `IssueLock` and checks `fingerprint_stop`, and `table_row` shows `waits for a free place` for a pending marker after active peak waits and close waits.
- `Contract notes`: empty in the handoff; `blt show B186` has no contract note IDs.
- Gates in `/config/workspace/Billet-b186`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet --test cli peak_hours` exit 0, 18 tests passed (one earlier run had one timing failure in `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` under high system load, and the rerun passed). `cargo test --locked --quiet` ran twice and exited 101 both times under host load 122 to 171: first 14, 0, 68, and 758 tests (739 passed, 1 ignored, 18 failed); second 14, 0, 68, and 758 tests (736 passed, 1 ignored, 21 failed). See lead-3. The failed peak tests `loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak` (3/3) and `loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak`, and `loop_engine_answer_refusals_and_cruise_stop_named`, pass alone.
- Round-05 D1 to D4 test lines and claims in the round-06 handoff match the files; `tests/cli.rs:14607-14608`, `14660`, `14727` and the corrected probe lines `14389`, `14455` and `14524` are the lines the probes fail at.
- Mutants and probes ran in `/tmp/opencode/b186-mut`, a copy of the worktree with its own target. The worktree was not changed. The copy and scratch files were deleted at the end.

## Not verified

- The full default-thread `cargo test --locked --quiet` pass on a quiet host: my two runs failed timing tests under host load 122 to 171 (lead-3); failed tests pass alone. To confirm: rerun the exact command when the host load is low.
- A real wall-clock run of a preparation role crossing the end of a peak in one driver process: the probes use `BLT_LOOP_TEST_NOW`. To confirm: a probe that runs the driver across the peak end without a fixed clock.
- Windows and macOS: not run; the peak CLI tests are `#[cfg(unix)]`. The changed code has no OS-specific calls.

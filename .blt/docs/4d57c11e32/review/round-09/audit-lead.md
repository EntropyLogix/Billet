# Audit: B190, round 09 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 03182174575e untracked e69de29bb2d1). `blt-loop fingerprint` in `/config/workspace/Billet-b190` after my work gave the same value. Probes and mutants ran in a copy (`/config/workspace/Billet/tmp/b190-r09-lead/mut`, deleted at the end). Later round: I checked D1 to D3 of round 08, the handoff list of old issue reads (navigator note of 18:50), and made mutants for the behavior points with new tests.

## Findings

### lead-1 (P1) The full test suite fails at random: cruise `session wait` returns at the last close before the run ends

- Kind: normal use (a plain gate run on this machine)
- Where: `src/loop/cruise.rs:270-296` (`wait_cruise`: on a `Step: closer ... closed` line it stops waiting when any issue of the queue is not `closed`, `stopped` or `ended`); `src/loop/engine/driver.rs:895-907` (`decide_and_act` appends the report first and writes `state=closed` after it; the closer step line is written before that, in `process_completed`). Test `tests/cli.rs:57315-57318` (`loop_engine_session_wait_restarts_cruise_driver`).
- Problem: between the `closed` step line and `state=closed`, the issue that just closed still counts as "remaining", so the wait stops at once. Output then has the closer line and the report, but no `Run ended: ...` line, and ends with `Next: run blt-loop navigate cruise again` in place of `Next: none` (design T8). The end lines come only with one more call. The gate `cargo test --locked --quiet` failed in my run: `test result: FAILED. 722 passed; 1 failed` (panic at `tests/cli.rs:57318`). The handoff says the suite passed.
- Reproduce: `cargo test --locked --quiet` in the worktree (failed 1 of 1 run). Alone the test passed 12 of 12. Test binary `target/debug/build/blt/527ed119d5b6601a/out/cli-527ed119d5b6601a --exact loop_engine_session_wait_restarts_cruise_driver`, 60 at the same time, 3 times: 19 of 180 failed, all at `:57318`, all with `Next: run blt-loop navigate cruise again`.
- Expected: the wait does not take the issue whose closer just closed as remaining (or waits until its run state is written), so the call that sees the last close prints the end lines and `Next: none`. The test passes in 180 runs at 60 at the same time, and the full suite passes.

### lead-2 (P2) No test for the issue read after the close lock in `close ID --finish`, `--rebase` and `--check-base`

- Kind: normal use (parallel work)
- Where: `src/loop/close.rs:1677-1684` (`close_finish`), `:1745-1752` (`close_rebase_entry`), `:1809-1816` (`close_gate_entry`); the only test is `loop_close_by_hand_reads_issue_again_after_lock_wait`, for the show form (`close ID`, `:2152`).
- Problem: the navigator's note asked for a test for each place; the handoff names four reload places of close by hand, and only one has a test. Mutant M7 (`close_finish` uses the read made before the lock wait) passes all 152 tests with `close` in the name. Under M7, copy probe `probe_r09_close_forms_read_again_after_lock_wait`: B1 holds the close lock, `close B2 --finish --summary probe` waits (`waits for the close of B1`), B2 and B1 get `blt rework`, the wait ends, and B2 is closed: `Closed: B2 (accepted in round 01)`, status `closed`. The handed-over code refuses: `B2 is claimed: the closer works on an issue in review whose last decision is accepted.`, `Next: blt-loop dev B2`. Mutants M9 (`--rebase`) and M10 (`--check-base`) also pass all close tests; under them the probe gives a wrong refusal and `Next:` (`the closer can rebase only a linked branch ...`, `the code of B2 is in the main checkout ...`, `Next: run blt-loop close B2 and do the steps it prints`) in place of `B2 is claimed ...`, `Next: blt-loop dev B2`.
- Reproduce: in a copy, change `Close::new(fresh, ...)` to `Close::new(issue, ...)` in `close_finish` (M7), `close_rebase_entry` (M9) or `close_gate_entry` (M10); run `cargo test --test cli close`: all pass. Then run the probe above (the test `loop_close_by_hand_reads_issue_again_after_lock_wait` with the command `close B2 --finish --summary probe`, `close B2 --rebase`, `close B2 --check-base`).
- Expected: for `--finish`, `--rebase` and `--check-base`, a test waits behind a held lock, reworks the issue, frees the lock, and checks the refusal `B2 is claimed: ...` with `Next: blt-loop dev B2`, the issue not closed. M7, M9 and M10 each fail their test.

## Verified claims

Previous decision (round 08):

- D1 (closed issue stays closed in `navigate cruise stop`): code `src/loop/cruise.rs:721` skips `closed`, `stopped`, `ended`. Test `loop_engine_cruise_stop_keeps_closed_issue_closed` (`tests/cli.rs:59578`) runs both forms and checks no `Stopped: B1`, `Stopped: B2 (`, `Run ended: 2 issues: 1 closed, 1 stopped`, `Closed B1: `, B2 report line, no `stopped` file, `state=closed`. Passed in the full suite. Mutant M1 (skip only `ended`): killed. Done.
- D2 (stop in the launch window): `pause_before_launch` (`driver.rs:415`) runs at `:1475` with the issue lock held. Tests `loop_engine_cruise_stop_in_launch_window_stops_session` (checks `Stopped: B1 (dev, round 01, session ended)`, `Next: none`, `assert_no_session_running`, `Run ended: 1 issue: 0 closed, 1 stopped`) and `loop_engine_work_stop_in_launch_window_stops_session` (checks `Stopped: 01-dev`, the stopped line, no session, end line). Both passed. Mutant M2 (no lock at `cruise.rs:702`): killed. Mutant M3 (no lock at `session.rs:1607`): killed. Done.
- D3 (queued issue read again): `drive_issue` reloads at `driver.rs:463` before every decision. Test `loop_engine_queued_issue_is_read_again_before_decision` checks no `Stop: B2`, `Step: dev B2 ... started`, B2 closed, `Run ended: 2 issues: 2 closed, 0 stopped`. Passed. Mutant M4 (no reload at `:463`): killed. Done.

Handoff list of old reads (navigator note: a test for each place):

- Engine waiting for a place: as D3. Confirmed.
- Engine before a role start: reload at `driver.rs:1447`, `same_issue_decision` at `:1453`. Test `loop_engine_role_start_reads_issue_again_after_preparation` (both modes) passed. Mutant M5 (`same_issue_decision` check made `false`, my own, not the dev's reload mutant): killed.
- Engine at stop and answer: `process_answer` reloads at `:478`; `answer` reloads under the lock (`answer.rs:127-137`). Test `loop_engine_answer_reads_issue_again_under_lock` passed. Mutant M6 (no reload in `answer`): killed.
- Engine at close: reload at `:463`. Test `loop_engine_close_wait_reads_issue_again` passed; mutant M4 killed it too.
- `navigate cruise stop`: reload under the lock at `cruise.rs:707`. Test `loop_engine_cruise_stop_reads_issue_again_under_lock` passed. Mutant M8 (fresh read dropped): killed.
- `session stop`: reload at `session.rs:1613`. Test `loop_engine_session_stop_reads_issue_again_under_lock` passed in the full suite (no own mutant; the lock mutant M3 covers the same function).
- Close by hand: show form confirmed by its test; `--finish`, `--rebase`, `--check-base` have no test: lead-2.

Mutants (later round: points with new tests and high cost): M1, M2, M3, M4, M5, M6, M8 killed; M7, M9, M10 not caught (lead-2). Points with no mutant: text of roles and README (text points, no change this round), `end_events` fresh load (only the end lines; covered by the D1 test output).

Lock order: issue lock, then queue lock, in the engine (`drive_issue` then `remove_from_cruise_queue`), in `stop_command` (`:702`, then `:713`) and in `session stop`; no path takes the queue lock and then an issue lock. `stop_command` takes several issue locks in ID order. Read, no deadlock found.

Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` pass; `cargo test --locked --quiet`: lib 14, blt-loop unit 62, cli 722 passed and 1 failed (lead-1), 1 ignored. No `blt-loop _engine` process left after the suite and after my probes. No code comments added (`git diff main -- src`).

Contract notes: the handoff says `None.`; the description names no contract note IDs. No finding.

## Not verified

- `work ID` and `navigate cruise ID` for the same issue at the same time: both read "not busy" (`work.rs:273`, `cruise.rs:445` `busy_issue`) and then write the run file with no issue lock, so by reading both could start an engine. Copy probe `probe_r09_work_and_cruise_start_together`, 10 runs: `work` always won, cruise refused, one dev call. A delay hook between the check and the write would confirm or close it.

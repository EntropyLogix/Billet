# Audit: B190, round 08 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff a9c89a63c4e0 untracked e69de29bb2d1). `blt-loop fingerprint` in `/config/workspace/Billet-b190` after my work gave the same value. Probes and mutants ran in a copy (`/config/workspace/Billet/tmp/b190-r08-lead/repo`, deleted at the end). Later round: I checked D1 to D6 of round 07, the new lock path as a whole (engine, `answer`, `session stop`, `navigate cruise stop`), and made mutants for the behavior points with new tests.

## Findings

### lead-1 (P1) `navigate cruise stop` makes a closed issue of the run a stopped one

- Kind: normal use
- Where: `src/loop/cruise.rs:706-760` (`stop_command`: for each target in the queue it writes `StoppedInfo` and `state=stopped` with no check of the run state); closed issues stay in the queue (only `driver.rs:546` and `session.rs:1647` take an issue out, both for `stop`).
- Problem: in a cruise run of B1 and B2, B1 closed and B2 was at a `preparation` stop. `navigate cruise stop` printed `Stopped: B1 (closer, round 01, not running)` and `Stopped: B2 (dev, round 00, not running)`. The next `navigate cruise` printed `Run ended: 2 issues: 0 closed, 2 stopped`, `B1  stopped: stopped, round 01`, and no report line of B1. The run state of B1 was changed from `closed` to `stopped`. By reading, `navigate cruise stop B1` for a closed B1 takes the same path.
- Reproduce: copy probe `probe_r08_stop_all_keeps_closed_issue`: `cruise_setup`, two issues, `cruise_prepare` on the first only, `navigate cruise B1 B2` until `Step: closer B1 ... closed` and `Stop: B2`; then `navigate cruise stop`, then `navigate cruise`.
- Expected: a stop does not change an issue that is closed (or already stopped). It prints no `Stopped:` line for it, and the end lines keep it: `Run ended: 2 issues: 1 closed, 1 stopped` with the report line of B1 (design V6, T8). A test for this.

### lead-2 (P2) No test for the issue lock of `navigate cruise stop` and `session stop`

- Kind: normal use (timing)
- Where: `src/loop/cruise.rs:702` (`stop_command` takes `IssueLock`), `src/loop/session.rs:1607` (`session_stop` takes `lock_issue` for an engine run); the engine holds the lock from the recheck after `prepare_engine_role` to the end of `launch_engine_role` (`src/loop/engine/driver.rs:1440-1490`).
- Problem: D3 rests on two parts: the recheck after preparation, and the lock that makes a stop wait while the engine launches the session. The tests `loop_engine_cruise_stop_while_role_starts_starts_no_session` and `loop_engine_work_stop_while_role_starts_starts_no_session` stop only in the preparation window (the `claim` wait), where the lock is free. Mutant M3 (no lock in `stop_command`) and mutant M4 (no lock in `session_stop`) pass both tests. With a 3 s delay before `launch_engine_role` (probe only), M4 left session `01` (dev) running after `session stop B1` returned; with the code as handed over, both commands waited, stopped the session and printed it (`Stopped: B1 (dev, round 01, session ended)`, `Stopped: 01-dev`), and no session ran.
- Reproduce: in a copy, remove the lock line at `cruise.rs:702` (M3) or make `session.rs:1607` take no lock (M4); run the two tests: they pass. Copy probe `probe_r08_stop_in_launch_window` (delay in the launch window by an env value in a copy, `navigate cruise stop` and `session stop` 1.5 s after the claim ends): fails under M3 and M4, passes on the handed-over code.
- Expected: a test stops the issue while the engine is in the launch window (after the recheck, before the session has its pid) for both commands, checks that no session runs after the command and that the `Stopped:` line names the session, and fails with M3 and with M4.

### lead-3 (P2) An issue that waits for a free place is decided from the read made when it joined the run

- Kind: normal use
- Where: `src/loop/engine/driver.rs:131-160` (`tick_cruise` loads an issue once, when it joins the queue), `:456-458` (`drive_issue` reloads only when `stale`; `stale` is set only after a launch, `:1483`), `:881` (`decide_and_act` uses that issue).
- Problem: D1 says the engine decides only from an issue read after it knows no session runs. An issue that waits for a free place keeps the read from the time it joined the run, sometimes for hours. In a cruise of B1 (prepared) and B2 (no preparation note), parallel 1, I wrote a full preparation note on B2 (by `navigator`) while B1's dev ran. After B1 closed, the engine printed `Stop: B2 round 00: preparation` with `Designer: not reviewed ...`, as if the note did not exist. The same old read applies to every other change while the issue waits (a claim, status, notes, blockers). Mutant M11 (no `stale` reload at `:456`) passes every D1 test, so that reload is not what keeps D1.
- Reproduce: copy probe `probe_r08_queued_issue_read_late`: `navigate cruise B1 B2` with `CRUISE_SLEEP=dev:4`; then `blt note B2 --by navigator "preparation: designer not needed, architect not needed, contract audit not needed, auditors lead: small"`; then `navigate cruise` until `Stop: B2` or `Run ended`.
- Expected: the engine reads the issue again before each decision when no session runs (also for an issue that never started in this run). In the probe, B2 starts the dev with no `preparation` stop. A test for this.

## Verified claims

Previous decision (round 07):

- D1: checked. `drive_issue` (`driver.rs:416-470`) holds the issue lock, runs `process_completed`, and loops when an ended session has no `engine_done` (`:448-455`). `loop_engine_session_end_in_window_does_not_start_role_twice` (`tests/cli.rs:59120`) asserts one `started` line and one `cruise-calls` line per dev, lead, closer, in `work` and cruise; passed in the full suite. `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` (16 threads x 10) passed. Mutant M1 (`if false && unprocessed`) fails the window test. The decision-time read is lead-3.
- D2: checked. `navigate cruise` add, new run and `stop` load the issue and use `issue.id` (`cruise.rs`); the three tests at `tests/cli.rs:59243`, `:59298`, `:59354` passed. Mutants M7 (stop compares typed ID), M8 (add compares typed ID), M9 (new run keeps typed ID): each fails its test. Mutant M6 (driver keeps queue text as the ID, `driver.rs:150`) passes all three; not a finding: every queue writer (`cruise.rs:145-163`, `:584`, `:779`, `engine.rs:1030-1036`) now stores `issue.id`, so the driver mapping only acts on a queue written by older code.
- D3: checked, with lead-2. The recheck after `prepare_engine_role` (`driver.rs:1440-1447`): mutant M2 (`if false {`) fails both D3 tests. Probe in the launch window: both stop commands wait for the lock and stop the session.
- D4: checked. `new_events` (`engine.rs:654-664`) reads from 0 when the file is shorter or the prefix hash differs. `loop_engine_shorter_events_file_reads_from_start` passed; mutant M5 (return nothing on reset) fails it.
- D5: checked. `contract_audit_limit_reached` (`driver.rs:1298-1305`) is the one rule. Mutant M10 (`count > limit`) fails `loop_engine_contract_audit_limit_from_status_audit_step` and `loop_engine_contract_by_hand_and_audit_limit`.
- D6: checked by reading `loop/roles/supervisor.md:9-10` (`Run only {{LOOP}} commands and {{BLT}} show {{ID}}. Read loop documents.`); `grep -rn 'notes of step' loop src` gives nothing; `loop_prompts` passed in the full suite.

Lock path as a whole (by reading): `lock_issue` is a `File::lock` on `issue.lock` (`engine.rs:106-116`). Takers: engine (`driver.rs:418`, `:1440`), `answer` (`answer.rs:125`), `session stop` (`session.rs:1607`), `navigate cruise stop` (`cruise.rs:702`, all targets in sorted order). Lock order is issue lock, then queue lock or close lock, in every taker; no taker holds the queue lock and then takes an issue lock. The engine does not wait for the close lock under the issue lock (`acquire_run` is not blocking, `driver.rs:1206`). `detach` returns only after the session's pid file exists (`session/process.rs:466-495`), so a stop under the lock sees the pid.

Gates in `/config/workspace/Billet-b190`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14, unit 62, cli 713 passed 1 ignored, loop_prompts 23); `ps -eo args= | grep -c '[_]engine'` gave 0 after it.

Mutants (copy, only the tests of the point): M1, M2, M5, M7, M8, M9, M10 caught; M3, M4 not caught (lead-2); M6 not caught (not reachable, above); M11 not caught (lead-3). No mutant for D6 (text).

## Not verified

- An engine restart while the lock is free during `prepare_engine_role` (after the `claim`, before launch): by reading, the new engine sees the issue claimed by `dev` with no session and starts the dev again; not run.
- The closer or another role's `blt` commands during the time the stop commands hold the issue lock: the lock is not taken by role sessions, so I found no wait; not run under load.

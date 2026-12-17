# Audit: B190, round 07 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B190`: matches the handoff (HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff fb3fd585f4c1 untracked e69de29bb2d1). `blt-loop fingerprint` in `/config/workspace/Billet-b190` after my work gave the same value. Probes and mutants ran in a copy (`/config/workspace/Billet/tmp/b190-r7-lead/`, deleted at the end). This is a full round with the first-round rules for the whole change, as the navigator note of 2026-12-17 16:26 asks.

## Findings

### lead-1 (P1) The engine starts a role again when a session ends between its two checks

- Kind: normal use
- Where: `src/loop/engine/driver.rs:385-409` (`drive_issue`: `process_completed`, then `issue_has_running`, then `decide_and_act`), `:819-822` (`decide_and_act` uses `self.issues[idx].issue` with no reload), `:519-532` (`process_completed` reloads the issue only when it takes an ended session).
- Problem: `process_completed` finds no ended session because the session still runs. The session then ends before `issue_has_running`, so that check finds no running session. `decide_and_act` then works from the issue as it was read before the session ended, and starts the same step again. This is the cause of the handoff's "not reproduced" failure of `loop_modes_same_steps_and_stops` (a second `Step: closer B1, ..., started`). For the closer, the second session found nothing to do. The same path starts a second lead (status still `review`, no decision in the old snapshot) or a second dev, and both write the round's documents.
- Reproduce: in a copy, a test that runs the `work` flow of `accepted_closed` (`cruise_setup`, `cruise_prepare`, `work ID`, `session wait ID --timeout 2` until `Next: none`) 160 times in 16 threads. 4 of 160 runs printed `Step: closer B1, agent claude, round 01, started` twice. `cruise-calls` had `closer claude B1` twice. Session `04` (closer, `engine_done` missing) logged `blt-loop: B1 is closed and its registry files are committed: the closer has nothing left to do.` An earlier run of `engine_run_scenario("accepted_closed", "work")` gave 1 bad run in 160.
- Expected: the engine starts each step once. It decides only from an issue read after it knows that no session of the issue runs, and it does not start a role when a session ended between the checks. A test makes a session end in that window (or runs the flow many times) and checks one `started` line and one call per role.

### lead-2 (P1) `navigate cruise` does not match an ID given as a number or in other letter case

- Kind: normal use
- Where: `src/loop/cruise.rs:427-455` (add to a running run: `queue.contains(id)` and `to_add.push((id.clone(), issue))` use the typed ID; `new_issue_state` resets the state), `:504-520` (new run: `seen` holds typed IDs), `:658-668` (`stop_command` matches typed IDs), `src/loop/engine/driver.rs:136-151` (the driver keys issues by queue text).
- Problem: blt takes `1` and `b1` for `B1` (the project's rules let a person give only the number). With B1 in the run at a stop, `navigate cruise 1` printed `Added:   1`, reset B1's state and wrote the queue `B1\n1\n`. `navigate cruise b1` then gave `B1\n1\nb1\n`. The driver ran three items for one issue: each call printed three `Stop:` blocks (`Stop: B1`, `Stop: 1`, `Stop: b1`), and `answer B1 prepare ...` was refused with `B1 has no stop to answer.` When a session of B1 ran, `navigate cruise 1` was refused with `B1 has a running run or session; cruise starts no second one.`, not `Already in the run: B1`. A new run `navigate cruise B1 1` printed `Added:   B1, B1`, two `B1` rows and `Run ended: 2 issues: 2 closed, 0 stopped` for one issue. By reading: `navigate cruise stop 1` matches no queue ID and stops nothing.
- Reproduce: copy probes `probe_r7_number_id_added_while_issue_at_stop`, `probe_r7_number_id_added_to_running_cruise`, `probe_r7_new_run_number_and_id` (outputs above).
- Expected: cruise compares IDs after it loads them (`issue.id`). `navigate cruise 1` or `b1` with B1 in the run prints `Already in the run: B1`, keeps B1's state and keeps one queue line. `navigate cruise B1 1` adds B1 once (`Added:   B1`, `Run ended: 1 issue: ...`). `navigate cruise stop 1` stops B1. Tests for each.

### lead-3 (P1) A stop while the engine starts a role leaves a session running

- Kind: normal use (timing; the probe makes the window longer with a slow `blt claim`)
- Where: `src/loop/cruise.rs:705-735` (`stop_command` writes the stopped state, then `stop_sessions_of`), `src/loop/session.rs` `stop` (engine branch: writes `state=stopped`, then stops the running sessions), `src/loop/engine/driver.rs:385-409` and `:1313-1392` (the run state is read once at the start of `drive_issue`; `start_named_role` starts the session without a new check).
- Problem: the stop commands see no running session and end the run, but the driver is inside `start_named_role` and starts the session after it. `navigate cruise stop` printed `Stopped: B1 (dev, round 00, not running)` and `Next: none`. 6 s later session `01` (dev) had a pid and no `exit`, and the run had ended. The end lines printed `Step: dev B1, agent claude, round 01, started` after the stop. In `work`, `session stop B1` printed `No session of B1 was running.` and `The run of B1 is stopped; ...`; then a dev session ran in the same way. Report 2 named this window under "Not verified".
- Reproduce: copy probes `probe_r7_cruise_stop_while_role_starts` and `probe_r7_work_session_stop_while_role_starts`: a `blt` wrapper sleeps 4 s on `claim`; `navigate cruise ID` (or `work ID`), then `navigate cruise stop` (or `session stop ID`); look at `sessions/01/pid`, `exit` and `cruise-calls`.
- Expected: when `navigate cruise stop` or `session stop ID` returns, no role session of the stopped issue runs, and the engine starts none later. The stop line names the session it stopped. A test with a delay in the role start checks this for both commands.

### lead-4 (P3) A shorter events file makes readers lose events and print a cut line

- Kind: forced failure (I removed the events file)
- Where: `src/loop/engine.rs:602-647` (`peek_new_events`, `consume_events` use the old offset with no check that the file is now shorter).
- Problem: at a `work` stop I removed the `events` file of the issue, then answered. The next `session wait` calls printed no `Step:` line of dev, lead or closer. The first printed line was `1 review round, 3 sessions, wall time 1s, ...`, the end of the line `Run of B1: ...`, cut at the old offset.
- Reproduce: copy probe `probe_r7_events_file_removed`.
- Expected: when the events file is shorter than the reader's offset, the reader reads from the start of the file; no event is lost and no line is cut.

### lead-5 (P3) No test for the contract audit limit when `status` names the contract audit

- Kind: normal use
- Where: `src/loop/engine/driver.rs:973-981` (`NextStep::ContractAudit`: `count >= limit && contract_audit_is_next`).
- Problem: the mutant `if false {` at this check is caught by no test (`loop_engine_contract_by_hand_and_audit_limit`, `loop_engine_go_to_dev_answer`, `loop_modes_same_steps_and_stops` pass). The tests reach `contract audit limit` only through the `NextStep::Dev` check at `:999-1005`.
- Reproduce: in a copy, change line 976 to `if false {`; run the three tests; they pass.
- Expected: a test reaches the limit when `status` gives `blt-loop audit ID` for an issue not in review, and fails with this mutant; or one place holds the limit rule.

### lead-6 (P3) The supervisor text names notes of step 1 that no longer exist

- Kind: normal use
- Where: `loop/roles/supervisor.md:9-10` (`Run only ... and the notes of step 1.`).
- Problem: step 1 now only tells the person the `Profile:` line; the supervisor writes no note by hand (`answer` writes the notes). The limit has no meaning, against the AGENTS.md rule for agent texts (one meaning).
- Reproduce: read `loop/roles/supervisor.md` lines 9-10 and step 1.
- Expected: the limit names only what the supervisor runs (`{{LOOP}}` commands and `{{BLT}} show {{ID}}`).

## Verified claims

Round-06 decision:

- D1 (stopped states before the queue change): `src/loop/cruise.rs:658-735` read; one queue lock writes the stopped states, then the queue. My mutant (queue written in the first lock, states for all targets) fails `loop_engine_cruise_stop_writes_states_before_queue_change`. Done. lead-3 is another window (a role start), not this order.
- D2 (no stop mark line in reader output): `assert_no_stop_mark` used in the four stop block tests. My mutant (`strip_stop_marks` keeps every line) fails `loop_engine_repeated_stop_block_appended_and_printed_once`. Done.

Gates, run by me in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 62, 704 passed with 1 ignored, 23); after it, `ps -eo args= | grep -c '[_]engine'` gave 0. `cargo check --locked --target x86_64-pc-windows-msvc --bins` (own target dir) exit 0.

Handoff claims: D1 and D2 evidence lines and tests: checked above. "One earlier full test run failed once": reproduced and explained (lead-1).

First-round cases:

- Files missing: checked by a probe (events file removed: lead-4). Not made by the tool or empty: the suite tests `loop_engine_invalid_stop_file_is_treated_as_missing` and `loop_engine_empty_queue_ends_and_start_is_all_or_nothing` pass. Unreadable: not used here, because the engine's files are in the person's own state folder; a file it cannot read is read as missing (`read_stop`, `read_answer`, `read_settings` return none).
- A tool failing in the middle: checked by a probe (slow `blt claim` during a stop: lead-3) and by the suite (`loop_engine_failed_rework_gives_failed_stop`, mutant `rework-answer-noop` caught).
- Parallel work: checked by probes (16 parallel `work` flows: lead-1; two stop commands: lead-3) and by the close lock mutants below.
- The repository (submodules, nested checkouts, renames, long histories): not used here, because the engine adds no Git work of its own; it calls the existing worktree creation (now under a lock, mutant caught), fingerprint and close code.
- The system: another OS: Windows type check passes; not run on Windows or macOS. A file system that ignores letter case: the same kind of input, IDs in other letter case, gives lead-2. Long paths: not used here, because the state paths are those of today. Another git version: not used here, same reason as the repository.
- A run started again or stopped in the middle: checked by the suite (`loop_engine_restart_takes_over_running_session`, `loop_engine_session_wait_restarts_cruise_driver`, mutants caught) and by probes (stop in the middle of a role start: lead-3).

Mutants (copy of the repository; each changes one point; only the named tests run):

| Contract point | Mutant | Result |
| --- | --- | --- |
| `changes needed` is a stop only in cruise | stop in `work` too | caught |
| restart takes over a running session | decide while a session runs | caught |
| a run that ended is never started again | no end check in `start_driver_locked` | not caught; equal behavior: every caller checks the end mark first (`wait_work`, `wait_cruise_issue`, `answer`, `navigate cruise`) |
| `--parallel N` | free places fixed to 99 | caught |
| an issue at a stop takes no place | stop counts as a place | caught |
| an issue waiting for the close lock takes no place | waiting counts as a place | caught |
| an answered issue goes first | same sort key for all | caught |
| close lock by hand held until the close step ends | `by hand` record free | caught |
| every close form takes the lock | `take_close_lock` returns at once | caught |
| lock free when the driver is gone | never free | caught |
| archive forms take the lock / free when the process is gone | no lock / never free | caught / caught |
| `--finish` frees the lock | no release | caught |
| lock free when the issue left the close step | rule removed | caught |
| wait time out refuses | goes on | caught |
| engine closes under the lock | `busy_holder` and `acquire_run` never busy | caught (the `busy_holder` change alone is equal behavior: `acquire_run` still waits) |
| answer refuses an answer the stop does not take | check removed | caught |
| note by `supervisor` or `navigator` | always `supervisor` | caught |
| `--reason` needed; bad values refused | check removed / any value | caught / caught |
| preparation and contract audit notes by `navigator` count | only `supervisor` | caught |
| choices read only before the first `: ` | whole note | caught |
| full note without auditors gives `auditors` | stop removed | caught |
| `auditors` stop after preparation with no full note; answer writes `not asked` | stop removed / other words | caught / caught |
| `prepare` words | `no` gives `needed` | caught |
| `not ready` (claimed by other name, blocked) | case removed | caught |
| next agent on a usage limit | same entry | caught |
| one retry, then `failed` | no retry | caught |
| `session start` refused while a run holds the issue | refusal removed | caught |
| worktree creation one at a time | lock removed | caught |
| `navigate cruise stop` stops sessions | no session stop | caught |
| extra auditors all at once, then the lead | one at a time | caught |
| fingerprint check | no check | caught |
| round limit; `one-more-round` | no limit / no change | caught / caught |
| `status ID` at a stop | no block | caught |
| options on a running run refused (T9) | not refused | caught |
| `config --show` shows `parallel` | not shown | caught |
| ended run read once more | removed without printing | caught |
| contract audit limit | `NextStep::Dev` check off / `NextStep::ContractAudit` check off | caught / not caught (lead-5) |
| `work` refused for a cruise issue and cruise for a `work` issue | check removed (each) | caught |
| `answer stop` takes the ID out of the queue | not removed | caught |
| a closer question frees the close lock | not freed | caught |
| `work` and cruise restart the driver from `session wait` | no restart (each) | caught |
| `rework` answer runs `blt rework` | no rework | caught |
| `Stops:` line of `work` | removed | caught |

Points with no mutant: closer sessions of the engine pass their own run's lock (a mutant makes every close test wait 540 s; every closing test depends on it and passes); texts and documents (README sections, role texts, T1 to T10 wording) need none.

## Not verified

- Whether lead-1 also gives a second lead or dev session in practice: I saw only a second closer (4 of 160 runs). By reading, the same path starts any role. A run with a long-running lead or dev stub that ends in the window would confirm it.
- A race in `answer` (`src/loop/answer.rs:292-293`): it writes the answer file, then removes the stop file; if the driver takes the answer and writes a new stop between the two, `answer` removes the new stop. I did not probe it; the window is one file operation. A probe with a delay between the two calls would confirm it.

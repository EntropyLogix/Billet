# Handoff: B190, round 08

## Summary

Round 08 fixes D1 to D6 of round 07. The state race of D1 and D3 is
fixed on the whole path with one per-issue lock: the engine holds it for
read, check and act; stop commands and `answer` take it too. One engine
path reads the issue only after it knows no session runs, and role
start prepares outside the lock and rechecks state before it launches.
IDs in cruise are canonical `issue.id` values; shorter or replaced event
files reset the reader; the contract audit limit rule is in one place;
the supervisor text names only commands it runs.

## Changes

- `src/loop/engine.rs`: `lock_issue` and `IssueLock` (file `issue.lock`
  in the issue state folder); event offset files store offset and prefix
  hash; `new_events` reads from the start when the file is shorter or
  the prefix hash differs.
- `src/loop/engine/driver.rs`: `drive_issue` takes the issue lock and
  loops: `process_completed`, terminal/stop/answer checks, pause hook
  for tests, running check, unprocessed ended-session check, reload
  when `stale`, then `decide_and_act`. Every decision uses the issue
  after no session runs. `start_named_role` releases the lock around
  `prepare_engine_role`, reacquires it, checks terminal/stop/answer,
  then launches and records `started`. `contract_audit_limit_reached`
  is one rule for both contract audit paths. Cruise queue entries map
  to loaded `issue.id`; `queue_ids` keeps the queue text.
- `src/loop/session.rs`: split `prepare_engine_role` and
  `launch_engine_role`; `session_stop` takes the issue lock for engine
  runs.
- `src/loop/cruise.rs`: `navigate cruise` add/new run and `stop` load
  issues and use `issue.id` (canonical, deduplicated); `stop_command`
  takes all target issue locks in sorted order, writes all stopped
  states first, stops sessions under the locks, then changes the queue.
- `src/loop/answer.rs`: reads stop, checks, writes the note and answer,
  and clears the stop under the issue lock.
- `loop/roles/supervisor.md`: limits name only `{{LOOP}}` commands and
  `{{BLT}} show {{ID}}`; snapshots `profile`, `run`, `skill-paths`
  updated.
- `tests/cli.rs`: pause hook `BLT_LOOP_TEST_PAUSE_FILE` test path,
  `CRUISE_HOLD`/`CRUISE_HOLD_FILE` stub hook, claim wait wrapper, tests
  for D1 to D5 and the 160-run repeat test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: engine starts a step once after a session ends in the window | `src/loop/engine/driver.rs:416` `drive_issue` holds `IssueLock`, loops on `unprocessed` ended sessions and reloads stale issue before `decide_and_act`; `src/loop/engine.rs:106` `lock_issue`; `src/loop/engine/driver.rs:1385` `start_named_role` rechecks state. Test `tests/cli.rs:59120` `loop_engine_session_end_in_window_does_not_start_role_twice`: pause hook at `driver.rs:407` lets a held role session end in the window; work holds dev and closer, cruise holds lead and closer; asserts one `Step: ... started` line and one agent call per dev, lead, closer, and closed. Passed. Mutant: remove `unprocessed` loop and stale reload in `drive_issue`; test failed with repeated starts/failed stops; restored code passed. |
| D1 repeat: 16-thread 160-run `work` `accepted_closed` flow | Test `tests/cli.rs:59523` `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` runs 16 threads x 10 flows; asserts one `started` line per dev, lead, closer. Passed (`finished in 9.41s`). `loop_modes_same_steps_and_stops` passed in the full suite. |
| D2: canonical IDs in cruise add, new run and stop | `src/loop/cruise.rs:635` `stop_command` and the `run` add/new-run loops load the issue and use `issue.id`; `src/loop/engine/driver.rs` `tick_cruise` loads queue text to `issue.id` and keeps `queue_ids`. Tests: `tests/cli.rs:59243` at stop checks `Already in the run: B1`, no `Added:`, queue `B1` once, stop bytes unchanged; `:59298` running session checks `Already in the run: B1`, running row, queue once, `navigate cruise stop 1` prints `Stopped: B1 (dev, round 01, session ended)`, one dev call; `:59354` new run `B1 1` checks `Added:   B1`, queue `B1`, `Run ended: 1 issue: 1 closed, 0 stopped`, one call per dev, lead, closer. All passed. Mutant: compare/push typed IDs in those three places; all three tests failed; restored code passed. |
| D3: stop during role start starts no session | `src/loop/cruise.rs:635` `stop_command` locks all target issues, writes all stopping states before queue change, stops sessions under the locks; `src/loop/session.rs:1597` `session_stop` locks engine runs; `src/loop/session.rs:727` prepare and `:778` launch are split, `driver.rs:1385` rechecks terminal/stop/answer after reacquiring lock before launch. Tests `tests/cli.rs:59148` (cruise `navigate cruise stop`) and `:59205` (work `session stop`), 3 rounds each, with a `blt` wrapper that blocks on `claim` until state stopped; assert `Stopped:`/stopped message, `Run ended: 1 issue: 0 closed, 1 stopped`, no `Step:`/`Stop:` line, no agent stub call, no session directories. All passed. Mutant: remove post-prepare state check; both tests failed with `Step: dev B1, ... started`; restored code passed. |
| D4: shorter or replaced events file reads from start | `src/loop/engine.rs:654` `new_events` resets start to 0 when `offset > len` or prefix hash differs; `:667` `peek_new_events` and `:685` `consume_events` use it; offset file stores offset + FNV hash. Test `tests/cli.rs:59395` removes `events` at a work preparation stop, answers, waits to close; asserts all six `Step:` lines exactly and the full report line, `Run ended: 1 issue: 1 closed, 0 stopped`, `Next: none`. Passed. Mutant: old slice from offset with no hash/shorter check; test failed with no `Step:` lines and a cut report line; restored code passed. |
| D5: contract audit limit via status audit step and one rule place | `src/loop/engine/driver.rs:1298` `contract_audit_limit_reached` is the one rule used by `NextStep::ContractAudit` and `NextStep::Dev`. Test `tests/cli.rs:59466`: issue claimed by contract-auditor with `contract-audit.md` no findings and a contract-auditor note; status `Next: blt-loop audit B1`; `navigate cruise --rounds 1` prints `Stop: B1 round 00: contract audit limit`, `Count: 1 of 1`, no auditor `started`. Passed. Mutant: disable the limit condition in `contract_audit_limit_reached`; this test and `loop_engine_contract_by_hand_and_audit_limit` failed; restored code passed. |
| D6: supervisor text names only commands it runs | `loop/roles/supervisor.md:9` reads ``Run only `{{LOOP}}` commands and `{{BLT}} show {{ID}}`. Read loop documents.``; snapshots `tests/snapshots/loop/work/{profile,run,skill-paths}/expected.json` updated; `cargo test --locked --test loop_prompts -- --quiet` passed 23 tests; `grep -rn 'notes of' loop/roles/supervisor.md` gives no match. |
| Whole path: answer lock | `src/loop/answer.rs:125` takes `engine::lock_issue` before stop read/check/note/answer/clear, drops it before starting a driver; `cargo test --locked --quiet` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: exit 0; lib 14 passed; blt-loop unit 62 passed; cli 713 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0 after the full suite.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; output below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff a9c89a63c4e0 untracked e69de29bb2d1

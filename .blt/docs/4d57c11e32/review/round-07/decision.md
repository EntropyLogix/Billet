# Decision: B190, round 07

## Verdict

changes needed

## Changes

### D1 (P1) lead-1: The engine starts a role again when a session ends between its two checks

- Change: the engine starts each step once. It decides the next step only from an issue read after it knows that no session of the issue runs. When a session ends between "no ended session" and "no running session", the engine takes that ended session first and starts nothing new in that pass. This holds for every role (designer, architect, contract audit, dev, extra auditors, lead, closer), in `work` and in cruise.
- Where: `src/loop/engine/driver.rs:385-409` (`drive_issue`), `:519-532` (`process_completed`), `:819-822` (`decide_and_act` with no reload); test in `tests/cli.rs` near `loop_modes_same_steps_and_stops`.
- Done when: a test makes a role session end in that window (for example a hook or delay between the two checks, or a stub that ends at a set time) and checks one `Step: ROLE ID, ..., started` line and one agent call per role, for the closer and for the lead or dev. The 16-thread run of the `work` `accepted_closed` flow (160 runs) gives no second `started` line. `loop_modes_same_steps_and_stops` still passes.

### D2 (P1) lead-2: `navigate cruise` does not match an ID given as a number or in other letter case

- Change: `navigate cruise [ID...]` and `navigate cruise stop [ID...]` compare and store IDs after they load the issue (`issue.id`). With B1 in the run, `navigate cruise 1` or `b1` prints `Already in the run: B1`, keeps B1's state, and the queue has B1 once; this is the same when a session of B1 runs. A new run `navigate cruise B1 1` adds B1 once (`Added:   B1`; at the end `Run ended: 1 issue: ...`). `navigate cruise stop 1` stops B1.
- Where: `src/loop/cruise.rs:427-455`, `:504-520`, `:658-668`; `src/loop/engine/driver.rs:136-151`; tests in `tests/cli.rs` near `loop_engine_cruise_add_dedupes_ids`.
- Done when: tests for the add to a running run (issue at a stop, and issue with a running session), the new run with `B1 1`, and `stop 1` pass and check the printed lines, the queue file and one agent call per role; a mutant that compares the typed ID fails them.

### D3 (P1) lead-3: A stop while the engine starts a role leaves a session running

- Change: when `navigate cruise stop [ID...]` or `session stop ID` (engine run) returns, no role session of the stopped issue runs, and the engine starts none for it later. The `Stopped:` line (V6) names the session it stopped.
- Where: `src/loop/cruise.rs:705-735` (`stop_command`), `src/loop/session.rs` (`stop`, engine branch), `src/loop/engine/driver.rs:385-409`, `:1313-1392` (`start_named_role`); tests in `tests/cli.rs` near `loop_engine_cruise_stop_writes_states_before_queue_change`.
- Done when: a test with a delay in the role start (for example a `blt` wrapper that sleeps on `claim`) runs `navigate cruise stop` and, in `work`, `session stop ID` while the role starts; after the command and a wait, no session of the issue runs, the agent stub was not called (or its session was stopped and named), and the end lines have no `started` line after the stop.

### D4 (P3) lead-4: A shorter events file makes readers lose events and print a cut line

- Change: when the events file is shorter than a reader's offset (`navigate cruise`, `session wait ID`), the reader reads from the start of the file. No event is lost and no line is cut.
- Where: `src/loop/engine.rs:602-647` (`peek_new_events`, `consume_events`).
- Done when: a test removes the events file of a `work` run at a stop, answers, waits to the end, and sees every `Step:` line whole (`Step: dev ... started` to `Step: closer ... closed`) and no cut line.

### D5 (P3) lead-5: No test for the contract audit limit when `status` names the contract audit

- Change: a test reaches `contract audit limit` when `status` gives `blt-loop audit ID` for an issue that is not in review (the `NextStep::ContractAudit` check), or one place holds the limit rule for both paths.
- Where: `src/loop/engine/driver.rs:973-981`, `:999-1005`; test in `tests/cli.rs` near `loop_engine_contract_by_hand_and_audit_limit`.
- Done when: the mutant `if false {` at `driver.rs:976` (or at the one place of the rule) fails a test.

### D6 (P3) lead-6: The supervisor text names notes of step 1 that no longer exist

- Change: the limit in `loop/roles/supervisor.md` names only what the supervisor runs: `{{LOOP}}` commands and `{{BLT}} show {{ID}}`. Basic English.
- Where: `loop/roles/supervisor.md:9-10`; snapshots that show this text.
- Done when: the text has no `notes of step 1`; snapshot tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2 verdict `accepted` | Report 2 has no findings and says it did not do the full round. The lead's full round found lead-1 to lead-6; its two "Not verified" points are now lead-1 and lead-3. |

## Decided by the person

No contract or scope point needs a decision: every change keeps the description, design and architecture as they are. Contract points changed by the person's decision: none. Reports used: report 2 (no findings) and the lead report; no report was in progress.

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-07/handoff.md`; `.blt/docs/4d57c11e32/review/round-07/audit-2.md`; `.blt/docs/4d57c11e32/review/round-06/decision.md`; `AGENTS.md`.
- Code read: `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/cruise.rs`, `src/loop/answer.rs`, `src/loop/close_lock.rs`, `src/loop/close.rs` (lock parts), `src/loop/work.rs`, `src/loop/session.rs` (engine parts), `src/loop/status.rs` (parsers), `loop/roles/supervisor.md`, `loop/roles/navigator.md`, `loop/README.md` (Supervisor).
- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` (all pass; no `_engine` process left).
- Probes and 54 mutants in `/config/workspace/Billet/tmp/b190-r7-lead/` (deleted at the end).

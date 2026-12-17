# Decision: B190, round 08

## Verdict

changes needed

## Changes

### D1 (P1) lead-1: `navigate cruise stop` makes a closed issue of the run a stopped one

- Change: `navigate cruise stop [ID...]` changes no issue whose run state is `closed` or `stopped`: it writes no stopped state for it and prints no `Stopped:` line for it. A closed issue keeps its place in the end lines (`Run ended: N issues: C closed, S stopped` and its report line). This holds with and without IDs.
- Where: `src/loop/cruise.rs:706-760` (`stop_command`); test in `tests/cli.rs` near `loop_engine_cruise_stop_writes_states_before_queue_change`.
- Done when: a test runs a cruise of B1 and B2, lets B1 close and B2 stop at `preparation`, runs `navigate cruise stop`, and checks: no `Stopped: B1` line, `Stopped: B2 (...)`, then `Run ended: 2 issues: 1 closed, 1 stopped` and B1's report line. A second case runs `navigate cruise stop B1` with B1 closed and checks that B1 stays `closed` in the end lines.

### D2 (P2) lead-2: No test for the issue lock of `navigate cruise stop` and `session stop`

- Change: tests stop an issue while the engine is in the launch window (after the recheck that follows `prepare_engine_role`, before the session has its pid), once with `navigate cruise stop ID` and once with `session stop ID` in `work`. A test hook that makes this window longer is fine, as `BLT_LOOP_TEST_PAUSE_FILE` does.
- Where: `src/loop/engine/driver.rs:1440-1490` (`start_named_role`), `src/loop/cruise.rs:702`, `src/loop/session.rs:1607`; tests in `tests/cli.rs` near `loop_engine_cruise_stop_while_role_starts_starts_no_session`.
- Done when: after each stop command returns and a wait, no session of the issue runs, and the `Stopped:` line names the session it stopped. The mutant that takes no lock in `stop_command` (`cruise.rs:702`) fails the cruise test; the mutant that takes no lock in `session_stop` (`session.rs:1607`) fails the `work` test.

### D3 (P2) lead-3: An issue that waits for a free place is decided from the read made when it joined the run

- Change: the engine reads the issue again before each decision when no session of it runs, also for an issue that has not started in this run (the D1 rule of round 07 for every issue, not only after a launch).
- Where: `src/loop/engine/driver.rs:131-160` (`tick_cruise`), `:456-458` (`drive_issue`, reload only when `stale`), `:881` (`decide_and_act`); test in `tests/cli.rs` near `loop_engine_session_end_in_window_does_not_start_role_twice`.
- Done when: a test runs `navigate cruise B1 B2` with parallel 1 (B1 prepared, B2 with no preparation note), writes a full preparation note on B2 by `navigator` while B1's dev runs, and checks that B2 starts its first role with no `Stop: B2 ... preparation` block. The mutant that keeps the old read fails it. The D1 tests of round 08 still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M6 (driver keeps the queue text as the issue ID) not caught | Not reachable: every queue writer stores `issue.id` since round 08; only a queue written by older code would use it. |

## Decided by the person

No contract or scope point needs a decision: every change keeps the description, design and architecture as they are. Contract points changed by the person's decision: none. Reports used: the lead report; no other report was written and none was in progress.

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md` (V6, T8); `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/review/round-08/handoff.md`; `.blt/docs/4d57c11e32/review/round-07/decision.md`; `.blt/docs/4d57c11e32/review/round-08/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/engine.rs` (lock, events offset), `src/loop/engine/driver.rs`, `src/loop/cruise.rs` (`stop_command`, queue), `src/loop/session.rs` (`prepare_engine_role`, `launch_engine_role`, `session_stop`), `src/loop/session/process.rs` (`detach`), `src/loop/answer.rs`, `loop/roles/supervisor.md`.
- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: fmt, clippy, full test suite: all pass; no `_engine` process left.
- Probes and 11 mutants in `/config/workspace/Billet/tmp/b190-r08-lead/` (deleted at the end).

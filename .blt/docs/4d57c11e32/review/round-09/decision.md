# Decision: B190, round 09

## Verdict

changes needed

## Changes

### D1 (P1) lead-1: Cruise `session wait` returns at the last close before the run ends; the full suite fails at random

- Change: in `wait_cruise`, the issue whose closer step line says `closed` does not count as remaining while its run state is not yet written; the call that sees the last close of the run waits for the end and prints the end lines and `Next: none` (design T8). Fix the wait, not only the test.
- Where: `src/loop/cruise.rs:270-296` (`wait_cruise`); order of writes in `src/loop/engine/driver.rs:895-907` and `process_completed`; test `tests/cli.rs:57270-57330` (`loop_engine_session_wait_restarts_cruise_driver`).
- Done when: the test binary runs `loop_engine_session_wait_restarts_cruise_driver` 180 times, 60 at the same time, with no failure; a cruise of one issue that closes gives, in the call that sees `Step: closer ... closed`, the line `Run ended: 1 issue: 1 closed, 0 stopped` and `Next: none`; a cruise with a second issue still running still stops the wait at the first close (today's rule). The full suite passes.

### D2 (P2) lead-2: No test for the issue read after the close lock in `close ID --finish`, `--rebase`, `--check-base`

- Change: tests for the three forms, as `loop_close_by_hand_reads_issue_again_after_lock_wait` does for the show form: the command waits behind a held close lock, the issue gets `blt rework`, the lock is freed, and the command refuses with `B2 is claimed: the closer works on an issue in review whose last decision is accepted.` and `Next: blt-loop dev B2`; for `--finish` the issue stays `claimed`, not `closed`.
- Where: `src/loop/close.rs:1677-1684`, `:1745-1752`, `:1809-1816`; tests in `tests/cli.rs` near `loop_close_by_hand_reads_issue_again_after_lock_wait`.
- Done when: each mutant that builds `Close` from the read made before the lock wait (in `close_finish`, `close_rebase_entry`, `close_gate_entry`) fails its new test; the handed-over code passes.

## Rejected points

| Point | Reason |
| --- | --- |
| `work ID` and `navigate cruise ID` at the same time (Not verified in the lead report) | Not reproduced in 10 probe runs; no change without proof. The developer may say in the handoff if the start path takes the issue lock. |

## Decided by the person

No contract or scope point needs a decision: both changes keep the description, design and architecture as they are (D1 makes the code meet design T8). Contract points changed by the person's decision: none. Reports used: the lead report; no other report was written and none was in progress.

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md` (T8); `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/review/round-09/handoff.md`; `.blt/docs/4d57c11e32/review/round-08/decision.md`; `.blt/docs/4d57c11e32/review/round-09/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/engine/driver.rs` (`tick_cruise`, `drive_issue`, `process_answer`, `process_completed`, `decide_and_act`, `start_named_role`, `same_issue_decision`), `src/loop/cruise.rs` (`stop_command`, `wait_cruise`, `busy_issue`, add path), `src/loop/session.rs` (`prepare_engine_role`, `launch_engine_role`, `session_stop`), `src/loop/answer.rs`, `src/loop/close.rs` (lock and reload), `src/loop/work.rs` (start checks).
- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: fmt pass, clippy pass, full suite 1 failure (lead-1); no `_engine` process left.
- Probes and 10 mutants in `/config/workspace/Billet/tmp/b190-r09-lead/` (deleted at the end).

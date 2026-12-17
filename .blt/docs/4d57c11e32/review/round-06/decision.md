# Decision: B190, round 06

## Verdict

changes needed

## Changes

### D1 (P1) lead-1: `navigate cruise stop` can end the run before the stopped states are written

- Change: when `navigate cruise stop` stops issues, the run must not end before their stopped states exist. After the command, the next `navigate cruise` prints `Run ended: N issues: 0 closed, N stopped` with one stopped row `ID  stopped: KIND, round NN (SIGNER: ANSWER: REASON)` for each stopped issue and `Next: none`. Add a test that covers the order between the queue change and the stopped states.
- Where: `src/loop/cruise.rs:658-723` (`stop_command`), `src/loop/engine/driver.rs:146-165` (`tick_cruise`), `:254-266` (`finish_cruise`), `:311-370` (`end_events`); test in `tests/cli.rs` near `loop_engine_cruise_add_options_and_ended_read`.
- Done when: a probe or test with a delay between the queue removal and the stopped states (or a mutant that keeps the queue removal first) prints `Run ended: 2 issues: 0 closed, 2 stopped` with two stopped rows and `Next: none`; the mutant fails the test; `loop_engine_cruise_add_options_and_ended_read` still passes.

### D2 (P2) lead-2: No test: the internal stop mark lines are removed from reader output

- Change: add assertions to the stop block tests (cruise and `work`) that reader output (`navigate cruise`, `session wait ID`, `status ID`) has no line starting with `# blt-loop stop `, so the visible `Stop:` block stays exactly as design V2. A mutant that makes `strip_stop_marks` return the raw bytes must fail.
- Where: `tests/cli.rs:57626` (`loop_engine_repeated_stop_block_appended_and_printed_once`), `:57471`, `:57547`; code `src/loop/engine.rs:341-356`.
- Done when: the existing stop block tests check that the mark line is absent in cruise and `work` output; the `strip_stop_marks` mutant fails at least one test; the round-06 new test and the lost-event and between tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision. The issue description does not change. Contract points changed by the person's decision: none. Reports used: the round-06 lead report only; no other auditor report (header: no other auditor reports).

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-06/handoff.md`; `.blt/docs/4d57c11e32/review/round-05/decision.md`; `.blt/docs/4d57c11e32/review/round-05/audit-lead.md`; `.blt/docs/4d57c11e32/review/round-04/decision.md`; `.blt/docs/4d57c11e32/review/round-03/audit-lead.md`; `.blt/docs/4d57c11e32/review/round-03/decision.md`; `.blt/docs/4d57c11e32/review/round-05/handoff.md`; `.blt/docs/4d57c11e32/review/round-02/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/cruise.rs`, `src/loop/answer.rs`, `src/loop/status.rs`, `src/loop/session.rs`, `tests/cli.rs` (stop block tests).
- Gates run in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` (all pass; no `_engine` process left).
- Probes and mutants in `/config/workspace/Billet/tmp/b190-audit-r6/` (deleted at the end).

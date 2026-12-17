# Decision: B190, round 05

## Verdict

changes needed

## Changes

### D1 (P1) lead-1: A repeated identical stop after `answer again` is missing from the events file and `navigate cruise` waits to the timeout

- Change: make the stop-block append tell the current stop occurrence apart from an identical older block at the end of the events file. After `answer ID again` leaves the issue at a stop with the same block, the engine must append the new stop event and mark it announced so `navigate cruise` returns at the stop without waiting for the timeout and prints the `Stop:` block and its answer commands once; a later wait while the stop is open must not print the block again; `status ID` shows the same block; `session wait ID` in `work` reads the block from the events. Add a test for this normal repeated-stop flow (no crash and no file edit), and keep the round-04 new test and the round-03 lost-event tests passing.
- Where: `src/loop/engine.rs:308-335` (`trailing_block_start`, trailing-block branch of `append_stop_block`), `src/loop/engine.rs:248-256` (`write_stop`), `src/loop/cruise.rs:270-277`, `src/loop/cruise.rs:315-325` (`wait_cruise`), `src/loop/engine.rs:1095-1101` (`wait_work`); test in `tests/cli.rs` next to `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`.
- Done when: on a proposed issue, `answer ID again --reason TEXT` with no state change appends the repeated `not ready` block to `cruise/events`; `navigate cruise` returns at the stop (no timeout wait) and prints the `Stop:` block and answer commands once; a second `navigate cruise` while that stop is open does not print the block again; `session wait ID` in `work` reads the block from the events; a mutant that restores the round-05 trailing-block branch fails the new test; `loop_engine_cruise_stop_block_between_append_and_marker_prints_once` and `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost` still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision. The issue description does not change. Contract points changed by the person's decision: none. Reports used: the round-05 lead report only; no other auditor report (header: no other auditor reports).

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-05/handoff.md`; `.blt/docs/4d57c11e32/review/round-04/decision.md`; `.blt/docs/4d57c11e32/review/round-04/audit-lead.md`; `.blt/docs/4d57c11e32/review/round-03/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/cruise.rs`, `src/loop/answer.rs`, `tests/cli.rs` (new test and neighbouring stop tests).
- Gates run in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` (all pass; no `_engine` process left).
- Probes and mutants in `/config/workspace/Billet/tmp/b190-audit-r5/` (deleted at the end).

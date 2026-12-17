# Decision: B190, round 04

## Verdict

changes needed

## Changes

### D1 (P2) lead-1: A restart between the stop block append and its marker prints the stop block twice

- Change: make the stop block append and its announcement consistent in both crash windows: a driver exit after the block append and before the marker write must not append or print a second block for the same stop occurrence. Add a test that starts from the state after the block append and before the marker write; `navigate cruise` prints the `Stop:` block and its answer command once, and `status ID` shows the same block.
- Where: `src/loop/engine.rs:299-317`, `src/loop/engine/driver.rs:153-162`, `src/loop/cruise.rs:315-325`; test in `tests/cli.rs` next to `loop_engine_cruise_prints_repeated_stop_block_when_event_is_lost`.
- Done when: the post-append/pre-marker state prints one `Stop:` block in `navigate cruise` and appends no second block; the round-03 repeated-stop lost-event test still passes; a mutant that checks only the whole events file still fails that test.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision. The issue description does not change. Contract points changed by the person's decision: none. Reports used: the round-04 lead report only; no other auditor report (header: no other auditor reports).

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-04/handoff.md`; `.blt/docs/4d57c11e32/review/round-03/decision.md`; `.blt/docs/4d57c11e32/review/round-03/audit-lead.md`; `.blt/docs/4d57c11e32/review/round-03/handoff.md`; `AGENTS.md`.
- Code read: `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/cruise.rs`, `src/loop/answer.rs`, `src/loop/session.rs`, `src/loop/work.rs`, `tests/cli.rs` (new test).
- Gates run in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` (all pass; no `_engine` process left).
- Probes and mutants in `/config/workspace/Billet/tmp/b190-audit-r4/` (deleted at the end).

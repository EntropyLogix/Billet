# Decision: B190, round 03

## Verdict

changes needed

## Changes

### D1 (P2) lead-1: cruise hides a repeated Stop block when the new event is lost

- Change: make the lost-stop fallback and the restarted cruise driver check the current stop occurrence or only unread events, not an identical block anywhere in `cruise/events`. Add a test for a repeated `not ready` stop whose new event is lost while the old identical block is still in the events file; `navigate cruise` must print the `Stop:` block and its answer command.
- Where: `src/loop/engine.rs:411-418`, `src/loop/engine/driver.rs:153-162`, `src/loop/cruise.rs:315-325`; test in `tests/cli.rs` next to `loop_engine_cruise_prints_stop_block_when_event_is_lost`.
- Done when: the repeated-stop lost-event state prints the block and answer command in `navigate cruise`; `status ID` still shows the same block; a mutant that keeps the whole-file `contains_bytes` check fails the new test.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision. The issue description does not change. Contract points changed by the person's decision: none. Reports used: the round-03 lead report only; no other auditor report (header: no other auditor reports).

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-03/handoff.md`; `.blt/docs/4d57c11e32/review/round-02/decision.md`; `.blt/docs/4d57c11e32/review/round-02/audit-lead.md`; `AGENTS.md`; `README.md`; `loop/README.md`.
- Gates run in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` (all pass; no `_engine` process left).
- Probes and mutants in `/config/workspace/Billet/tmp/b190-audit-r3/` (deleted at the end).

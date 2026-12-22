# Decision: B255, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep both loop file entries when two first runs overlap

- Change: when the loop file directory does not exist, two runs that write the loop file must not hold different locks at the same time. Each run must read the loop file after the other run wrote it, or the other way round. This applies to every command that writes with `write_loop_setting`: `shared DIR` (DIR inside or outside the loop file directory), `shared --no` and `talk`. Keep the behavior of B247: a first `navigate shared DIR` with no config directory ends and does not hang, and `place` stays correct.
- Where: `src/loop/navigate/batch.rs:437-491` (`Scope::open`, `Scope::select`), `src/loop/navigate.rs` (`navigate`, `Nav::shared`, `Nav::write_loop_setting`); tests in `tests/cli.rs`.
- Done when:
  - A test makes the second run start after the first run made the loop file directory and before it wrote the loop file. It covers `shared DIR`, `shared --no` and `talk`, and does not depend on lucky timing. It fails on the code of round 01 and passes with the fix.
  - `loop_navigator_shared_first_setup_and_concurrent_fresh_config` passes 120 of 120 runs, 8 at a time (round 01: 12 failures).
  - Two projects with no config directory and start delays of 0, 2, 5, 10 and 20 ms lose 0 entries in 60 pairs for each delay.
  - All README gates pass, also `cargo +1.89 test --locked`, which the handoff did not list. Write each command and its result in the handoff.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

- Fix the lock race in B255, not in a separate issue, although the base code also has it. No contract point changes: "All README gates pass" already asks for it.

## Sources

- `.blt/docs/746ed50677/review/round-01/audit-lead.md`: lead-1 accepted as D1. No other auditor reports.

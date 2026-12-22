# Decision: B276, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test that a role change leaves other stops as they are

- Change: add a test in which an issue of a cruise run waits at a stop that is not `preparation` (for example `auditors` or `failed`), then `navigate cruise ID --role ...` (or `--profile ...`) runs. The test checks that the cruise output and `blt-loop status ID` show that stop without `Agents for ` lines. No change to product code is needed: the guard at `src/loop/engine.rs:1956-1958` is right. From lead-1.
- Where: `tests/cli.rs`, next to `loop_engine_preparation_stop_updates_agents_on_change` (`tests/cli.rs:68028`).
- Done when: the test passes, and it fails when the `stop.kind != "preparation"` guard in `refreshed_preparation_stop_bytes` is removed (the handoff gives the command and the failure line). README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Test for the new stop occurrence after a refresh (mutant M1 in `audit-lead.md`) | Not a contract point: output and `status` show the new agents also without it (`src/loop/cruise.rs:446-457`); it only makes the stop signal again. |
| `loop_navigator_refuses_a_busy_interrupted_place` failed once in a full run | Outside this diff; it passed 6 times after. Not work of B276. |

## Decided by the person

No question was asked: this session is supervised and no person reads it. D1 is only a test; no contract point is changed.

## Sources

- `.blt/docs/8d5351dae0/review/round-02/handoff.md`
- `.blt/docs/8d5351dae0/review/round-02/audit-lead.md` (the only report)
- `.blt/docs/8d5351dae0/review/round-01/decision.md` (D1, D2, D3 checked as done)

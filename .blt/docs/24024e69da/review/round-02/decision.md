# Decision: B199, round 02

## Verdict

accepted

## Changes

### D1 (P1) Work driver leaves a cruise run

- Change: The work driver exits when another mode owns the issue before it can write work end state or events.
- Where: `src/loop/engine/driver.rs:108-117`.
- Proof: `loop_engine_work_driver_leaves_a_cruise_run` passes and checks the process exit, absent work files, unchanged cruise run state, summary and closed issue.

### D2 (P2) Test the work driver meeting a cruise run

- Change: Add a regression test for the work direction of the cross-mode guard.
- Where: `tests/cli.rs:58973`.
- Proof: The test passes. The handoff and report record that the `Mode::Work => "one"` mutant fails it.

### D3 (P3) Test an incomplete run file

- Change: Add a regression test proving that a missing `kind` does not count as another mode.
- Where: `tests/cli.rs:59035`.
- Proof: The test passes. The handoff and report record that the `run_kind()` mutant fails it.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract text changed. The lead advice was to accept D1, D2 and D3. No new contract point was needed.

## Sources

- B199 description (`blt show B199`)
- `.blt/docs/24024e69da/review/round-02/handoff.md`
- `.blt/docs/24024e69da/review/round-02/audit-2.md`
- `src/loop/engine.rs`, `src/loop/cruise.rs`, `src/loop/engine/driver.rs`, `tests/cli.rs`
- Gates run in `/config/workspace/Billet-b199`


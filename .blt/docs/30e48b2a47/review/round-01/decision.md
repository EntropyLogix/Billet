# Decision: B292, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Check the program before the `dev` call in `prepare_dev` (gate-1)

- Change: `prepare_dev` checks the program at the start path after its wait and immediately before it spawns `dev`. On another version, missing program or no version, it refuses without spawning `dev`: manual `session start` and `session one` exit 2 with the same reason text; the engine writes the `failed` stop with the `Reason:` line and ends, without a claim or worktree made by the other-version `dev` process.
- Where: `src/loop/session.rs:1202-1240` (`prepare_dev`), callers `src/loop/engine/driver.rs:2197,2296` and `src/loop/session.rs:1824,1990,1612`; tests in `tests/cli.rs`.
- Done when:
  - A test uses `BLT_LOOP_TEST_DEV_PREPARE_GATE`, replaces the program at the start path by rename with an executable script that logs its arguments and prints `blt-loop 0.0.0`, opens the gate, and checks that the new program is never called with `dev`; manual `session start ID dev` also exits 2 with the same reason text.
  - The test fails on the round-01 code (the script logs `dev ID`) and passes with the fix. Check the engine path (`work` and `cruise`) uses the same check before `dev` preparation.

### D2 (P2) Test the exact closer result line for same and other versions (gate-2)

- Change: the closer branch of `assert_running_role_ends_after_install` requires `result` to start with `Commit: ` for a same-version install. Add a test that replaces the program with a `blt-loop 0.0.0` script while the closer runs and requires `result` to start with `Not committed: ` and name the version reason, with the work tree changes still uncommitted.
- Where: `tests/cli.rs:88456-88472` (`assert_running_role_ends_after_install`), product path `src/loop/session/worker.rs:170-197`.
- Done when:
  - The same-version closer tests (`work` and `cruise`) fail when a successful `_commit` result is overwritten with `Not committed: fixed <status>` (round 01 passed with that mutant).
  - The new other-version closer test passes on the current product code and fails if the result is changed to `Commit: ` or does not name the version reason.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

No contract or scope point needs a decision: D1 and D2 are in the contract as it is. The contract is not changed.

## Sources

- `.blt/docs/30e48b2a47/review/round-01/audit-gate.md`: gate-1 -> D1, gate-2 -> D2. No other auditor reports in this round.

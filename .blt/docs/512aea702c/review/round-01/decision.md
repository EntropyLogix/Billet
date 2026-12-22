# Decision: B257, round 01 (lead)

## Verdict

changes needed

## Changes

- D1, contract shared default: `src/loop/engine.rs:17` adds
  `DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT = 540`.
  `engine.rs:1631-1635`, `close_lock.rs:127-134` and `session.rs:2188-2195`
  use the same constant. The source diff and `rg` probe prove this is done.
- D2, contract environment controls: `README.md:758-761` explains
  `BLT_LOOP_WAIT` for cruise runs and `BLT_LOOP_CLOSE_WAIT` for issue closing,
  including their 540-second default. The README diff proves this is done.
- D3, contract unchanged behavior and gates: the existing suite, formatter,
  clippy and diff checks passed. This proves the changed code builds and the
  existing explicit-override behavior remains covered.

## Rejected points

- The handoff claim that a new behavior test is not needed is rejected.
  `lead-1` shows that changing the shared default to 541 leaves the targeted
  tests green. The three default behavior points need tests that observe the
  absent environment variable or omitted timeout.

## Findings requiring change

- `lead-1` is P2. Add focused coverage that fails when the default used by
  `BLT_LOOP_WAIT`, `BLT_LOOP_CLOSE_WAIT` or omitted `session wait --timeout`
  changes from 540.

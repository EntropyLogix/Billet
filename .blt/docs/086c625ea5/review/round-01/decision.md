# Decision: B279, round 01

## Verdict

changes needed

## Changes

- D1, `tests/cli.rs`, the ten cruise tests and `held_run` now use `cruise_wait_until` or `cruise_wait_until_parts` to wait for the required event before asserting output. Proof: the diff contains the polling helper in every listed change, and the full CLI suite passed with a 2.5 second launch pause.
- D2, `tests/cli.rs:71061-71080`, the session-limit test uses `CRUISE_GATE` and opens the gate after both running rows and the waiting row are observed. Proof: the test passed in the full CLI run with the forced launch pause.
- D3, test `loop_cruise_retries_other_roles_over_own_in_progress_reports`, no code change is required. Proof: 30 of 30 stressed runs and a forced-delay run passed, and the test uses the default long wait.

## Required changes

- R1, `tests/cli.rs:85411-85431`, fix `loop_navigator_channel_broken_pipe_preserves_marks` so the stdout read end is closed before each child starts. Keep the existing non-zero exit and mark-preservation assertions. This is the scope item in the navigator note and is not done in the handoff.

## Rejected points

- No product-code change is required. The diff changes only tests, and all product behavior remains outside this issue.
- No new contract text is required. The issue contract already covers the missing test scope.
- Test 2 remains unchanged because the required stressed and forced-delay runs pass and no cause was found.

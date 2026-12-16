# Decision: B164, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Stop a child in a new group after the parent exits

- Change: Accept `lead-1`. Keep cleanup able to stop a child in a new group after its parent exits. Do not wait without a limit for input or output after the test deadline.
- Where: `tests/cli.rs:142-170,244-279` and `output_with_limit_stops_child_that_keeps_stdout_open`.
- Done when: A parent exits 0 while a child in a new process group holds stdout open. The test reports its timeout within the limit plus a short cleanup wait, and the child is no longer running. Keep the case where the child stays in the parent group.

### D2 (P1) Limit receive waits in snapshot tests

- Change: Accept `lead-2`. Apply a test time limit and process cleanup to `receive` calls in the snapshot harness, with or without input. Keep the snapshot checks.
- Where: `tests/loop_prompts.rs:127-130,348-376,553-562`.
- Done when: In the `receive/take-accepted` snapshot case, a `receive` process that waits for a hanging child makes the test fail at the limit. Neither process is still running. Check the receive call path without input too.

### D3 (P2) Run installed Git in the test without dirname

- Change: Accept `lead-3`. Use the installed Git instead of an argument recorder in the wrapper test for `Done when` 1. Keep the test path free of `dirname` and the check for empty stderr.
- Where: `tests/cli.rs:32849-32888`.
- Done when: The test runs `git --version` through the wrapper and checks success, the installed Git's output, and empty stderr.

## Rejected points

None. Keep the self-match test, the empty `PATH` checks, the push limit test, and the bounded waits already added to `tests/cli.rs`. Run the README gates after rework.

## Decided by the person

No new decision from the person. No contract change. `Done when` 1 needs the test in D3. `Done when` 2 passes. `Done when` 3 needs D1 and D2. The gates in `Done when` 4 pass on the audited code.

## Sources

- `blt show B164` (contract, hash `94d7aafb11c667a5`).
- Round 02 `decision.md` and round 03 `handoff.md` and `audit-lead.md`.
- `blt-loop status B164` showed only the lead report in round 03. No other auditor reports were used.

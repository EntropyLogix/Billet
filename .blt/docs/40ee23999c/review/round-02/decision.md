# Decision: B164, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep the deadline while collecting output

- Change: Accept `lead-1`. Keep the test deadline active until input and output are done. On expiry, stop the test processes and fail the test even if the first process already exited.
- Where: `tests/cli.rs:222-246`.
- Done when: A test in which the parent exits with code 0 and a child keeps stdout open fails within its deadline and leaves no running child.

### D2 (P1) Limit every receive test wait

- Change: Accept `lead-2`. Apply a test deadline and process cleanup to receive tests that use a direct command or a custom wait. Keep their command options and assertions.
- Where: `tests/cli.rs:32566-32630,34127-34141,36765-36774,40978-40994` and the other direct receive calls.
- Done when: A forced hang in `loop_receive_state_dir_path_boundary` fails at the test deadline and leaves no running receive process or child. The other receive paths also have bounded waits and process cleanup.

## Rejected points

None. Both findings need a change. Keep the wrapper path checks and the push deadline test. The README gates must pass after rework.

## Decided by the person

No contract change. Keep all four `Done when` points.

## Sources

- `blt show B164` (contract, hash `6dcc8e620eeeb12d`).
- Round 01 `decision.md` and round 02 `handoff.md` and `audit-lead.md`.
- `blt-loop status B164` showed only the lead report in round 02. No other auditor reports were used.

# Decision: B164, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Limit the test wait

- Change: Accept `lead-1`. Put a separate time limit on the test wait for the wrapper and `receive`. Stop and clean up the test processes when it expires.
- Where: `tests/cli.rs:32461-32479,32677-32704,40459`.
- Done when: A forced wrapper hang and a forced `receive` hang each fail the test within its limit and leave no running test processes.

### D2 (P2) Honor empty PATH entries

- Change: Accept `lead-2`. Search the current directory for empty `PATH` entries, including a final empty entry and an empty `PATH`. Keep the self-match check.
- Where: `tests/cli.rs:32194-32222,32664-32709`.
- Done when: With `PATH="$rbin:"` and Git in the current directory, the wrapper runs Git. When an empty entry names only the wrapper, the wrapper exits with the self-match error.

### D3 (P2) Check the push deadline

- Change: Accept `lead-3`. Check that the timeout takes effect near the configured limit. Keep the check that the child is gone.
- Where: `tests/cli.rs:40427-40481`.
- Done when: The test passes with the planned limit and fails if the push deadline is extended by three seconds.

### D4 (P2) Check for an outside-tool error

- Change: Accept `lead-4`. Check that the wrapper runs Git with no `dirname` on `PATH` and no error from a missing tool in the path lookup.
- Where: `tests/cli.rs:32664-32691`.
- Done when: The test runs the real Git with the small `PATH` and fails if the path lookup tries `basename` instead of using shell expansion.

The README gates must pass after the changes.

## Rejected points

None. All four lead findings need a change.

## Decided by the person

No contract change. Keep all four `Done when` points.

## Sources

- `blt show B164` (contract, hash `88afbed74bc9a52a`).
- Round 01 `handoff.md` and `audit-lead.md`.
- `blt-loop status B164` showed only the lead report. No other auditor reports were used.

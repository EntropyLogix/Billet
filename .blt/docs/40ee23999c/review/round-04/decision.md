# Decision: B164, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Limit the cleanup checks

- Change: Accept `lead-1`. Limit process checks used by both timeout paths. A failed or stuck check must not prevent the runner from stopping the test child.
- Where: `tests/cli.rs:105-106,193-199`; `tests/loop_prompts.rs:137-138,222-232`.
- Done when: With a short test limit and a `ps` check that hangs, both runners report the timeout within that limit plus a short cleanup wait. The child and the check tool are no longer running.

### D2 (P1) Stop a child that does not keep the tag

- Change: Accept `lead-2`. Keep cleanup able to stop a child in a new group that has cleared its environment, including after its parent exits. Do not weaken the clean environment used for agents.
- Where: `tests/cli.rs:139-250,291-390`; `tests/loop_prompts.rs:177-293,316-421`.
- Done when: In both runners, a parent exits 0 while a child in a new group with no tag holds an output pipe open. The runner fails within its limit plus a short cleanup wait, and the child is no longer running. Keep the same-group and tagged cases and both input paths.

### D3 (P1) Make the installed Git check reliable

- Change: Accept `lead-3`. Find the Git that normal `PATH` lookup uses. Give the direct version check a limit as well as the wrapper call.
- Where: `tests/cli.rs:32959-33000`.
- Done when: A non-executable `git` file before installed Git does not make the test fail. A hang in the direct version check fails within its limit plus a short cleanup wait and leaves no process running. The wrapper still runs installed Git with no `dirname` in `PATH` and checks its output and empty stderr.

## Rejected points

None. Keep the self-match and empty `PATH` checks, the push limit test, and the snapshot checks. Run the README gates after rework.

## Decided by the person

No new decision from the person. No contract change. `Done when` 1 works with the default path but needs D3 for the cases found in this round. `Done when` 2 passes. `Done when` 3 needs D1 and D2. `Done when` 4 passes with a fresh build target.

## Sources

- `blt show B164` (contract, hash `a5d5f917fdd2d829`).
- Round 03 `decision.md`, round 04 `handoff.md` and `audit-lead.md`.
- `blt-loop status B164` showed only the lead report in round 04. No other auditor reports were used.

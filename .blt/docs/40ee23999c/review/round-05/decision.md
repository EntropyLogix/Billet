# Decision: B164, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Find Git the test user can run

- Change: Accept `lead-1`. Find installed Git as normal shell `PATH` lookup does. Do not select a file that the test user cannot run just because it has an execute bit.
- Where: `tests/cli.rs:32964-32972`.
- Done when: Run `receive_git_wrapper_runs_real_git_without_dirname` as a non-root user with a directory first in `PATH` that contains a `git` file owned by that user with mode `001`. The shell finds installed Git and the test passes. Keep the test's checks for matching stdout and empty stderr.

### D2 (P1) Skip directories named git

- Change: Accept `lead-2`. The wrapper must not select a directory as real Git.
- Where: `tests/cli.rs:32510-32518,32592`.
- Done when: In a path with no `dirname`, put a searchable directory named `git` after the wrapper and before installed Git. Running the wrapper with `--version` prints the real Git version and exits 0 with no stderr. Keep the self-match and empty `PATH` checks.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 04 D1 and D2 | The person excluded a hanging `ps` and a child that leaves its group and clears its tag. |
| Round 04 D3, limit on direct `git --version` | The person kept only the part about shell `PATH` lookup. |

## Decided by the person

Use the scope in the navigator note from `blt show B164`. For `Done when` 3, a receive call or its Git child must stop and fail by its limit. Round 04 D1 and D2 are dropped, and D3 is limited to Git lookup. Use P1 only for a missed `Done when` point. No change to the issue description. `Done when` 1 needs D1 and D2 above. `Done when` 2, 3 and 4 passed in this audit.

## Sources

- `blt show B164` (contract and navigator note, hash `b167ae334ad5a4bb`).
- Round 04 `decision.md`, round 05 `handoff.md` and `audit-lead.md`.
- `blt-loop status B164` showed only the lead report for round 05. No other auditor reports were used.

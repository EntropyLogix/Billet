# Decision: B114, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Stop Git discovery with a colon in the scratch path

- Change: Accept `lead-1`. Keep test projects under `TMPDIR`, and stop Git from finding the parent checkout even if the scratch path has `:` on Unix. Git must still find a checkout made by a test.
- Where: `tests/cli.rs:37-69`.
- Done when: The `lead-1` probe reports no repository and `loop_closer_refuses_a_registry_outside_the_repository` passes with a new `TMPDIR` under `tmp/` that has `:` in its path. Both full suite runs and the README gates still pass.

### D2 (P3) Remove run roots that no longer contain projects

- Change: Accept `lead-2`. Do not leave a new run root after a successful run that removes all of its projects. Keep the files tests already keep for inspection. Do not remove another run's files.
- Where: `tests/cli.rs:29-64`.
- Done when: `init_and_nested_discovery` passes with a new `TMPDIR` and leaves no new run root.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings are accepted. |

## Decided by the person

None. No contract or scope change.

## Sources

- B114 contract (`blt show B114`).
- Round 01 `handoff.md` and `audit-lead.md`. No other auditor reports.

# Decision: B118, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test for a renamed file (lead-1)

- Change: add a test where a pull request renames a `.blt/` file and the old path names the issue; assert the printed key.
- Where: tests/cli.rs, next to `loop_receive_lists_open_fork_pull_requests`; the fake `gh` files data needs `previous_filename`.
- Done when: the test passes, and fails when the `previous_filename` branch in `src/loop/receive/list.rs` is removed.

### D2 (P3) Test for a pull request with many issues (lead-2)

- Change: add a test where one pull request changes two issues; assert the printed keys (joined with `,`, in sorted order).
- Where: tests/cli.rs, same place.
- Done when: the test passes, and fails when `keys.join(",")` is changed to the first key only.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutants `full_name != repo` and base repo check set to true | Equivalent: the fork flag and the pulls endpoint of this repo already decide it. |

## Decided by the person

- Rework with lead-1 and lead-2 (yes).
- Issue description stays as it is. No contract point is changed.

## Sources

- .blt/docs/3aa2d2f45f/review/round-01/audit-lead.md

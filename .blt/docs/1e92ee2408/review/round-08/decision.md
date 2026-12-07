# Decision: B112, round 08

## Verdict

changes needed

## Changes

### D1 (P1) Keep an old submodule commit out of the accepted files

- Change: Accept `lead-1`. When main has moved, do not use a
  checked-out submodule at the wrong commit to build the accepted
  file list or to check the gates. If a changed gitlink on main
  does not match its initialized checkout, stop and name the
  submodule. After it matches, use only the accepted files and the
  normal gate check for the new HEAD.
- Where: `loop/bin/loop:682-697,1395-1405,1631-1646` and the main
  closer tests in `tests/cli.rs`.
- Done when: Hand off a file edit with submodule A. Commit gitlink B
  on main and leave the checkout at A with `diff.ignoreSubmodules=all`.
  `close ID` stops before adding the submodule to the accepted file
  list, printing commit steps or saving a pass. HEAD and the issue
  status do not change. Update the checkout to B and check again.
  Only the accepted file is listed, and the gates run on B. A failed
  gate does not let finish close the issue.

### D2 (P1) Check the submodule at the rebased branch tip

- Change: Accept `lead-2`. In branch mode, check that initialized
  submodules match the gitlinks of the rebased branch at both
  `--check-base` and `--gates-passed`. Do not hide a mismatch with
  Git's ignore settings. On a mismatch, stop before merging, name
  the submodule, and say how to check again. The closer still copies
  no Git hash.
- Where: `loop/bin/loop:1391-1393,2007-2052,2300-2319`,
  `loop/roles/closer-branch.md:10-17`, and the branch closer tests
  in `tests/cli.rs`.
- Done when: In a linked worktree, rebase onto a base that changes
  gitlink A to B while the initialized checkout stays at A and
  `diff.ignoreSubmodules=all`. The check stops before a pass on A
  can be used for B. With the checkout at B, the check requires
  gates. If the checkout goes back to A after that check, its save
  command refuses and does not keep B as GATED. Restore B; a fresh
  check and pass can be saved. The round 07 D1 cases and README
  gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Check that the accepted commit was not later reverted | Keep the round 07 decision. B112 checks gate results, not how the closer finds accepted code on main. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay
the same.

## Sources

`blt show B112`, round 07 `decision.md`, and round 08 `handoff.md`
and `audit-lead.md`. No other auditor reports.

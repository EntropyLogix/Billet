# Decision: B112, round 09

## Verdict

changes needed

## Changes

### D1 (P1) Keep hidden submodule changes out of the accepted work

- Change: Accept `lead-1`. When main moves, do not let a checkout
  hidden from the audited diff enter the accepted files or make the
  gates look valid. Check even when the gitlink at the current HEAD
  equals the gitlink at the handoff. On a hidden mismatch, stop and
  name the submodule before writing accepted files or gate state.
  Keep gitlink edits that are visible in and match the audited diff.
- Where: `loop/bin/loop:1413-1419,1680-1695` and the main closer
  tests in `tests/cli.rs`.
- Done when: Hand off a `code.txt` edit with the gitlink and checkout
  at A. With `diff.ignoreSubmodules=all`, leave the link at A, check
  out B and commit only in `.blt`. Close refuses, names the module,
  prints no commit steps and changes neither the handoff nor the gate
  state, HEAD, or issue. Test the same stop when main moved the link
  to B and back to A. After restoring the checkout to A, only
  `code.txt` is accepted and the normal gate rule applies: still valid
  for the registry-only move and run again for changed code history.
  A visible audited gitlink edit still works. The round 08 cases and
  the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Check that the accepted commit was not later reverted | Keep the round 08 decision. This issue checks gate results and does not change how the closer finds accepted code on main. |

## Decided by the person

No decision was needed from the person. The contract and scope stay
the same.

## Sources

`blt show B112`, round 08 `decision.md`, round 09 `handoff.md` and
`audit-lead.md`. No other auditor reports.

# Decision: B112, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Save the pass for the check that asked for it

- Change: Accept `lead-1`. Tie each save to the check that asked for the
  gate run. If a later check has different inputs, the save command from
  the first check must refuse and must not save a pass for the new inputs.
  Keep the rule that a closer does not copy a hash.
- Where: `loop/bin/loop:1851-1854,1912-1933,1998-2025`, the closer
  role text, and the main and branch closer tests in `tests/cli.rs`.
- Done when: In main mode, pass the LF gate from round 06, change the
  submodule file to CRLF, and run `close ID` again. The first save
  command refuses, `--finish` refuses, HEAD stays the same, and the
  issue stays in review. In branch mode, pass the gates on the first
  rebased tip, then rebase onto a new base where a gate fails and run
  `--check-base` again. The first save command refuses and the base
  check still asks for gates. In both modes a new check and pass on
  the current inputs can be saved. The existing tests and README
  gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Check that the accepted commit was not later reverted | Keep the round 06 decision. This issue checks gate results, not how the closer finds accepted code on `main`. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay
the same.

## Sources

`blt show B112`, round 06 `decision.md`, and round 07 `handoff.md`
and `audit-lead.md`. No other auditor reports.

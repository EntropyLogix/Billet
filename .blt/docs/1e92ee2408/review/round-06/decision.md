# Decision: B112, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Check gate inputs in initialized submodules

- Change: Accept `lead-1`. In main mode, include the checked bytes of
  tracked files outside `.blt` in initialized submodules in the gate
  state. A Git clean rule or submodule ignore setting must not hide a
  change to those bytes. Keep the real indexes intact.
- Where: `loop/bin/loop:1554-1578` and the main closer tests in
  `tests/cli.rs`.
- Done when: Put the LF/CRLF gate input in a local submodule. With
  `diff.ignoreSubmodules=all`, show that the gate fails on CRLF while
  the Git blob, submodule commit and outer fingerprint stay the same.
  A change from LF to CRLF before save makes `--gates-passed` refuse;
  the same change after save makes `--finish` refuse. In both cases
  HEAD stays the same and the issue stays in review. A new pass on
  the current files lets finish close. The main and branch tests and
  the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Check that the accepted commit was not later reverted | Keep the round 05 decision. This issue checks gate results, not how the closer finds accepted code on `main`. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay
the same.

## Sources

`blt show B112`, round 05 `decision.md`, and round 06 `handoff.md`
and `audit-lead.md`. No other auditor reports.

# Decision: B112, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Check the bytes of the files read by the gates

- Change: Accept `lead-1`. In main mode, use the checked worktree bytes outside `.blt` when saving a pass and before finish. A Git clean rule must not hide a change to those bytes. Keep the real index intact. Keep gates valid when only `.blt` changes or the closer only commits the checked patch.
- Where: `loop/bin/loop:1395-1401,1554-1560,1578-1580,1872-1885` and the main closer tests in `tests/cli.rs`.
- Done when: Add a tracked gate input with `text eol=lf`. Run a check that passes with LF and fails with CRLF. A change from LF to CRLF, with the same HEAD and Git blob, must make `--gates-passed` refuse if it comes before the save, and make `--finish` refuse if it comes after the save. In both cases, HEAD stays the same and the issue stays in review. A new pass for the current files lets finish close. The index, late code, accepted commit, and registry tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Check that the accepted commit was not later reverted | Both the base and this round have this gap. Do not change the old check for accepted code on `main` in this issue about gate results. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay the same.

## Sources

`blt show B112`, round 05 `handoff.md` and `audit-lead.md`, and round 04 `decision.md`. No other auditor reports.

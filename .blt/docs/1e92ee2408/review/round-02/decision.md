# Decision: B112, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Count submodule entry changes in the branch base check

- Change: Accept lead-1. The branch base check counts changes to submodule entries outside `.blt`, even when Git is set to hide them. Keep the `.blt` rule and the saved gate base.
- Where: `loop/bin/loop:1854` and branch closer tests in `tests/cli.rs`.
- Done when: A branch test saves a gate result, adds or changes only a submodule entry outside `.blt` on `main` with `diff.ignoreSubmodules=all`, rebases, and checks that `--check-base` says `Gates: run again`. The same test fails if Git can hide the change. The registry-only and saved-base tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2 | The same test fails on the unchanged base under `/config/workspace`. Do not change this unrelated test in B112. This audit does not count the full gates as passed. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay the same.

## Sources

`blt show B112`, round 02 `handoff.md` and `audit-lead.md`, and round 01 `decision.md`. No other auditor reports.

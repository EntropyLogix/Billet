# Decision: B112, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Keep the gates valid after a registry-only merge

- Change: Accept lead-1. For gate checks in main mode, compare the old and new trees and check each new commit against its first parent (an empty tree for a root commit). Count only paths outside `.blt`. Do not count a merge's diff from another parent as a new code change. Keep the full commit list.
- Where: `loop/bin/loop:1500-1505`, main closer tests in `tests/cli.rs`.
- Done when: A registry-only branch forked before a code commit can merge after the handoff. The closer lists the side commit and merge, says `Gates: still valid`, and goes on. A merge that drops a code file from the audited head still says `Gates: run again`, even if the new commits match their first parents for code. The code revert tests still pass.

### D2 (P2) Test a new branch tip on the same base

- Change: Accept lead-2. Add a case that checks a base with gates due, amends only the branch commit message, then tries to save without a new check.
- Where: `tests/cli.rs:14634-14689`.
- Done when: The base stays the same, the tip changes, and `--gates-passed` refuses with `were not checked for this code`. Removing only the tip check makes the test fail.

### D3 (P3) Name the base of the branch commit list

- Change: Accept lead-3. Use `Commits since the gate base:` in branch mode. Keep `Commits since the handoff:` in main mode.
- Where: `loop/bin/loop:1852-1854`, branch output checks in `tests/cli.rs`.
- Done when: After saving a gate result and moving main, the branch output names the gate base and lists only commits after that base. The main output keeps its label.

## Rejected points

None.

## Decided by the person

No decisions were needed from the person. The contract and scope stay the same.

## Sources

`blt show B112`, `handoff.md`, `audit-lead.md`. No other auditor reports.

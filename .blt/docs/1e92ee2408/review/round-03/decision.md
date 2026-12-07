# Decision: B112, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Do not finish on a stale main gate result

- Change: Accept `lead-1`. In main mode, check that the gate result still covers the code before `--finish` closes the issue. If `main` moved after the closer started and the new commits change code, name the commits and require a gate run for that code. Allow finish after the gates pass. A move that changes only `.blt` must not require a new gate run.
- Where: `loop/bin/loop:1509-1526,1553-1558,1960-1978`, `loop/roles/closer-main.md`, and main closer tests in `tests/cli.rs`.
- Done when: Start the closer with audited code already committed and `Gates: still valid`. Add a code commit that leaves the diff and untracked parts of the fingerprint unchanged. The printed finish command must stop and leave both `main` and the issue status unchanged. Show that a failed gate still leaves the issue in review and a pass for the new code lets finish close it. A `.blt`-only move after the closer starts still lets finish close without gates.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No findings were rejected in this round. |

## Decided by the person

No decisions were needed from the person. The contract and scope stay the same.

## Sources

`blt show B112`, round 03 `handoff.md` and `audit-lead.md`, and round 02 `decision.md`. No other auditor reports.

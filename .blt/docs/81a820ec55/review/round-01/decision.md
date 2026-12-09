# Decision: B135, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the same issue after sync

- Change: Accept `lead-1`. Make `reopen`, all notes, `work`, and
  `contribute` use the same issue after sync changes its number. Do
  not ask the author to edit the commands.
- Where: `loop/bin/loop:5647-5663`.
- Done when: A fork test uses a local issue that moves from B2 to B3
  at sync and leaves a different issue at B2. The printed commands
  reopen B3 and add all findings to it. B2 stays as it was. `work`
  and `contribute` also name the issue now at B3.

### D2 (P1) Give findings on workflow changes

- Change: Accept `lead-2`. In normal `receive`, show the changes-needed
  verdict, findings, and comment even when the PR changes a workflow.
  Do not lift the stop on push, CI approval, or merge.
- Where: `loop/bin/loop:6461-6471`.
- Done when: A workflow PR with a changes-needed lead report shows
  the findings and comment. It posts once on `yes` with the same head,
  and not without `yes`, on a moved head, or in audit-only mode.
  None of these runs pushes, approves CI, or merges.

### D3 (P2) Clear old reports when the same PR is closed

- Change: Accept `lead-3`. Clear old reports on the next run for the
  same PR even when it stops because the PR is closed.
- Where: `loop/bin/loop:4244-4247,6420`.
- Done when: A test keeps PR 7 reports after a run for PR 8, then
  closes PR 7 and runs receive for it. Receive still refuses the
  closed PR, removes its old reports, and keeps the PR 8 reports.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings are backed by local probes. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description and round 01 `handoff.md`.
- Round 01 `audit-lead.md`: `lead-1`, `lead-2`, and `lead-3`.
  No other auditor reports were present.

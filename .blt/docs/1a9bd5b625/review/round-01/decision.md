# Decision: B131, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep title edits when replacing a renumber

- Change: Accept a clean replay of the author's later issue edits
  while replacing the old receive renumber. Do not lose the edits
  or skip checks on the final candidate.
- Where: `loop/bin/loop:4856-4862` (lead-1).
- Done when: After a first renumber, edit the issue title in an author
  commit and move main in an unrelated file. The second renumber
  succeeds, keeps the new title, and leaves one receive renumber.

### D2 (P1) Use the whole CI wait in shell arithmetic

- Change: Turn every accepted wait value into plain integer digits
  before the shell computes the deadline.
- Where: `loop/bin/loop:3497,5968` (lead-2).
- Done when: `900`, `900.0`, and `9e2` all give the same 900-second
  wait with jq 1.7. The default and invalid-value checks still pass.

### D3 (P2) Replace a receive renumber after an author rebase

- Change: Recognize an unchanged replay of a known receive renumber
  using evidence stored on the machine, not the commit title alone.
  Keep the rule that a new author head audits again.
- Where: `loop/bin/loop:4807-4828` (lead-3).
- Done when: A local test rebases the branch as the author, with an
  unchanged receive renumber patch and a new commit SHA. A later
  receive audits the new head and leaves one receive renumber. An
  unrelated author commit with a `Renumber` title stays.

### D4 (P2) Show the audit verdict when a workflow stops receive

- Change: In `--audit-only`, report the lead verdict when the audit
  ran, even when a workflow change stops receive. Keep the workflow
  stop and its next step.
- Where: `loop/bin/loop:5933-5946` (lead-4).
- Done when: Local stub tests can tell `accepted` from `changes needed`
  for a workflow change. Both print findings and make no GitHub change.

### D5 (P2) Test the registry check with `--no-audit`

- Change: Add a case with green CI and a candidate that fails
  `blt check`, without using a protected file or workflow change
  to stop it first.
- Where: `tests/cli.rs:28496` (lead-5).
- Done when: The run stops at `blt check`, with no audit calls, push,
  CI approval, or merge. Bypassing the registry check for `--no-audit`
  makes the test fail.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five lead findings need changes. |

## Decided by the person

No new decision. Keep the issue text and scope as they are.

## Sources

- B131 contract and `handoff.md`, round 01.
- `audit-lead.md`, round 01 (lead-1 through lead-5). No other auditor
  reports were available.

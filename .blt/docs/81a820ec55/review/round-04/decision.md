# Decision: B135, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Stop if the head moves during the fork check

- Change: Accept `lead-1`. Check the live pull request against the
  audited head after checking the fork and before the comment call.
  Stop if the head has changed.
- Where: `loop/bin/loop:5721-5731`, `tests/cli.rs:31377-31388`.
- Done when: A stub moves the head after the fork check samples the
  old head but before it returns. On `yes`, no comment is posted.
  The unchanged-head case still posts once.

### D2 (P1) Keep local work when old reports expire

- Change: Accept `lead-2`. Clear the old report files for the same
  PR. Do not remove a worktree if that would delete other local work.
- Where: `loop/bin/loop:5592-5610`, `tests/cli.rs:31390-31433`.
- Done when: Add an untracked draft beside the code in the marked
  old report worktree. The next run for the same PR removes the old
  reports but keeps the draft. A report-only worktree can still be
  removed. The tests for other PRs, unmarked worktrees and a closed
  PR still pass.

### D3 (P2) Keep the expected result when the problem has a semicolon

- Change: Accept `lead-3`. Keep the place, the problem and the
  expected result in one note even when the long problem contains
  a semicolon.
- Where: `loop/bin/loop:5650-5660`, `tests/cli.rs:31357-31370`.
- Done when: Real `blt` accepts the note from the `lead-3` case. It
  includes `src/check.rs:10`, `skips the limit` and
  `Reject the bad data.` within 500 characters. Short notes are not
  changed.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings were reproduced with local probes. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description, round 04 `handoff.md` and round 03 `decision.md`.
- Round 04 `audit-lead.md`: accepted `lead-1`, `lead-2` and `lead-3`.
  There were no other auditor reports.

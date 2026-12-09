# Decision: B135, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Read the live head after remote checks

- Change: Accept `lead-1`. Check origin, the remote base, and the
  fork before the last read of the live PR for the comment. Check
  that reply against the audited head and stop on a change.
- Where: `loop/bin/loop:4355-4385,5771-5775`.
- Done when: A stub moves the PR head during the remote base read
  and keeps the base the same. On `yes`, no comment is sent. A
  stable head still gets one comment.

### D2 (P1) Keep reflog entries that protect local commits

- Change: Accept `lead-2`. Clear the old reports, but do not remove
  a worktree when its HEAD reflog keeps local commits alive.
- Where: `loop/bin/loop:5634-5652`.
- Done when: Make a commit on detached HEAD in an old report
  worktree, then switch to the old head without making a branch.
  The next receive for that PR clears the old report. The local
  commit is still in the worktree's reflog. A report-only worktree
  can still be removed.

### D3 (P2) Stop rather than post an incomplete comment

- Change: Accept `lead-3`. If any `Finding:` outside code blocks is
  not three nonempty strings, name the bad finding and keep the
  report path. Do not offer or post the comment.
- Where: `loop/bin/loop:5709-5714,5752-5759`.
- Done when: One good `Finding:` and one bad `Finding:` give a
  clear refusal, no preview or prompt, and no post on `yes`. Both
  lines stay in the saved lead report. Good-only reports still
  give one note per finding.

### D4 (P2) Do not keep a second copy of the report

- Change: Accept `lead-4`. The Codex reply file is a scratch copy.
  Do not leave it in the workspace after the named reports expire.
  Do not remove files that a person made in the workspace.
- Where: `loop/bin/loop:5347,5373,5400-5404,5650-5652`.
- Done when: A Codex stub writes a reply to `--output-last-message`.
  The report path still holds the saved report after the first run.
  After the next receive for that PR, neither the report nor a
  scratch copy of the reply remains. Other PR reports stay.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Local probes reproduced all four findings. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description, round 06 `handoff.md`, and round 05 `decision.md`.
- Round 06 `audit-lead.md`: accepted `lead-1` through `lead-4`.
  No other auditor report was present.

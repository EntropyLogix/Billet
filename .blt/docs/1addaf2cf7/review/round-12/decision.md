# Decision: B116, round 12

## Verdict

accepted

## Changes

None for a new round. Round 11 D1 is done: the closer saves a
later gitlink stop before the rebase ends. The tests at
`tests/cli.rs:15244-15362,14926-14944` show that both gate and
finish forms refuse after the rebase, even when neither net diff
moves the link. The issue, branch, and worktree stay. A probe
also checked a failed save and a retry at the same stop.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No new decision or contract change. The scope note of
2026-12-08 20:19:08 UTC stands: give gitlink cases to the person.
B121 owns automatic support.

## Sources

- `audit-lead.md`: accepted, no findings. No other auditor reports
  in round 12.
- B116 contract and scope note, `handoff.md`, and
  `round-11/decision.md`.

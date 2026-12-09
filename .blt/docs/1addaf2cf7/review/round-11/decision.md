# Decision: B116, round 11

## Verdict

changes needed

## Changes

### D1 (P1) Save a gitlink stop at a later conflict

- Change: When the closer sees a gitlink in the unmerged index at
  any stop in the approved rebase, record the round's gitlink stop
  before handing the case to the person. Keep that stop after the
  person ends the rebase, even when neither net diff moves the link.
  Both finish forms must give the case to the person in `Next:`.
  Do not add automatic gitlink support.
- Where: `loop/roles/closer-branch.md:36-46`,
  `loop/bin/loop:2834-2848,2894-2897`,
  and the closer conflict tests in `tests/cli.rs`.
- Done when: A test starts with an approved text conflict, then
  reaches a gitlink conflict, and uses the role's handoff step.
  It ends the rebase by hand with the gitlink from main and
  fast-forwards main. Both finish forms refuse with `Next: a person`
  even though the link does not show in either net diff. The gate
  commands do not save a pass. There is no report, the worktree and
  branch stay, and the issue stays in review. The three existing
  gitlink stop tests, the no-yes, pass, and failed-gate tests, the
  ignored-path tests, and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

The B116 scope note of 2026-12-08 20:19:08 UTC stands. B116
must hand gitlink cases to the person. B121 owns automatic
support. D1 keeps the stop from round 10; it asks for no scope
or issue text change. No new decision from the person this round.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`. No other auditor
  reports in round 11.
- B116 contract and scope note, B121, `handoff.md`, and
  `round-10/decision.md`.

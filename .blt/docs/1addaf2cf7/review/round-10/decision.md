# Decision: B116, round 10

## Verdict

changes needed

## Changes

### D1 (P1) Hand gitlink cases to the person

- Change: Stop the automatic conflict-fix path if a conflict,
  the accepted change, or the fix touches a gitlink. If a closer
  tries to finish such a case, refuse before writing the report,
  removing the worktree or branch, or closing the issue. Give
  the person the case in `Next:`; do not send them from plain
  `--finish` to an automatic finish that closes it. Keep the
  no-yes stop, the gate check, and the report for in-scope fixes.
- Where: `loop/bin/loop:2547-2616,2667-2687,2826-2837`;
  conflict steps in `loop/roles/closer-branch.md` and
  `loop/README.md`; closer conflict tests in `tests/cli.rs`.
- Done when: Test a gitlink conflict and a text conflict whose
  accepted change also moves a gitlink. The tool hands both to
  the person. An automatic finish attempt cannot close either,
  remove the branch or worktree, or write a finish report.
  Keep the ignored-path tests, the three tests in B116's
  `Done when`, and the README gates passing.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-2` in B116 | The test gap is real, but proof for an automatic finish with gitlinks belongs to B121. Do not extend the positive gitlink finish test here. |
| Round 09 D1 and round 08 D2 as positive gitlink finish requirements | The test now passes, but the person's later scope decision replaces success with a handoff to the person. Keep the round 08 D1 path safety checks. |

## Decided by the person

The recorded B116 decision of 2026-12-08 20:19:08 UTC stands:
the closer gives a conflict or change that touches a gitlink to
the person. B121 covers automatic finish for those cases. This
narrows the finish and conflict-fix record points to in-scope
fixes. No new scope decision or issue text change in this session.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`; `lead-2` goes with
  the proof work in B121. No other auditor reports in round 10.
- B116 contract and scope note, B121, `handoff.md`,
  `round-09/decision.md`, and `round-08/decision.md`.

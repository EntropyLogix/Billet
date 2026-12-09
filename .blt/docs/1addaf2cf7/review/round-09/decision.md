# Decision: B116, round 09

## Verdict

changes needed

## Changes

### D1 (P1) Keep gitlinks in the proof of the accepted change

- Change: Include gitlink changes in the proof when the closer
  records and checks the accepted range, even when Git diff
  settings hide a named submodule. The same accepted range must
  give the same proof before and after such a setting changes.
  Keep the checks for the accepted change, the person's yes, the
  gate pass and the merge.
- Where: `loop/bin/loop:1402-1404,2320-2325,2561-2563`;
  closer conflict tests in `tests/cli.rs`.
- Done when: A test names `module` in `.gitmodules` and resolves
  a gitlink conflict to a new commit. It saves the yes and gate
  pass, fast-forwards main, sets `submodule.module.ignore=all`,
  and finishes without changing the accepted or merged commit.
  It checks that the committed `conflict-fix.diff` shows the
  accepted and merged gitlink commits and that the issue is
  closed. The round 08 checks and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No contract or scope change was asked for or made. D1 keeps the
existing contract to finish after a recorded yes and gate pass and
to show what was merged.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`. No other auditor
  reports in round 09.
- B116 contract, `handoff.md` and `round-08/decision.md`.

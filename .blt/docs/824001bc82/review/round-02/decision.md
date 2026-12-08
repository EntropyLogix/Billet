# Decision: B134, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Stop for a local cherry-pick

- Change: Check for a local cherry-pick at the same points as a local
  merge. Before the GitHub merge, refuse and say to finish or stop the
  cherry-pick, then retry. After the GitHub merge, keep `Verdict: merged`
  and tell the person to finish or stop the cherry-pick before pulling.
- Where: The local operation checks in `loop/bin/loop`; `tests/cli.rs`.
- Done when: A test leaves a cherry-pick in progress on `main`, with
  the conflict resolved and just another issue's file staged. Receive
  does not call the mock merge. Both tips, `CHERRY_PICK_HEAD` and the
  staged file stay put, and `Next:` says what to do. A cherry-pick
  started by the mock merge leaves local `HEAD` and the staged file
  in place and gives the post-merge `Next:` line.

### D2 (P2) Check new local issue files, not just their names

- Change: Do not treat a new `.blt/open/<key>.md` or
  `.blt/closed/<key>.md` as an issue based only on its path. Apply this
  check at the same points as the check for local documents. Keep
  support for valid local work on other issues.
- Where: `receive_check_main_changes` in `loop/bin/loop`; `tests/cli.rs`.
- Done when: A test writes a malformed untracked file under a valid
  issue name and receives a PR for a different issue. Receive refuses
  before the mock merge and leaves both tips and the file in place.
  A new file made by `blt add` for a different issue still passes and
  stays in place.

## Rejected points

| Point | Reason |
| --- | --- |
| Add number clash checks to B134 | B139 and B126 already cover those cases. |

## Decided by the person

No new decision from the person. No contract point changed. Both
changes keep the existing rule that only local files of other issues
may stay when receive moves `main`.

## Sources

- `blt show B134`, `handoff.md` and the round 01 decision.
- `audit-lead.md`: `lead-1` accepted as D1; `lead-2` accepted as D2.
  `blt-loop status B134` listed no other auditor reports.

# Decision: B134, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Stop for local operations without a head ref

- Change: Stop when a local cherry-pick or revert is still in the
  Git sequencer even if its head ref is absent. Also stop for a
  pending `git am`. Use the same early and late checks as for the
  local merge, cherry-pick, and revert refs. In each case, say to
  finish or stop the operation before retrying or pulling.
- Where: `receive_check_main_operation` in `loop/bin/loop`;
  `tests/cli.rs`.
- Done when: Tests leave a multi-commit `git cherry-pick --no-commit`
  or a `git am` in progress on `main`, with the conflict resolved and
  only another issue's file staged, and no operation head ref.
  Before the remote merge, receive stops without calling mock `gh`
  merge and leaves both tips, the staged bytes, and the operation
  state in place. If the mock merge starts the operation, only the
  remote tip moves. Check `Verdict: merged` for the late cases and
  the `Next:` line for both early and late cases. Existing checks
  for local operations and valid work on other issues still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Add number clash checks to B134 | B139 and B126 already cover those cases. |

## Decided by the person

No new decision from the person. No contract point changed. D1 keeps
the rule that other local changes stop receive.

## Sources

- `blt show B134`, `handoff.md`, and the round 03 decision.
- `audit-lead.md`: `lead-1` accepted as D1.
- `blt-loop status B134` listed no other auditor reports in round 04.

# Decision: B134, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Use only PR paths to find the issues changed by the PR

- Change: Use the PR diff for issue keys. Use both the PR diff and
  the files to be fast-forwarded for file overlap. Keep the key and
  path checks before the remote merge and before the local
  fast-forward.
- Where: `receive_check_main_changes` and its calls in
  `loop/bin/loop`; `tests/cli.rs`.
- Done when: A test leaves local `main` behind an upstream document
  commit for another issue and adds a local note to that issue's
  file. A PR for a different issue merges, local `main` moves, and
  the note stays. A case that edits the upstream document locally
  stops before the remote merge. The PR key and late conflict checks
  still pass.

### D2 (P2) Test the last pick and a revert with no head ref

- Change: Add cases in the headless operation test for a conflict on
  the last pick and for a revert in the sequencer with no head ref.
- Where: `tests/cli.rs:29003`.
- Done when: The first case shows one line in `sequencer/todo`.
  The second shows a revert in `sequencer/todo` and no `REVERT_HEAD`.
  Each stops before the mock merge or before local `main` moves,
  depending on when it starts. Check both tips, the staged blob, the
  pending state, and the verdict and `Next:` for that operation.

### D3 (P2) Test the check just before the remote merge

- Change: In a receive test, start a headless cherry-pick from the
  mock check-runs call, after the first checks on local `main`.
- Where: `tests/cli.rs`, mock `gh` and the headless operation test.
- Done when: The test checks that the mock merge was not called,
  both tips and the staged blob and sequencer state stay, the verdict
  is `not merged`, and `Next:` says to finish or stop the cherry-pick
  and retry. Removing the operation check just before `gh pr merge`
  must make the test fail.

## Rejected points

| Point | Reason |
| --- | --- |
| Add number clash checks to B134 | B139 and B126 already cover those cases. |

## Decided by the person

No new decision from the person. No contract point changed. D1
keeps the rule that valid work on issues the PR does not change can
stay. D2 and D3 test the prior round's operation checks.

## Sources

- `blt show B134`, `handoff.md`, and the round 04 decision.
- `audit-lead.md`: `lead-1` accepted as D1, `lead-2` as D2,
  and `lead-3` as D3.
- `blt-loop status B134` listed no other auditor reports in round 05.

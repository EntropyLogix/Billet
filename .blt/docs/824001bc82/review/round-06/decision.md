# Decision: B134, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Stop when an incoming path overlaps a nested checkout

- Change: Treat a local Git status path ending in `/` as covering
  that directory and its children. Use this rule for PR and
  fast-forward path overlap, before the remote merge and before the
  local fast-forward. Keep issue keys from the PR diff only.
- Where: `receive_check_main_changes` in `loop/bin/loop`;
  `tests/cli.rs`.
- Done when: A test adds an upstream document inside a local
  nested checkout under another issue's docs. The outer repo
  ignores the file, but the file has an unstaged draft in the
  nested repo. With the checkout there before receive, the test
  checks that the mock merge is not called, neither tip moves, and
  the draft stays. With the checkout made during the mock merge,
  only the remote tip moves, the draft stays, and the output says
  `Verdict: merged` with a `Next:` line. The test must fail if the
  directory path no longer matches its children. Keep the other
  issue work and upstream path tests green.

## Rejected points

None.

## Decided by the person

No new decision from the person. No contract point changed.

## Sources

- `blt show B134`, `handoff.md`, and the round 05 decision.
- `audit-lead.md`: `lead-1` accepted as D1.
- `blt-loop status B134` listed no other auditor reports in round 06.

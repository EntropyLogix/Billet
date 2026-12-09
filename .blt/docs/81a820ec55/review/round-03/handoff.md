# Handoff: B135, round 03

## Summary

`receive` tells the author how to fix the lead findings. The comment
works for an open or closed issue, and cleanup leaves other worktrees
in place.

## Changes

- Mark the report workspace outside the PR checkout with the host,
  repo and PR number. Remove only marked, detached worktrees for the
  same PR and Git repo. Leave older unmarked workspaces in place.
- After sync, check the issue by key. Reopen it only if it is closed,
  then add the notes. The commands still use the same key if the issue
  number changes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: leave other worktrees | `tests/cli.rs:31353-31396`: a closed PR 7 still gives a refusal and loses its old report. PR 8 keeps its report. An unmarked detached worktree with a matching name keeps its untracked file. |
| D2: commands work for an open issue | `tests/cli.rs:31015-31041`: after sync the test runs the printed registry commands with `sh -eu`. The issue stays open and gets exactly one owner note per finding. |
| Closed issue and key after sync | `tests/cli.rs:30959-30984`: sync moves the author's B2 to B3. The printed commands reopen B3 and add the notes there; the upstream B2 is not changed. `work` and `contribute` keep the same key. |
| Findings, command order and consent | `tests/cli.rs:31170-31218,31251-31298,31314-31333,31345-31351`: findings and comment come before consent; no answer, `no`, and a moved head post nothing; `yes` posts once. The comment has three notes for three findings, and the real `blt` takes the quoted and cut notes. |
| Report paths and expiry | `tests/cli.rs:31220-31249,31299-31312,31353-31396`: reports stay at the printed path until the next run for their PR. The other PR keeps its reports. `loop_receive_replaces_old_renumber` also passes in the full suites. |
| Workflow changes | `tests/cli.rs:31046-31136`: normal receive shows the findings and comment, and posts once after `yes` with the same head. No answer, a moved head, and audit-only post nothing. None of the runs pushes, approves CI, or merges. |

No live GitHub comment was posted. The tests use a local `gh` stub.

## Contract notes

None listed.

## Checks run

- `cargo fmt --all` and `cargo fmt --all -- --check` passed.
- `sh -n loop/bin/loop` and `git diff --check` passed.
- `cargo test --locked --test cli loop_receive_changes --quiet` passed
  (3 tests).
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --lib --test cli --quiet` and
  `cargo +1.89 test --locked --quiet` passed (13 lib and 353 CLI tests
  each).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 71e631060d983e406afc7ffa989f42bf181fb969 diff bbd1e12c38a4 untracked e69de29bb2d1

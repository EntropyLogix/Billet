# Handoff: B135, round 06

## Summary

`receive` keeps a paused rebase, makes no comment from an empty
finding list, and keeps the main result in a long note.

## Changes

- Clear old reports but keep the worktree when Git has work in progress.
- Read each `Finding:` as three JSON strings: place, problem, and
  expected result. Skip bad lines. Without a finding, show the report
  path but no preview or prompt.
- Cut long fields apart. A semicolon in one field does not split it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: paused rebase | `tests/cli.rs:31625-31655`: a rebase stops at the report head with clean tracked files. A run for the closed PR removes the reports. The rebase can continue and keeps `local.txt`. |
| D2: no findings | `tests/cli.rs:29182-29206`: a bare `Finding:`, `No findings.`, and a bad JSON field all keep `audit-lead.md`, give no preview or prompt, and do not post on `yes`. |
| D3: long notes | `tests/cli.rs:31414-31489`: real `blt` takes the short and long notes. The queue note keeps `src/queue.rs:40`, the stale token problem, `Return HTTP 409 for a stale token.`, and the last part of the result within 500 characters. The other semicolon cases still pass. |
| Findings, commands and consent | `tests/cli.rs:31255-31307,31340-31387`: findings come before the preview and prompt, with one note per finding and the commands in order. No input or `no` posts nothing. `yes` posts once. |
| Same head and workflow changes | `tests/cli.rs:31492-31509`: a head change during the fork check stops the post. `:31110-31187`: workflow changes still give a preview in normal mode, with no post in audit-only mode and no push, CI approval or merge. |
| Same issue after sync | `tests/cli.rs:31008-31037,31065-31090`: the commands reopen and add notes to the issue moved from B2 to B3 without changing B2. An open issue gets the notes without a reopen. |
| Report path and expiry | `tests/cli.rs:29169-29206,31385-31412,31509-31569`: print one report path even if only an extra report was saved. Clear old reports for the same PR, including a closed PR. Keep other PRs, drafts, manual reports and unmarked worktrees. |

The head read and the comment call are separate. Tests use local
GitHub stubs; no live comment was posted.

## Contract notes

None listed.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed: 28 tests.
- `cargo +1.89 test --locked --quiet` passed: 13 lib and 354 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 71e631060d983e406afc7ffa989f42bf181fb969 diff aa83c6ac3332 untracked e69de29bb2d1

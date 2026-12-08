# Handoff: B131, round 06

## Summary

Fixed D1 from round 05. The contract did not change.

## Changes

- Use the same rule for retry commands with the current number or `N`.
- Keep `--audit-only` in the bad number and pull request stops. The
  separate take command after acceptance still has no flag.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: retry mode | `tests/cli.rs:27660-27718` checks `Next:` in both modes for a bad number, closed pull request, wrong repository, wrong base branch, and head not from a fork. Before the fix, the test failed at `:27672` because `receive 0 --audit-only` lost the flag. `tests/cli.rs:28285-28289` checks the separate take command after acceptance. |
| Audit only | `tests/cli.rs:28262-28307,28374-28431` checks findings and verdicts and no push, CI approval, merge or comment. `tests/cli.rs:28353-28368` checks the stop when the fork does not allow edits. |
| Saved audit | `tests/cli.rs:28308-28347,28538-28697` checks reuse for the same SHAs and equal patches after a clean rebase. `tests/cli.rs:28441-28523,28702-28767` checks new author heads, changed contracts or patches, and that skips and refusals do not count. `tests/cli.rs:26814-26846` checks that a report in the PR does not count. |
| One renumber | `tests/cli.rs:28771-28789,28931-29000` checks that the second renumber removes the old one and keeps the author's work. |
| No audit | `tests/cli.rs:29006-29113` checks green CI on the pushed head, the skip in output and the merge record, no audit session, and stops for red CI, a protected path, a workflow change, and a failed `blt check`. `loop/SKILL.md:55-60` requires the person's request in this session. |
| CI wait and local main | `tests/cli.rs:29119-29209` checks the default wait and the value from the loop file. `tests/cli.rs:26801,28229` checks the fast-forward SHA and the reason main did not move. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`,
  `sh -n loop/bin/loop`, and `git diff --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`:
  each passed 349 tests (13 lib, 336 CLI).
- Cargo ran offline. Tests use local GitHub stubs. No live GitHub or
  macOS run was used.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b131
Branch: b131-make-a-second-receive-run-cheap-and-clear
Fingerprint: HEAD 737c947012bf4ca65037064010bdabe434bd6231 diff 3b8ac72f2c37 untracked e69de29bb2d1

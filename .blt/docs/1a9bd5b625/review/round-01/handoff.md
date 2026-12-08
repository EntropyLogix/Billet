# Handoff: B131, round 01

## Summary

`receive` can use a past local audit, replace its own renumber commit, and
show what happened to local main. It has two new audit flags.

## Changes

- The CI wait is 1800 seconds. The loop file can set
  `receive.ci_wait_seconds`.
- A local record ties a lead's accepted decision to the PR head,
  contract, base and candidate. A clean rebase can keep the decision if
  `git patch-id --verbatim` still matches. If Git cannot give that patch
  ID, only the exact base and candidate can match.
- `--audit-only` stops after the audit. `--no-audit` leaves the merge
  checks in place. The local merge record says how the audit was done.
- The person chose to go on without a designer or architect review first.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| CI wait and loop file | `tests/cli.rs:28573` checks 900 from the file, 1800 by default, and refuses bad values. |
| Audit only and repeat with the same SHAs | `tests/cli.rs:28173` checks findings and verdict, no push, approval, merge or comment, then a merge with the same audit call count. |
| Same patch after rebase | `tests/cli.rs:28335` checks reuse after the base moves, then reuse on a head pushed by `receive` after a CI stop. |
| New head, contract or patch | `tests/cli.rs:28249` checks a new head with the same patch, a new contract at the same head, and no reuse of a rejected verdict. `tests/cli.rs:28391` checks a new patch at the same head. |
| Reports from the PR do not count | `tests/cli.rs:26822` checks that a PR's own decision stays as it was and a fresh round is used. |
| One receive renumber | `tests/cli.rs:28391` checks that two renumbers leave one receive renumber, keep the author's commit, and set the right number. |
| Skip audit with merge checks | `tests/cli.rs:28496` checks a green merge, no audit calls, the exact skip line in output and record, and stops on red CI, a protected file and a workflow change. `loop/SKILL.md:58` limits the flag to this session's request. |
| Local main | `tests/cli.rs:26791` checks the fast-forward SHA. `tests/cli.rs:28160` checks the reason when local main is dirty after merge. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --quiet --locked --lib --test cli`: passed.
- `cargo +1.89 test --quiet --locked`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `git diff --check`: passed.
- The receive tests use a local GitHub stub. No live PR was used.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b131
Branch: b131-make-a-second-receive-run-cheap-and-clear
Fingerprint: HEAD 737c947012bf4ca65037064010bdabe434bd6231 diff 7af8f1c4e3b0 untracked e69de29bb2d1

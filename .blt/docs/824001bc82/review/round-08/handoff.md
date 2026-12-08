# Handoff: B134, round 08

## Summary

`receive` now keeps staged deletions of a tracked issue and its tracked
document when the PR does not touch them.

## Changes

- Check the issue file in local `HEAD` when both it and its tracked
  document are deleted. Keep the PR key, path, and orphan checks.
- Test both times for the deletions: before receive and during the mock
  merge. Use a deeper draft in both nested checkout tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Keep deletions from before or during the merge | `tests/cli.rs:29593-29619,29632-29653` checks the mock merge, both tips, and both deletions still staged. With the round 07 script in a copy, `cargo test --locked --quiet --test cli loop_receive_allows_other_issue_deletions_` failed both cases: the early run did not merge and the late run did not fast-forward. Both pass with the fix. |
| D1: Still stop for a new document with no issue | `tests/cli.rs:29606-29630,29657-29659` checks that a new document for the deleted issue stops receive, neither tip moves, and the new file and staged deletions stay. The orphan test at `tests/cli.rs:29368` also passes. |
| D2: Protect a deeper draft at both stages | `tests/cli.rs:28870-28898,28916-28953` uses `nested/deep/local.md` but Git lists only `nested/`. It checks the draft, both tips, and `Next:`. In a copy, a mutant that checked only direct children failed both tests with `upstream draft` in place of `local draft`. |
| Keep other issue work | `tests/cli.rs:28669` checks fast-forward, the staged claim, the unstaged note, and the new document. `tests/cli.rs:28759` checks overlap with upstream paths and keeps issue keys from the PR diff only. |
| Stop for changes to PR files or outside `.blt/` | `tests/cli.rs:28958` checks refusal before merge, and `tests/cli.rs:29006` checks refusal before fast-forward with `Next:`. `tests/cli.rs:28565` checks refusal for `dirty.txt`. |
| README gates | Format, Clippy, and both full test runs passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed 39 tests.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and 361 CLI tests.
- Tests and probes used mock `gh` and local Git repos. No live merge ran.

## Disputed

None.

## Unrelated problems recorded

None this round.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff 364c67830238 untracked e69de29bb2d1
Change: 1129e14626f9662d04ac77255c13dacec504394e

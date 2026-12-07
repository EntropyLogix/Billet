# Handoff: B112, round 06

## Summary

The main closer checks the file bytes on disk before it saves a gate pass
and before finish. Git clean rules cannot hide a change to those bytes.

## Changes

- Keep the Git tree check for paths and modes. Add a hash of the raw bytes
  of each regular file outside `.blt`. Do not change the real index.
- Add a test for a file with `text eol=lf`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 05 D1: raw bytes before save and finish | `tests/cli.rs:15023` passes a gate with LF, then shows that CRLF fails the gate but has the same Git blob and no Git diff. The change before save makes `--gates-passed` refuse. The change after save makes `--finish` refuse. Both leave HEAD and the issue in review as they were. A new pass for different LF bytes lets finish close. Before the fix, the test failed because the stale save was accepted. |
| The real index and late worktree edits | `tests/cli.rs:14958` checks that finish refuses a late edit, accepts a new pass, and keeps the staged and on-disk file contents out of the closer commit. |
| Main moves only in `.blt` and names the commits | `tests/cli.rs:14751` and `:14801` check the commit list and valid gates after a registry commit and a registry merge. `:15156` closes after a late registry commit. |
| Main moves with code changes | `tests/cli.rs:14858` shows the commit, asks for the gates, and closes after a pass. `:14887` checks a failed gate, a stale save and finish, and a new pass. `:14824`, `:15178`, and `:15205` check code changes in a merge or revert. |
| The accepted commit does not make the gates due | `tests/cli.rs:15103` closes after the accepted commit and a registry commit with and without a saved pass. It refuses when a later commit changes code. |
| A changed diff, changed untracked files, or HEAD outside the old history | `tests/cli.rs:15244` and `:15273` check that close refuses and writes no `Change:` line. |
| Branch mode checks and saves the base | `tests/cli.rs:14524` checks registry and code moves, the commit list, and the new gate base. `:14635` checks a gitlink update hidden by Git config. `:14673` refuses a save after the checked tip changes. `loop/roles/closer-branch.md:12-21` gives the commands with no hash to copy. |
| Round 05 rejected point: check for a later revert of accepted code | No change to the accepted code check. The round changes only the saved gate state. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- With the default `TMPDIR`, `cargo test --locked --quiet --lib --test cli`
  and `cargo +1.89 test --locked --quiet` each passed 13 library tests and
  305 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 2d4adec99e78 untracked e69de29bb2d1

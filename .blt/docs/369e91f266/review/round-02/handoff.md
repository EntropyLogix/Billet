# Handoff: B136, round 02

## Summary

The fixes for D1 and D2 are ready for audit. The issue contract did not
change.

## Changes

- D1: `sync` saves the old and new hashes of commits it replays.
  `contribute` follows those links when a close note names an old
  commit. It uses a mapped commit only if there is one match in the
  current local range. The PR tip check and lease did not change.
- D2: The closer saves the base of the accepted worktree change in the
  handoff. It uses that base to prove the change is on main after the
  branch is removed. For an empty change, it checks that the audited
  commit is on main. A retry keeps the existing note for that close.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: send both closes after an upstream rename | `tests/cli.rs:25704` sends round 01 and runs `receive` until it pushes the rebased branch. It then syncs, reopens, closes round 02, and sends it after another upstream advance. The same PR has both code commits in order, with the first change in `moved.txt` and the second in `fix.txt`. Upstream stays put. |
| D2: retry the second close | `tests/cli.rs:25823` fails `blt close` once after cleanup for both a committed change and an empty change. It checks the merge before the failure, then checks that the retry closes the issue, leaves the worktree and branch removed, and keeps both exact notes in order. |
| Fresh worktree after reopen | `tests/cli.rs:25704` checks that the first worktree and branch are removed and that the next `dev` makes a new worktree from current main. |
| Replace a known tip only | `tests/cli.rs:25904` checks candidates pushed by `receive` with and without renumbering, and rejects a renumber commit with an extra note. `tests/cli.rs:25629` rejects an unknown tip; `tests/cli.rs:26037` stops when the tip moves during the gates. |
| Fork guides | `CONTRIBUTING.md:44` and `loop/README.md:496` still give sync, reopen, findings as notes, a new round, and contribute. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `git diff --check "$(git merge-base HEAD main)"`: passed.
- `cargo fmt --all -- --check`: passed.
- Both tests for D1 and D2 passed when run by name.
- `cargo test --locked --quiet --lib --test cli`: 13 library and 326 CLI
  tests passed.
- `cargo +1.89 test --locked --quiet`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff 1cc49ba5d6a5 untracked e69de29bb2d1

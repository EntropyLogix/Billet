# Handoff: B136, round 03

## Summary

The two fixes from round 02 are ready for audit. The contract did not
change.

## Changes

- D1: If no local commit matches an old close note, `contribute` checks
  the recorded commit and tries its code change on the current upstream
  base. It leaves out the commit only if the result has the same Git
  tree. A change that upstream later removed still stops `contribute`.
- D2: `contribute` checks the rebased issue commits and each `Renumber`
  commit in order. It checks older numbers against a chain of upstream
  bases and the last number against the tip's base. The push still uses
  a lease on the exact tip that passed these checks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: send the new close with the old code on upstream | `tests/cli.rs:25710` checks that `sync` leaves out the first close's code commit and that `contribute` updates the same PR with only the new code. The branch has both changes and upstream stays put. After an upstream revert, `contribute` refuses without moving either remote tip. |
| D2: accept successive pushes by `receive` | `tests/cli.rs:26011` checks candidates with zero, one, and two number changes. Two runs of `receive` each push a new tip after an upstream issue is added. An extra note in the first `Renumber` of two causes refusal before a PR edit or a push. The real tip updates the same PR without moving upstream. |
| Keep the lease and refuse other tips | `tests/cli.rs:25629` refuses an unknown tip. `tests/cli.rs:26168` stops if the tip moves during the gates and keeps the remote change. |
| Record both closes and keep code after a rename | `tests/cli.rs:25704` checks both exact close notes and both code commits in order. The PR has the first change in `moved.txt` and the second in `fix.txt`, and upstream stays put. |
| Make a new worktree after reopen | `tests/cli.rs:25754` checks that the new worktree starts at current main after the old worktree and branch were removed. A second `dev` keeps the new worktree. |
| Retry the close | `tests/cli.rs:25930` checks a retry after cleanup and a failed `blt close`. For both a code change and an empty change, the retry leaves exactly two close notes. |
| Fork guides | `CONTRIBUTING.md:44` and `loop/README.md:496` give sync, reopen, findings as notes, a new round, and contribute. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"`: passed on the final diff.
- `cargo test --locked --quiet --test cli loop_contribute`: 19 tests passed on the final diff.
- `cargo +1.89 test --locked --quiet`: 13 library and 327 CLI tests passed on the final diff.
- Before the last shell-only change, `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, and `cargo test --locked --quiet --lib --test cli` passed. No Rust files changed after those checks.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff d171f4de4138 untracked e69de29bb2d1

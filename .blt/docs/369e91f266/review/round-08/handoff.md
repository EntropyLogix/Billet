# Handoff: B136, round 08

## Summary

`contribute` finds the base of the first `receive` push even when
later commits add and delete the renamed file 256 times in total.

## Changes

- Try bases that rename an issue path before bases that only add or
  delete one. Keep the exact final base first.
- Keep the 256 replay attempts, the final log check, and the lease on
  the checked tip.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: find the earlier rename | `tests/cli.rs:26250-26251,26291-26407` runs two `receive` pushes, clears the first reflog entry, and adds 256 delete or add commits and one edit that restores the rewritten file. It checks that `contribute` replaces the branch, updates PR 7, keeps both edits, and does not move upstream. Before the fix the test stops at the search limit. |
| D1: keep all four histories and the proof | `tests/cli.rs:26232-26414` checks empty commits, edits to another file, edits to the renamed file, and adds and deletes of the renamed file. `loop/bin/loop:8071,8080-8108` keeps the exact final base first and the limit at 256. `loop/bin/loop:8031-8033,8196-8205,8316` keeps the final log check, refusal before push on a limit hit or a failed proof, and the lease on the checked tip. |
| Refuse a tip that cannot be proved | `tests/cli.rs:25629-25666,26011-26228,26418-26452` covers an unknown tip, extra Renumber notes and paths, a changed commit message on the right base and tree, and a tip that moves during the gates. These cases do not replace the tip or edit the PR. The restored valid tip is accepted. |
| Record and send the code from both closes | `tests/cli.rs:25704-25925` checks both notes and commits in order, no second copy of code on upstream, and refusal after an upstream revert. `tests/cli.rs:25930-26007` checks that a retry leaves exactly two notes. |
| Make a worktree after reopen | `tests/cli.rs:25745-25759` checks that `dev` makes a worktree at current main after the old one is gone and reuses the new worktree in the same round. `loop/README.md:395-405` describes this. |
| Give the fork rework steps | `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give the steps: sync, reopen, note the findings, do a new round, and send it again. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"` passed.
- `cargo fmt --all -- --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --offline --locked --quiet --test cli loop_contribute`: 23 passed.
- `cargo test --offline --locked --quiet --lib --test cli` and
  `cargo +1.89 test --offline --locked --quiet`: each passed 13 library and 331 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff 0f91daa72a1a untracked e69de29bb2d1

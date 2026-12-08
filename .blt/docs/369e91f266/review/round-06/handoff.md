# Handoff: B136, round 06

## Summary

`contribute` tries upstream bases that changed the issue's paths before
unrelated bases. It can prove two `receive` pushes even when 257 commits
change an unrelated file after the second code change.

## Changes

- Try the exact final base first. Use paths from both sets of issue
  commits to order the remaining bases; keep all the old candidates.
- If the search limit is reached, say so and push nothing. Keep the
  exact replay proof and the lease on the checked tip.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: find the rename base past unrelated changes | `tests/cli.rs:26186-26314` runs two real `receive` pushes in each case, expires the upstream reflog after the first, and adds 257 empty commits or 257 commits that change `owner-marker.txt`. Both cases update PR 7, keep both code edits, and leave upstream unchanged. The new case also checks the last value of `owner-marker.txt` on the PR branch. |
| D1: keep proof and lease; stop on unknown tips | `tests/cli.rs:25629`, `26011-26181`, and `26319` cover unknown tips, extra notes and paths, and a tip that moves during the gates. The replay still checks the exact final base at `loop/bin/loop:8030-8032`; the push uses the checked tip at `loop/bin/loop:8301`. |
| D1: a search limit is not a mismatch | `loop/bin/loop:8018-8038` returns and passes on status 3 if the search runs out of tries. `loop/bin/loop:8181-8189` stops with its own message before a push or PR edit. Checked by reading the code; the new message was not tested. |
| Record and send the code of both closes | `tests/cli.rs:25704-25925` checks both close notes and both code commits in order. It checks that code already on upstream is not sent again and that an upstream revert stops the send. `tests/cli.rs:25930-26007` checks a close retry keeps two notes. |
| Make a new worktree after reopen | `tests/cli.rs:25745-25759` checks that `dev` makes a worktree at current main after the old worktree and branch are gone, and uses it again on a repeat run. The mode guide is at `loop/README.md:395-405`. |
| Fork rework guides | `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give the steps: sync, reopen, note the findings, do a new round, and send it again. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"`: passed.
- `cargo fmt --all -- --check` and `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet --test cli loop_contribute`: 21 passed.
- `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet`: each passed 13 library and 329 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff e281a05f6154 untracked e69de29bb2d1

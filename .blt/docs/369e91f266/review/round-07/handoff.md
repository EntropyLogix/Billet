# Handoff: B136, round 07

## Summary

`contribute` can prove two `receive` pushes after 257 edits to the
renamed file. A new test checks that changing only the commit message
still stops the push.

## Changes

- Try bases that add or remove an issue path before bases that only
  edit it. Keep the exact final base first and keep the other bases.
- Keep the search limit, the final log check, and the lease on the
  checked tip.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: find the rename base | `tests/cli.rs:26232-26387` runs two `receive` pushes and drops the first reflog entry in each case. It checks 257 empty commits, edits to another file, and edits to the renamed file. The same PR is updated, both edits stay, and upstream does not move. The last case fails with the search limit message if the new sort order is removed. |
| D1: keep the proof and lease | `loop/bin/loop:8031-8033` compares on the exact final base. A limit hit stops before push or PR edit at `loop/bin/loop:8191-8199`. `loop/bin/loop:8311` uses the checked tip as the lease. The tests at `tests/cli.rs:25629`, `26011-26228`, and `26391-26425` check unknown tips, extra notes and paths, and a tip that moves during the gates. |
| D2: reject a changed message | `tests/cli.rs:26145-26190` changes only the last commit message of the tip that `receive` pushed without a renumber. It checks the same tree and parent, refusal, no ref move, and no PR edit. The restored tip updates PR 7 at `tests/cli.rs:26203-26225`. The test fails with status 0 instead of 2 if the final log check is removed. |
| Record and send code from both closes | `tests/cli.rs:25704-25925` checks both notes and both commits in order, no second copy of code on upstream, and refusal after an upstream revert. `tests/cli.rs:25930-26007` checks that retry leaves exactly two notes. |
| Make a worktree after reopen | `tests/cli.rs:25745-25759` checks that `dev` makes a worktree at current main after the old one is gone, and uses the new one on a repeat run. The mode guide is at `loop/README.md:395-405`. |
| Give the fork rework steps | `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give the steps: sync, reopen, note the findings, do a new round, and send it again. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"` passed.
- `cargo fmt --all -- --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --offline --locked --quiet --test cli loop_contribute`: 22 passed.
- `cargo test --offline --locked --quiet --lib --test cli` and
  `cargo +1.89 test --offline --locked --quiet`: each passed 13 library and 330 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff 0ccbbf160bbc untracked e69de29bb2d1

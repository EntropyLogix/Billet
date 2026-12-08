# Handoff: B136, round 05

## Summary

`contribute` proves the two `receive` rebases even when the reflog has
lost the rename base and many empty commits follow the rewrite.

## Changes

- Skip repeat trees from empty upstream commits with one parent. Try
  the exact final base first, and keep other bases, including merges.
  The proof limit and the lease on the checked remote tip do not change.
- Explain which handoffs set the worktree after a reopen.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: prove both `receive` pushes | `tests/cli.rs:26186-26289` runs two `receive` pushes, after a rename and after a rewrite. It expires the upstream reflog after the first sync and adds 257 empty commits after the rewrite. `contribute` updates PR 7, keeps the contributor and upstream edits, and does not move upstream. |
| D1: keep the final base, lease, and refusals | `loop/bin/loop:7997-8027` compares the replay only at the exact final base. `loop/bin/loop:8272` leases the checked tip. `tests/cli.rs:25629` refuses an unknown tip; `tests/cli.rs:26011-26181` accepts real tips with zero, one, or two number changes and refuses an extra note or path; `tests/cli.rs:26293` refuses a push when the branch moves during the gates. |
| D2: worktree mode guide | `loop/README.md:395-405` says that the first round after a reopen starts from the current branch in the main checkout, ignores handoffs from before the reopen, and still stops if the path or branch exists. |
| Record and send the code of both closes | `tests/cli.rs:25704-25925` checks both close notes and both code commits in order. It also checks that code already on upstream is not sent again, and that an upstream revert stops a later send. `tests/cli.rs:25930-26007` checks that a close retry keeps exactly two notes. |
| Make a new worktree after reopen | `tests/cli.rs:25745-25759` checks that `dev` makes a worktree at current main after the old worktree and branch are gone, and reuses the new worktree on a repeat run. |
| Fork rework guides | `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give the steps: sync, reopen, note the findings, do a new round, and send it again. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"`: passed.
- `cargo test --locked --quiet --test cli loop_contribute`: 20 passed.
- `cargo fmt --all -- --check` and
  `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet`: each passed 13 library and 328 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff 41b662270e87 untracked e69de29bb2d1

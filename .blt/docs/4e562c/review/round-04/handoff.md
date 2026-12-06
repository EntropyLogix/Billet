# Handoff: B95, round 04

## Summary

D1 of the decision is done: one new test in `tests/cli.rs`. No change to `loop/bin/loop`. All gates pass.

## Changes

- New test `loop_contribute_first_run_removes_the_new_branch_when_the_push_fails`, next to `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails`. Contribute runs for the first time (no local `contribute/KEY`). The owner makes a commit that is not upstream. A gate pushes that commit to `origin`'s `contribute/KEY`, so the push of the new branch is refused. Asserts: exit 2; `blt-loop: git push to origin failed:`; `origin`'s `contribute/KEY` is the owner commit only; no local `contribute/KEY` (`git rev-parse --verify` fails); no `.git/blt-loop-fork`; no `pr create` in the `gh` log.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `loop_contribute_first_run_removes_the_new_branch_when_the_push_fails` (asserts as in Changes). Mutant `loop/bin/loop:5407` `git -C "$MAIN" branch -D "$BR" >/dev/null 2>&1` -> `:`: with the full suite, only this test fails (287 passed, 1 failed). The original was put back (`diff`: same). |
| Gates | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked` 13 + 288 passed; `cargo +1.89 test --locked` 13 + 288 passed; `./target/debug/blt check`: `registry is clean` |

## Contract notes

- CA1: done, as in round 03 (`fork_lock`; test `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed`).
- CA2: done, as in round 03 (`CONTRIBUTING.md`, "With `blt-loop`").

## Checks run

- Gates as in the table. No code comments added.
- Mutant: run on `loop/bin/loop` only; the original was kept in the project's `tmp/`, put back, and `tmp/` removed.

## Disputed

- Items open from earlier rounds: no change, as the decisions say.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b95
Branch: b95-send-issues-from-a-fork-with-blt-loop-contribute-and-sync
Fingerprint: HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 76a602ed49f2 untracked e69de29bb2d1
Change: fc0c861bcb7a15ebfe72d98a0daf0dc4a90a8271

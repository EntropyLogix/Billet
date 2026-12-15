# Handoff: B156, round 02

## Summary

`close` refuses a handoff with `HEAD none`. `report` shows `commit: none` without using `none` as a Git revision. Round 02 adds both checks from the round 01 decision. The Rust code did not change in this round.

## Changes

- `src/loop/close.rs:422` refuses before using the handoff `HEAD` as a revision.
- `src/loop/report/proof.rs:363` returns no commits before using the handoff `HEAD` as a revision.
- `tests/cli.rs` checks the handoff bytes after `close` refuses and traces Git calls from `report` after the first commit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `close` in a repo with no commits | `tests/cli.rs:15740-15783` checks exit 2, empty stdout, and exact stderr. Stderr says the repo had no commit at handoff. `Next:` says to make the first commit and hand off again, or run `blt close ID --reason TEXT`. There is no Git error. |
| D1: `close` does not change the repo or handoff | `tests/cli.rs:15766-15791` checks that Git status and handoff bytes stay the same. In a test copy, appending one byte before the refusal failed the byte check. |
| D2: `report` never gives Git `none` as a revision | `tests/cli.rs:28034-28064` records an accepted handoff with `HEAD none` and a completed session, then makes the first commit. It checks exit 0, empty stderr, `commit: none`, and no Git `start` event with argument `none`. In a test copy, a guard that only skipped `none` before the first commit failed the trace check on `git merge-base none main`. |
| Other reads of the handoff `HEAD` | `rg -n 'recorded_fingerprint\|HEAD ' src/loop` and the callers show that `status` compares the fingerprint, and the closer uses the revision only after `close_checks`. |
| README gates | All passed. See Checks run. |

## Contract notes

None.

## Checks run

- `cargo test --quiet --locked --test cli head_none`: 2 passed.
- Same command in a test copy with both faults: exit 101, both tests failed at the checks in the table.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`: each had 574 passed, 1 ignored.
- `git diff --check HEAD`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b156
Branch: b156-refuse-close-when-the-handoff-has-head-none
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 32af8a71d5a1 untracked e69de29bb2d1
Change: ead168b1c89536bbe2478d1e4a554b75da6fadf6
Change base: ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a
Change tree: a8aaa4c1d7b87f70f1e441ba15be04e2fafb22ed

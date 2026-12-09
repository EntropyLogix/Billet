# Handoff: B136, round 09

## Summary

The worktree rules now say which handoff sets the place after a reopen.

## Changes

- In both modes, `dev` uses a handoff from the current run. A reopen starts
  a new run. Within one run, only a person can move the work by editing
  `Worktree:` and `Branch:` in the handoff.
- This round changed only `loop/README.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: one rule for worktree reuse | `loop/README.md:395-405,426-433` says that the first worktree round after reopen starts from the branch now checked out in the main checkout. Later rounds use a handoff from the same run. `tests/cli.rs:25745-25759` checks that `dev` makes a new worktree at that HEAD and does not make it again on retry. |
| Replace a tip pushed by `receive` | `tests/cli.rs:26011-26228` checks replacement with and without `Renumber`, an update to the same PR, and no change to upstream. `tests/cli.rs:26232-26414` checks two `receive` pushes and later upstream changes. |
| Stop for an unknown tip | `tests/cli.rs:25629-25666` checks refusal, an unchanged origin tip, and no PR edit. `tests/cli.rs:26418-26452` checks refusal if the tip moves during the gates. |
| Record and send the code from both closes | `tests/cli.rs:25704-25925` checks two notes and the commits in order. It also checks that code already upstream is not sent again and that `contribute` stops if upstream reverts it. `tests/cli.rs:25930-26007` checks that a close retry does not add another note. |
| Give the fork rework steps | `CONTRIBUTING.md:44-51` and `loop/README.md:498-505` list sync, reopen, notes, a new round, and contribute. |

## Contract notes

None.

## Checks run

- `git diff --check "$(git merge-base HEAD main)"` passed.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --offline --locked --quiet --lib --test cli` passed:
  13 library and 331 CLI tests.
- `cargo +1.89 test --offline --locked --quiet` passed:
  13 library and 331 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff e1ea1ff3ef9b untracked e69de29bb2d1
Change: eeac5e7160652421c2500c974df10b92468dd2dd

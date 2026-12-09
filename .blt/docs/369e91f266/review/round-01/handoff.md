# Handoff: B136, round 01

## Summary

A fork can send a closed issue again after `receive` asks for changes.
The person chose to start development without a design or architecture review.

## Changes

- `contribute` checks a new fork tip against a replay of its last push on
  upstream. It allows one extra commit that only gives the issue the number
  that `receive` would give it. The push uses a lease on the checked tip.
  This checks the commits, not who pushed them.
- Each close records its code. A retry of the same close does not add a
  second note. `contribute` reads all close notes from oldest to newest.
- After `reopen`, `dev` uses only handoffs from the new work. A new worktree
  starts from the current main.
- Both fork guides give the steps to send the issue again.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Replace a tip pushed by `receive` | `tests/cli.rs:25766` runs `receive` with a failed CI run after the push, with and without a new number. It checks that `contribute` replaces the tip, updates the same pull request, and leaves upstream unchanged. |
| Stop on an unknown or moved tip | `tests/cli.rs:25766` rejects a `Renumber` commit that also edits the issue notes. `tests/cli.rs:25625` rejects an unknown tip. `tests/cli.rs:25899` stops when the tip moves during the gates. |
| Record and send both closes | `tests/cli.rs:25677` checks the exact ordered notes after each close and the ordered code commits and file contents on the pushed branch. Round 02 has its code committed before handoff. |
| Do not repeat a note on retry | `tests/cli.rs:25541` fails `blt close` after the note, retries, and checks that only one note exists. |
| Make a new worktree after `reopen` | `tests/cli.rs:25677` checks that the closer removes the old worktree and branch, and that the next `dev` makes both from the current main. |
| Guide the contributor | The diff at `CONTRIBUTING.md:44` and `loop/README.md:496` shows sync, reopen, notes, a new round, and contribute. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --quiet --lib --test cli`: 13 library and 325 CLI tests passed.
- `cargo +1.89 test --locked --quiet`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff 0df67317102b untracked e69de29bb2d1

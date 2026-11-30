# Handoff: B32, round 04

## Summary

Round 04 fixes D1 and D2 of `.blt/docs/781d99/review/round-03/decision.md`.
The `Linked::Unlisted` hint now says to run `git worktree repair` in this
linked worktree, and a test follows the hint and shows that blt then reads
the main registry. No other code changed.

## Changes

- D1: `src/store.rs:327` now says: "main checkout {} does not list linked
  worktree {}; run `git worktree repair` in this linked worktree; {never}".
- D1: `tests/cli.rs` test `linked_worktree_refusals_do_not_use_branch_registry`
  checks the new place in the text (`tests/cli.rs:545`). Then it follows the
  hint: `git worktree repair` in the moved linked worktree `wt-moved`
  (`tests/cli.rs:552`), and checks that blt now reads the main registry.
  - Setup difference: the test earlier removed the main `.blt` and made it
    again as an empty directory. So after the repair, `blt ready` in
    `wt-moved` first fails with "partial .blt registry"
    (`tests/cli.rs:553-554`). This shows blt reads the main registry: the
    branch copy in `wt-moved` is a complete registry from the commit, so the
    partial one can only be the main one. Then the test runs
    `blt init --no-hooks` in the main checkout (`tests/cli.rs:555`), and
    `blt ready` in `wt-moved` exits 0 (`tests/cli.rs:556`). `blt check` in
    `wt-moved` prints "Registry: <main>/.blt (the main checkout's; this is a
    linked worktree)" and "registry is clean" (`tests/cli.rs:557-563`).
- D2: this handoff.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1.1 text names the linked worktree | `src/store.rs:327`; assertion `tests/cli.rs:545` (`error.contains("run \`git worktree repair\` in this linked worktree;")`) |
| D1.2 following the hint repairs the state | `tests/cli.rs:552` repair in `wt-moved`; `tests/cli.rs:556` `ok(&moved, &["ready"])` (exit 0); `tests/cli.rs:557-563` `blt check` names the main registry. `cargo test --locked --test cli linked_worktree_refusals_do_not_use_branch_registry`: 1 passed |
| D1.3 mutant: "repair\` in this linked worktree;" -> "repair\`;" | Run in a copy of the tree outside the shared files (under `tmp/`, removed after): `cargo test --locked --lib --test cli` exit 101; `linked_worktree_refusals_do_not_use_branch_registry ... FAILED`; cli: 73 passed, 1 failed |
| D1.3 mutant: "in this linked worktree;" -> "in the main checkout;" | Same copy: `cargo test --locked --lib --test cli` exit 101; `linked_worktree_refusals_do_not_use_branch_registry ... FAILED`; cli: 73 passed, 1 failed |
| D2 handoff | This file, with gates below and the fingerprint from `blt-crew fingerprint` |

## Checks run

All in `/config/workspace/Billet`, after the last edit:

- `cargo fmt --all -- --check`: exit 0.
- `cargo test --locked --lib --test cli`: exit 0; lib 11 passed, cli 74 passed.
- `cargo +1.89 test --locked`: exit 0; lib 11 passed, cli 74 passed, two empty targets 0 passed.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 71e2bda4534fe533e1ea5922847b4671a6e7c699 diff 8aff1a474ed5 untracked e69de29bb2d1

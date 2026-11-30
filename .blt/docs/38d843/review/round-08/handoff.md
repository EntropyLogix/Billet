# Handoff: B23, round 08

## Summary

Round 08 adds the test requested by D1 of the round-07 decision: a `.blt`
registry above the main checkout is never used from a linked worktree. No
product code changed; the new test passed against the existing code, and
the mutant that removes the `break` guard in `discover_linked` fails it.

## Changes

- D1: new CLI test `linked_worktree_never_uses_registry_above_main_checkout`
  in `tests/cli.rs` (lines 557-605, right after
  `linked_worktree_refusals_do_not_use_branch_registry`). Layout:
  `outer/.blt` holds a registry with one issue; `outer/main` is a Git main
  checkout whose committed registry is then deleted from the main checkout,
  so only the branch's copy remains in the linked worktree `wt` (created
  outside `outer`). `blt ready` and `blt add` run in `wt` must fail naming
  the main checkout's canonical path; `outer/.blt` and the whole worktree
  must stay byte-for-byte unchanged (`tree_bytes_b23`).
- `src/store.rs` unchanged in this round.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: refusal names the main checkout | `tests/cli.rs:590-595` (`ready`) and `tests/cli.rs:597-602` (`add`): stderr contains `no .blt registry in the main checkout {main_text};`, where `main_text` is `fs::canonicalize(&main)` (`tests/cli.rs:588`) |
| D1: outer registry unchanged | `tests/cli.rs:603`: `assert_eq!(tree_bytes_b23(&outer.join(".blt")), outer_before)` |
| D1: worktree and branch's copy unchanged | `tests/cli.rs:604`: `assert_eq!(tree_bytes_b23(&wt), wt_before)`; `tests/cli.rs:585` asserts the branch's copy `wt/.blt/open` exists |
| D1: test passes | `cargo test --test cli linked_worktree_never_uses_registry_above_main_checkout` in `/config/workspace/Billet-b23`: `test result: ok. 1 passed` |
| D1: mutant (whole `if dir == main \|\| dir.join(".git").exists() { break; }` block removed from `discover_linked`, `src/store.rs:356-358`) fails the test | `cargo test --test cli linked_worktree` with the mutant: `linked_worktree_never_uses_registry_above_main_checkout ... FAILED` with `["ready"] unexpectedly succeeded`; the other four `linked_worktree*` tests passed. `src/store.rs` restored afterwards (guard present again at `src/store.rs:356`) |

## Checks run

All in `/config/workspace/Billet-b23`, after the last edit (and after
`cargo fmt`, which reflowed two `format!` calls in the new test):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --all`: exit 0; unit tests `11 passed`, `src/main.rs` `0
  passed`, `tests/cli.rs` `54 passed`, doc tests `0 passed`; 65 tests in
  total, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b23
Branch: b23-worktree-registry
Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff fa2462cf18ca untracked e69de29bb2d1

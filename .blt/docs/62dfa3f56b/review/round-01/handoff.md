# Handoff: B159, round 01

## Summary

Implemented the navigator note lifecycle and views in the B159 worktree. The
implementation adds stable decision and thread numbers, close and reopen
states, replacement chains, history and search views, safe removal, moves,
renames, topic summaries, and persistent pause handling. Legacy 1.5.x notes
remain readable without a read-time rewrite.

## Changes

- Added the note model, legacy reader, state metadata, and shared open,
  history, index, and search views.
- Added close, reopen, remove, replace, move, rename, pause, and resume
  commands with target validation and `Next:` refusals.
- Extended journaled batches for removal and path changes.
- Updated navigator usage, role text, README, snapshots, and CLI coverage.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Close and reopen lifecycle | `loop_navigator_close_and_reopen_each_kind` passed in `cargo test --quiet`. |
| Stable decisions, replacement chains, history, and find | `loop_navigator_replaces_chains_and_find` passed in `cargo test --quiet`. |
| Remove output and child removal | `loop_navigator_remove_each_kind` passed in `cargo test --quiet`. |
| Git-free remove and linked checkout paths | `loop_navigator_remove_needs_no_git` and `loop_navigator_remove_from_a_linked_checkout` passed in `cargo test --quiet`. |
| Move and rename behavior | `loop_navigator_move_and_rename` passed in `cargo test --quiet`. |
| Persistent pause | `loop_navigator_pause_blocks_writes_across_sessions` passed in `cargo test --quiet`. |
| Legacy 1.5.x reads | `loop_navigator_reads_1_5_notes_without_a_write` passed in `cargo test --quiet`. |
| Number retention and interrupted recovery | `loop_navigator_numbers_are_not_reused` and `loop_navigator_recovers_interrupted_rename_and_remove` passed in `cargo test --quiet`. |
| Full test suite | `cargo test --quiet` passed: 499 passed, 1 ignored. |
| Formatting | `cargo fmt --all -- --check` passed. |
| Lint | `cargo clippy --all-targets -- -D warnings` passed. |

## Contract notes

All contract items are covered by the implementation and the B159 navigator
tests listed above. No unresolved contract note was present in the role
header.

## Checks run

- `git diff --check` passed.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
- `cargo test --quiet` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 871e7415567a untracked 08e4ad69f864

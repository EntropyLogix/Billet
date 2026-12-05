# Handoff: B93, round 01

## Summary

`tree_bytes` could panic when Git removed a file after `read_dir` returned it. The walk also included `.git`, whose temporary files are outside the Billet state being checked.

## Changes

- Skip `.git` directories while taking snapshots.
- Ignore `NotFound` from entry metadata and file reads.
- Add a deterministic regression test that removes a file between listing and reading.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Files that go away do not panic | `tests/cli.rs:2311` `tree_bytes_skips_file_removed_during_walk` passed. |
| `.git` is outside the snapshot | `tests/cli.rs:2288-2291` skips `.git` directories. |
| Remaining files are still checked | `tests/cli.rs:2323` asserts the file that remains is present. |

## Contract notes

- B93 done. The cause was a race in the test helper while reading Git-managed temporary files. The helper now skips `.git` and treats a file that disappears as absent.

## Checks run

- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets --all-features -q` — 205 passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /Users/adam/Source/Billet-b93
Branch: b93-make-tree-bytes-in-the-tests-stable-against-files-that-go-away
Fingerprint: HEAD febae5f58b36c17da9618681bd670671baace2d0 diff 66d2da5d0037 untracked e69de29bb2d1

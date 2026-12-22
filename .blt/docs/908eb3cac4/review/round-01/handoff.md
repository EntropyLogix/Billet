# Handoff: B261, round 01

## Summary

`navigate shared DIR` now picks a new loop file lock if notes recovery removes the old lock directory.

## Changes

- After notes recovery, `src/loop/navigate.rs:1685` checks whether the loop file lock is still in the right directory. If not, it drops both locks and retries from `load_nav`. This reads `loop.json` again and takes the loop file lock before the notes lock.
- Added a Linux GNU test that kills `shared DIR` at `index.md` with no config directory at the start. It checks both journals before the retry and adds nothing to the config directory.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Retry exits 0 and saves `shared`. | `tests/cli.rs:79636-79646` checks exit 0 and the exact path in `loop.json` for this project. |
| Retry creates the notes and leaves no journal. | `tests/cli.rs:79638-79649` checks `topics`, `open.md`, `index.md`, and no journal in the parent, config, notes, or loop file directory. |
| The test fails without the fix. | `cargo test --locked --quiet --test cli loop_navigator_shared_recovers_after_kill_with_empty_config_parent -- --exact` failed at `tests/cli.rs:79637` before the fix: retry returned 2, not 0, with `cannot write .../fresh-config/.blt-nav-loop-04c81e34e6c8cd39.tmp.new: No such file or directory (os error 2).` The test passed in both full runs with the fix. |
| Related cases where recovery keeps a directory. | `tests/cli.rs:79654` passed in both full runs. It covers a config directory with `loop.json` from another project, a config directory with a plain file, and a notes parent outside the config directory with a plain file. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed. Each run had 946 CLI tests pass and 1 ignored. Other suites passed.
- `git diff --check` passed. The worktree has only the two changed files and no untracked files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b261
Branch: b261-refresh-loop-file-lock-after-notes-recovery-deletes-fresh-config-dir
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 31fa15e5f7c4 untracked e69de29bb2d1

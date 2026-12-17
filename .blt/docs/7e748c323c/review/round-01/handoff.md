# Handoff: B167, round 01

## Summary

The archive commit now gets the worktree config with Git commands and passes those settings to its Git commands. It no longer copies `config.worktree` from the Git directory. A linked worktree archive commit uses its own config.

## Changes

- `src/loop/archive.rs:1204`: `worktree_config_args` checks `extensions.worktreeConfig` with `git config --bool --get`, lists the worktree entries with `git config --worktree --includes -z --get-regexp '^'`, skips include directives, and builds `-c` arguments for values and valueless keys.
- `src/loop/archive.rs:1269`: `candidate` passes the worktree config arguments to every temporary Git command and to `git commit`. `commit_apply` no longer copies `git_dir/config.worktree` into the temporary Git directory.
- `tests/cli.rs:24251`: new test `loop_archive_commit_uses_linked_worktree_config`. It makes a linked worktree with `extensions.worktreeConfig=true`, its own `user.name`, `user.email` and `core.hooksPath`, and archives a closed issue through `BLT_DIR` in that linked worktree.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Use Git commands for this config | `src/loop/archive.rs:1204` reads worktree config through `git config`. The diff removes `fs::copy(git_dir.join("config.worktree"), ...)` from `commit_apply`. |
| Keep the same worktree settings | `tests/cli.rs:24251` sets the linked worktree's own `user.name`, `user.email` and `core.hooksPath`. The archive commit has author and committer `Linked Author <linked@example.invalid>`, and the pre-commit hook from that worktree config writes the marker file. `tests/cli.rs:24206` also passes with the main worktree hook config. |
| Keep the same archive result | `tests/cli.rs:24251` checks the commit subject `Archive issue documents`, the parent is the old head, the tree holds only `.blt/docs/KEY/summary.md`, the summary blob equals the summary file, and main HEAD and main documents stay unchanged. The full test suite passes. |
| Test an archive commit from a linked worktree with its own config | `tests/cli.rs:24251`: `cargo test --locked --quiet --test cli loop_archive_commit_uses_linked_worktree_config -- --exact` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 730 passed, 1 ignored on Rust 1.100.0, Linux, Git 2.43.0.
- `cargo +1.89 test --locked --quiet`: exit 0; 730 passed, 1 ignored on Rust 1.89.0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b167
Branch: b167-use-git-commands-for-archive-worktree-config
Fingerprint: HEAD b0fdab17a55134883943cb4a8f9f8e8cba02e23b diff 221556f4d623 untracked e69de29bb2d1
Change: ab5c62d970088124153d2cd4f306b51c23fa20c7
Change base: b0fdab17a55134883943cb4a8f9f8e8cba02e23b
Change tree: a85d305b686f95b29144adf87c7a4fcb462836ad

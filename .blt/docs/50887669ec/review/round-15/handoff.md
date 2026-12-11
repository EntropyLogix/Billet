# Handoff: B129, round 15

## Summary

Stage 3 rework only. D1 and D2 pass on Linux. The Windows build
passes Clippy. Stage 4 did not start.

## Changes

- `src/loop/navigate/batch.rs` uses a lock in a private temp directory
  instead of HOME. Each write has its own journal. A call recovers only
  journals that touch its notes or loop file. A failed recovery names
  the path, the journal and the system error.
- `src/loop/navigate.rs` recovers the loop file before reading it and
  recovers the chosen notes before using them.
- The golden snapshot ignores only the empty lock directory. It still
  sees files left in the lock directory and other temp files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: missing and read-only HOME | Recorded `navigate/unix-home-not-writable`: both `topic` calls exit 0, print `Topic ... added`, and write the same index and topic bytes as `v1.5.0`. The case uses HOME mode `0555` for the second topic. |
| D1: overlapping calls | `tests/cli.rs:37146` and `:37200`: at a paused rename, other calls wait. Both topic rows or both project settings stay, with no journals left. The overlap test fails with the lock removed. |
| D1: stopped write and undo | `tests/cli.rs:37255`: stop at the index rename; the old notes return and the retry works. The test fails without rollback. `tests/cli.rs:37395`: late write failure names the index and keeps old bytes, mode and inode. |
| D2: failed undo and other notes | `tests/cli.rs:37286`: stop at the index rename and set `topics/` to `0555`. The first project exits 2 and names `topics/new.md` and the journal. A second project with a separate notes folder under the first still makes its notes. After mode restore, the first sees the old notes and can retry. The test fails if recovery acts on every journal. |
| D2: shared loop file | `tests/cli.rs:37350`: stop `place` at the loop file rename. Another project's `place` restores the old setting before adding its own. The first project's new notes and journal are gone. |
| Stage 3: replay and file checks | `tests/loop_golden.rs:1191`: an empty lock directory is hidden, but a journal left in it and other temp files are visible. The full Linux suite passes the shell and Rust replay and all CLI tests. Prior stage 3 cases and shim changes stay in place. |

## Contract notes

- No new written goldens. The Linux recorder used tag `v1.5.0` for the
  new HOME case. No old `expected.json` changed.
- The lock and journal cover the same real temp directory and user
  on Unix, and the same real temp directory and logon session on
  Windows. Other temp directories, other tools and loss of the
  journal (for example, temp cleanup or power loss) are not covered.
- No release build or install in this round. No macOS or Windows
  runtime check: night mode leaves CI for later.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked -q`: pass, including 435 CLI tests and 68 golden cases.
- `cargo +1.89 test --locked -q`: pass.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `git diff --check HEAD`: pass. No push or CI run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 975fc7341d53ccd5bd31b3aad537f54fc541306f diff 2bd4d218f39d untracked 1e93cb121d4f

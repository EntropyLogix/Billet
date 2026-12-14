# Handoff: B162, round 03

## Summary

All four README gates pass on Linux and on native Windows. This includes the Rust 1.89 test run required by D1.

## Changes

No code changes. The worktree fingerprint matches round 02. With Adam's approval, the test files went to a new test directory on `billet-win`, without `.git` or `.blt` data.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| New rule and Done when 1 | `tests/cli.rs:396-474` commits a file with NUL and CR LF in `.blt/docs/` after `blt init`. The test checks the Git blob and the checked-out file byte for byte. It checks that a CR LF text file comes back with LF. It passed in both Linux test runs. |
| `blt init` and Done when 2 | `tests/cli.rs:223-377` checks the new rule, exact replacement of the old line, and that other lines stay in place. `src/store.rs:1246` also tests LF, CR LF, and no final line end. Both tests passed. |
| `blt check` and Done when 2 | `tests/cli.rs:223-377` checks that the old line is reported with a `blt init` hint and that the new line passes. The test passed. |
| Help, `SPEC.md`, and `README.md` | `tests/cli.rs:380-392` checks that all three name `* text=auto eol=lf`. The test passed. |
| Done when 3 (Linux) | All four README gates passed in this worktree. |
| Done when 3 (Windows) and round 02 D1 | All four README gates passed on `billet-win`, `x86_64-pc-windows-msvc`, with Rust 1.100.1 (default) and Rust 1.89.0. Each full test run passed 154 tests. The focused Rust 1.89 run also passed both CLI tests for the rule, including the binary Git round trip. |
| Windows test copy | The archive of worktree files matched SHA-256 `84fd4bf41cbf1bd2550a259c358747e9d598e307cb661c05e643ea2ef21278f2` on both hosts. The first runs lacked `.github/workflows/release.yml` and `packaging/notes/v1.5.1.md`. Both files matched local checksums after transfer. Both full test runs then passed with no code changes. |

## Contract notes

None.

## Checks run

- Linux and Windows: `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -- -D warnings` exited 0.
- Linux: `cargo test --locked -q` and `cargo +1.89 test --locked -q` each exited 0: 571 passed, 1 ignored.
- Windows: `cargo test --locked -q` and `cargo +1.89 test --locked -q` each exited 0: 154 passed, 0 ignored.
- Windows: `cargo +1.89 test --locked --test cli gitattributes -- --nocapture` exited 0: 2 passed.
- Linux: `git diff --check` exited 0. Tests did not change the worktree.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b162
Branch: b162-keep-binary-files-in-blt-from-line-end-changes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 4fa97f307e98 untracked e69de29bb2d1

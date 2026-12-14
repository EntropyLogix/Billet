# Handoff: B162, round 04

## Summary

D1 and D2 are done. The README gates pass on Linux and on native Windows.

## Changes

- Use the new rule in the tracked `.blt/.gitattributes`.
- Replace each exact old rule in place, even if the new rule is already there. Keep other lines and their line ends.
- Update `SPEC.md` and test Git with `*.jpg text` between the two rules.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `cargo run --locked --quiet -- check` exited 0 and printed `registry is clean` in a fresh local clone with the full candidate diff applied. No `blt init` ran there. |
| D2 | `tests/cli.rs:442-473` checks the old rule report, both new rules in place with `*.jpg text` still between them, and both the Git blob and checked-out JPG against the original bytes. It passed on Linux. |
| New rule and Done when 1 | `tests/cli.rs:376-440` checks the blob and checkout of a JPG with NUL and CR LF bytes after a new `blt init`. It checks that text comes back with LF. It passed on Linux. |
| `blt init`, `blt check`, and Done when 2 | `tests/cli.rs:223-359` checks the new rule, the old rule with a `blt init` hint, repair, and a second `init` that makes no change. `src/store.rs:1237-1311` checks exact matches and keeps LF, CR LF, or no final line end. Both passed on Linux. |
| Help, `SPEC.md`, and `README.md` | `tests/cli.rs:363-372` checks that all three name `* text=auto eol=lf`. The test passed on Linux. `SPEC.md:647-653` also describes repair when both rules are present. |
| Done when 3 (Linux) | All four README gates passed. |
| Done when 3 (Windows) | All four README gates passed on `billet-win` (`x86_64-pc-windows-msvc`) with default Rust 1.100.1 and the Rust 1.89.0 test run. Each full test run passed 154 tests. |
| Windows test copy | Adam approved the transfer. The archive had the test files, with no `.git` or `.blt` paths. SHA-256 matched on both hosts: `62b145328a264c866d6bc5fe64e59c9a50fad1884b6c3db65f81a6485dc157cd`. |

## Contract notes

None.

## Checks run

- Linux and Windows: `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -q -- -D warnings` exited 0.
- Linux: `cargo test --locked -q` and `cargo +1.89 test --locked -q` each exited 0: 571 passed, 1 ignored.
- Windows: `cargo test --locked -q` and `cargo +1.89 test --locked -q` each exited 0: 154 passed, 0 ignored.
- Linux: `git diff --check` exited 0. The worktree did not change during Windows tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b162
Branch: b162-keep-binary-files-in-blt-from-line-end-changes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 3c96c1558b64 untracked e69de29bb2d1

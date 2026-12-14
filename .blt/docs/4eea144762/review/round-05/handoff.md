# Handoff: B162, round 05

## Summary

Repair and check `.blt/.gitattributes` even when it has bytes outside UTF-8. All four README gates pass on Linux and native Windows.

## Changes

- Read `.blt/.gitattributes` as bytes in `blt init` and `blt check`.
- Match the exact old line and keep all other bytes, including line ends.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 04 D1 | `tests/cli.rs:376-397` writes `b"# caf\xe9\n* text eol=lf\n*.png -text\n"`. Before repair, `check` exits 1 and names the old rule with the `blt init` hint. After `init`, the full file matches `b"# caf\xe9\n* text=auto eol=lf\n*.png -text\n"` and `check` exits 0. The test failed on the old code at the report assertion. It passes with the fix on Linux and Windows. |
| Round 04 D2: native Windows | All four README gates exited 0 on `billet-win`. The file manifest matches the worktree and the Windows copy. See `Checks run` for the toolchains, paths, and hashes. |
| Fresh registry check | In a fresh local clone of the worktree's HEAD with the full candidate diff applied, `cargo run --locked --quiet -- check` printed `registry is clean` and exited 0. No `blt init` ran there. |
| Binary round trip and LF for text | `tests/cli.rs:400-464` checks a JPG with CR LF and NUL bytes against the Git blob and checkout after `blt init`. It checks LF in a text file after checkout with `core.autocrlf=true`. |
| Init, repair, and check | `tests/cli.rs:223-359` checks the new rule, the repair hint for an old rule, in-place repair, and a second `init` that makes no change. `src/store.rs:1236-1312` checks exact line matches, repeated rules, and LF, CR LF, or no final line end. |
| Old and new rules in the same file | `tests/cli.rs:466-497` checks two new rules in place with `*.jpg text` still between them. The JPG matches the blob and checkout. |
| Help and docs | `tests/cli.rs:361-372` checks that `blt help init`, `SPEC.md`, and `README.md` name `* text=auto eol=lf`. |
| Linux gates | All four README gates exited 0. See `Checks run`. |

## Contract notes

None.

## Checks run

- Linux: `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -q -- -D warnings` exited 0.
- Linux: `cargo test --locked -q` (Rust 1.100.0) and `cargo +1.89 test --locked -q` (Rust 1.89.0) each exited 0: 572 passed, 1 ignored.
- Linux: `git diff --check` exited 0.
- Windows (`billet-win`, `x86_64-pc-windows-msvc`): rustc 1.100.1 (`20ddd0171`) and rustc 1.89.0 (`29483883e`); Cargo 1.100.1 and 1.89.0; Git 2.56.1.windows.2.
- Windows: `cargo fmt --all -- --check` exited 0 (`fmt.log`). `cargo clippy --locked --all-targets -- -D warnings` exited 0 (`clippy.log`).
- Windows: `cargo test --locked` (`test.log`) and `cargo +1.89 test --locked` (`test-1.89.log`) each exited 0: 155 passed, 0 ignored.
- Proof on `billet-win`: `C:/Users/Adam/tmp/billet-b162-r05-final-20261214T162457Z-1725d391/`. Local copy: `/config/workspace/Billet-b162/tmp/b162-r05-final-20261214T162457Z-1725d391/`. Both hold `source.tar`, `source.sha256`, `results.log`, the four gate logs, and `proof.sha256`. The first copy lacked two files that the release tests need. The final copy includes them; no code changed between runs.
- SHA-256 of `source.tar`: `6868eb694b30729a1406436bbd87af93855399e7981f954ac65d8e81a2b42ab3`.
- SHA-256 of `source.sha256`: `1f3fc774c689efae0847be93783e3f0f738b738bcbdbb09ad5c0c6a485a48dfe`.
- SHA-256 of `results.log`: `9891368f9fbe79bb90a50141a732f911582068338c068e6780803ffb73b2b5f0`.
- SHA-256 of `proof.sha256`: `791b653b054865e37c2670ef06c00db6a368cb6d9d62b86514cc5548b144a189`.
- To verify the archive and logs, run `sha256sum -c proof.sha256` in either proof directory. It passed locally. To match the 172 tested files with the worktree, run `sha256sum -c tmp/b162-r05-final-20261214T162457Z-1725d391/source.sha256` from the worktree root. It passed locally; `sha256sum -c ../source.sha256` also passed in the Windows `source/` directory before and after the gates. Adam approved the copy. It has no `.git` or `.blt` files; the fresh registry check ran on Linux.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b162
Branch: b162-keep-binary-files-in-blt-from-line-end-changes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 2c3a803cfed0 untracked e69de29bb2d1

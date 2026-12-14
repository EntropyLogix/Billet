# Handoff: B162, round 06

## Summary

The README now says which rule `blt check` reports as missing and which rule it reports as old. No code, tests, or contract changed in this round.

## Changes

- `README.md:434-437` names the missing `* text=auto eol=lf` rule and the old `* text eol=lf` rule. It keeps the `blt init` repair, LF for text, and no line end changes for binary files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 05 D1 | `README.md:434-437` matches `src/check.rs:755-772`. `tests/cli.rs:223-231` checks that a fresh file has only the new rule and `check` exits 0. `tests/cli.rs:345-359` checks that a file with neither rule fails `check`, reports the new rule as missing, gives the `blt init` hint, and passes after repair. This test case passed in both Linux suites. |
| Done when 1: binary file and LF for text | `tests/cli.rs:434-464` runs `init`, commits a JPG with CR LF and NUL bytes, and checks the Git blob and checkout against the original bytes. It also checks LF in the text checkout with `core.autocrlf=true`. |
| Done when 2: old and new rules | `tests/cli.rs:321-343` checks the old-rule report and `blt init` hint, exact replacement between two other lines, a clean check, and no change on a second `init`. `tests/cli.rs:376-397` checks that repair keeps non-UTF-8 bytes. `tests/cli.rs:466-497` checks in-place repair and the binary round trip when both rules were present. `src/store.rs:1237-1312` checks exact matches, repeated rules, and LF, CR LF, and no final line end. |
| Help and docs | `tests/cli.rs:361-372` checks that `blt help init`, `SPEC.md`, and `README.md` name `* text=auto eol=lf`. |
| Done when 3: Linux | All four README gates passed on this worktree. |
| Done when 3: Windows | All four README gates passed on native Windows in round 05. I checked the saved proof and matched 171 of 172 tested files byte for byte with this worktree. The only difference in the tested files is the README text for D1. I did not rerun the Windows gates on the new README. |

## Contract notes

None.

## Checks run

- Linux: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -q -- -D warnings`, and `git diff --check` exited 0.
- Linux: `cargo test --locked -q` and `cargo +1.89 test --locked -q` each exited 0 with 572 passed and 1 ignored.
- Windows proof from round 05: in `tmp/b162-r05-final-20261214T162457Z-1725d391/`, `sha256sum -c --quiet proof.sha256` exited 0. `results.log` records exit 0 for all four gates on `x86_64-pc-windows-msvc`; the test logs show 155 passed on each of Rust 1.100.1 and 1.89.0. All entries in `source.sha256` except `README.md` match the worktree. A diff against the README in `source.tar` shows only D1.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b162
Branch: b162-keep-binary-files-in-blt-from-line-end-changes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff cdd555f62b48 untracked e69de29bb2d1
Change: 884735f26d50d0e6afb193bd45d6449662ed34df
Change base: ca248cf8ca0a6019b5754e08d66aa1587e8d72da
Change tree: 1863f7a91757e714d736c7f43555d8bc6808952e

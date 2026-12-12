# Handoff: B129, round 31

## Summary

Stage 8 fixes D1 from round 30. Stage 9 did not start.

## Changes

- Show Git stderr during registry lookup and the closer's branch check,
  as in 1.5.0. Keep the lookup of the Git top folder quiet.
- In `close ID...`, find the registry once and use it for the other IDs.
  This keeps the Git error from printing again for each ID.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: empty current branch ref | `tests/cli.rs:22982` checks `status`, `archive`, `close` with one and two IDs, `audit` on a closed issue and on an issue in review, and `dev`. Exit code, stdout and stderr match for the shell, hand-off and direct binary. The Git error appears once in each case. |
| D1: empty worktree branch ref | `tests/cli.rs:23026` runs `close` from the main checkout. All three modes print the Git error once, then the refusal for the branch named in the handoff, and exit 2. |
| D1: detached HEAD and no commit | `tests/cli.rs:23013` checks that `status` works without stderr in all three modes. |
| D1: registry calls | `tests/cli.rs:23072` checks exact stderr for `--git-dir`, `--git-common-dir` and `worktree list` and no stderr from `--show-toplevel`. |
| D1: no repeated error | `tests/cli.rs:23047` runs `close` from a linked worktree with an empty branch ref. It reaches the second issue and prints the Git error once in each mode. No hand-off case needs a duplicate-line exception. |
| D1: mutants | In a scratch copy, hiding the error from `locate` fails `loop_git_registry_empty_ref`; hiding it from the closer fails `loop_git_closer_empty_worktree_ref`; finding the registry again for the second ID fails `loop_git_registry_multi_close_locates_once` with two copies of the Git line. |
| Round 29 D1: CI | Not verified on macOS or Windows. The decision of round 30 leaves this proof open for the next CI run. |

## Contract notes

None in the role header. No contract change.

## Checks run

- `cargo test --locked -q --test cli loop_git_`: 5 passed.
- `git diff --check`, `cargo fmt --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and Clippy with `--target x86_64-pc-windows-msvc`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: 23 library, 462 CLI and 26 golden harness tests passed in each run.
- No push, CI run or install from the branch.

## Disputed

None. The rejected points of round 30 were not changed.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 27af55f8fe197d7ac7e20eb554ab59f7ec3e4e71 diff e5ec34cd1c05 untracked 6b3164f8f928

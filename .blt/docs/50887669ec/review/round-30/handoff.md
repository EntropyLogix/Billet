# Handoff: B129, round 30

## Summary

Stage 8 fixes D1-D4 from round 29. Stage 9 did not start.

## Changes

- For the affected `close` calls, remove only the Git rebase progress
  and the known Git advice and subject format differences from stderr in
  the test. Keep commit names and all blt-loop output. The `close/forms`
  recipe uses a bad gitfile instead of a gitfile with a missing target.
  A normalize error shows the exit code and original stdout and stderr.
- Ignore a `git show` line with no final line break, as 1.5.0 does on
  Linux. Add a recorded case for `archive --finish` and `close`.
- Add tests for the eight archive behavior points from D3.
- Show Git tree errors in archive checks, including in `status`. If the
  Git common directory check fails, `close` prints `archive commit failed`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Git text | Recorded `close/{branch-gates,conflict,forms}` from `v1.5.0`. The rebase cases keep the conflict and success text other than the named Git differences. The forms case keeps the registry refusal with `invalid gitfile format`. Linux shell and hand-off pass. |
| D1: normalize error | `tests/loop_golden.rs:967` checks the error, exit code and both original streams. The test at `:1003` checks that rebase cleanup keeps the commit name and the `blt-loop:` and `Next:` lines. |
| D1: Windows | Windows Clippy passed. The Windows runtime cause is not known. The next CI log must show the exit code and streams if an anchor still fails; the navigator's run must prove the fix on all three systems. |
| D2 | `tests/golden/loop/archive/no-summary-final-lf/expected.json`, recorded from `v1.5.0`: finish refuses (2), finish with a final line break works (0), then close with the line break removed refuses (2). Both refusals name the saved bytes of `old.md`. Linux shell and hand-off pass. macOS `sed` adds the final line break (Git `eafff6e41e`); G4 skips only the macOS shell for this case. |
| D3, A14 | `tests/cli.rs:22674`: skip the issue file check after the hook; the test sees exit 0 instead of 2. |
| D3, A15 | `tests/cli.rs:22703`: skip the staged document check; the test sees exit 0 instead of 2. |
| D3, A17 | `tests/cli.rs:22703`: skip the index flag check; the test sees exit 0 instead of 2. |
| D3, A21 | `tests/cli.rs:22727`: omit the deleted open issue file from the commit paths; the commit is missing the expected deletion. |
| D3, A24 | `tests/cli.rs:22751`: omit the old commit from `update-ref`; the test sees exit 0 instead of 2. |
| D3, A27 | `tests/cli.rs:22333`: skip the audit ID check for repeats; `Issues:` has `B1 B2 B1` instead of `B1 B2`. |
| D3, A36 | `tests/cli.rs:22785`: use `100644` for an executable document; `archive` refuses the saved `100755` file. |
| D3, A38 | `tests/cli.rs:22804`: ignore the reset error; the test sees exit 0 instead of 2. |
| D4 | `tests/cli.rs:22849`: with a missing tree object, the shell and hand-off match in exit code, stdout and stderr for `archive`, `archive --finish`, `close` and `status`. Each has a Git error with the missing tree ID. The test at `:22826` checks the common directory error and the `close` refusal. |

## Contract notes

None in the role header. No contract change. The stage 14 install and
release checks stay in stage 14.

## Checks run

- `cargo fmt --check`, `cargo clippy --locked -q --all-targets -- -D warnings`,
  and Clippy with `--target x86_64-pc-windows-msvc`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: passed,
  457 CLI tests and 26 golden harness tests each.
- `git diff --check`: passed. Each D3 mutant failed its named test in a
  scratch copy. No push, CI run or install from the branch.

## Disputed

None. The rejected points of round 29 were not changed.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 27af55f8fe197d7ac7e20eb554ab59f7ec3e4e71 diff c59aec8b8a2e untracked 6b3164f8f928

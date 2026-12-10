# Handoff: B129, round 06

## Summary

Fix D1-D4 of round 05 in stage 1. No new stage, contract change or golden file change.

## Changes

- Set `blt` as the Cargo default. Keep the CI command.
- Run a bare `BLT_LOOP_RUST` name from the current folder, not from `PATH`.
- Check Unix execute permission for the caller. Linux and macOS use `faccessat` with `AT_EACCESS`; Windows stays as it was.
- Use the Unix default search path when `PATH` is unset. Linux and macOS read the POSIX `_CS_PATH`; a set `PATH` is kept, even when empty.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `Cargo.toml:3` selects `blt`; `cargo run --locked --quiet -- check` exited 0 with `registry is clean`. The CI step did not change. |
| D2 | `tests/loop_golden.rs:955-980` checks the exact output and exit 37 of the local file, both with no match on `PATH` and with a different file of the same name there. The stub accepts only the original arguments. Before the fix the first call exited 127. The test at line 926 still checks that an unported command stays in the shell. |
| D3 | `tests/loop_golden.rs:809-866` checks the full warning for modes `0750`, `0644` and `0650`, and the `SOURCE` form. At `0650`, `test -x` was false for the owner on Linux. Before the fix, the check at line 839 failed because Rust left out `sh `. It now passes. |
| D4 | `tests/loop_golden.rs:985-1023` checks exit code, stdout and stderr of the shell and Rust. On Linux, both now print the fingerprint with `PATH` unset and refuse with `PATH` set to a missing folder. Before the fix, Rust exited 2 in the unset case. |
| Stage 1 | Both full suites passed all 430 CLI tests and all 18 golden harness tests. The only `written` golden is still `fingerprint/unix-top-path-line-break`: 1.5.0 loses the end line break and refuses; E4 allows the Rust result. The test copy step did not change; the 40-run copy check is from round 05. |

## Contract notes

- B153: done in stage 1. `renamed/unix-path-line-break` and `loop_renamed_command_next_quotes_script_and_args` passed on Linux.
- B105 and B138: not done. Stage 2 adds the role check; stage 13 shares it with `session start`.
- B115: not done. Stage 3 covers navigator writes, errors and cleanup.
- B147: not done. Stage 2 covers registry lookup with an end line break in the folder name. Stage 1 covers only `fingerprint`.

## Checks run

- The three new or changed regression tests failed at their assertions on the old code. All three passed after the fixes.
- Passed: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo run --locked --quiet -- check`, and `git diff --check`. Each full suite passed 462 tests.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` passed. macOS and Windows runtime, other Unix systems, and final CI were not verified. Stages 2-14 and final install are not part of this round. Nothing was installed from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 4ab11c796a9a untracked 2da07917b473

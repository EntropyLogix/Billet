# Handoff: B129, round 04

## Summary

Fix D1-D4 of stage 1 with tests only. No new stage and no change to the Rust or shell behavior.

## Changes

- Run the Rust binary directly on Unix to check the reinstall warning forms, when the warning stays quiet, and the real path in `Next:` when run through a link.
- Add the `written` golden `fingerprint/unix-top-path-line-break`. In 1.5.0, the shell drops the last line break and `cd` fails. The contract allows the Rust result under E4: print the fingerprint of the real folder.
- Run the CLI usage test with the shell-to-Rust handoff on.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/loop_golden.rs:804` checks exact `stderr` for an executable installer under `HOME`, the same installer without execute permission, and a `SOURCE` path outside `HOME` with a quote. In a copy, M1 lost `sh `, M2 lost `~/`, and M4 printed the default installer instead of `SOURCE`. Each failed the test. |
| D2 | `tests/loop_golden.rs:854` checks empty `stderr` for a failed `blt --version` and for `BLT_LOOP_INTERNAL=1`. It also checks that only the first call ran `blt`. M3 and M12 each gave a warning where the test expected none. `tests/loop_golden.rs:879` checks the exact `Next:` path. M13, changed to use the invoked path, printed the link and failed the test. Removing only `fs::canonicalize` did not fail on Linux: `current_exe` already gives the real path there. That deletion was not tested on macOS. |
| D3 | `tests/golden/loop/fingerprint/unix-top-path-line-break/expected.json:1` checks exit 0, the named `HEAD`, both hashes as printed, empty `stderr`, and no file changes. The Rust run passed on Linux. A mutant that removes all end line breaks from the top path gave no fingerprint and failed only this case. |
| D4 | `tests/cli.rs:19743` calls `loop_command_at`, which sets `BLT_LOOP_RUST`. The test passed. Removing the `report ID` form from Rust usage failed the check against the skill's list. |
| Stage 1 and other contract points | The round 03 handoff gives the stage 1 evidence; all goldens and CLI tests passed again. Stages 2-14, the final release layout, and the final CI runs are not verified in this round. |

## Contract notes

- B153: done in stage 1. `renamed/unix-path-line-break` and `loop_renamed_command_next_quotes_script_and_args` passed on Linux. macOS runtime not verified here.
- B105 and B138: not done. The role check starts in stage 2 and is shared with `session start` in stage 13.
- B115: not done. Stage 3 covers the navigator writes, errors, and cleanup.
- B147: not done. Stage 2 covers registry lookup in a working folder with an end line break. D3 covers only `fingerprint`.

## Checks run

- Passed on Linux: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, and `git diff --check`. Each full test run passed all 430 CLI tests and all 16 golden harness tests.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` passed. No macOS or Windows runtime was available.
- Mutants ran in a separate copy. `git status --short` after the probes showed no probe files or mutant edits. Nothing was installed from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff c87091311ad1 untracked ba3f16887ccc

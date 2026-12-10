# Handoff: B129, round 05

## Summary

Fix D1 of round 04 only. No new stage, product change, or golden change.

## Changes

- Copy the Rust entry in the native test stub and wait for it to exit before running the entry. Other test threads can no longer pass on an open write handle to that file. The copy still works across file systems.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: no `Text file busy` | `tests/loop_golden.rs:348` uses `copy_executable` for all Rust entries. `tests/loop_golden/stubs.rs:30` waits for the stub; `tests/loop_golden/stub.rs:82` copies the file and exits. The full golden test target passed 40 of 40 runs on Linux. |
| Round 03 D1: reinstall forms | `tests/loop_golden.rs:809` still checks the exact warning. In a separate copy, M1 lost `sh `, M2 lost `~/`, and M4 ignored `SOURCE`. Each failed that test at its output check. |
| Round 03 D2: quiet warning and real path | `tests/loop_golden.rs:859` failed with M3 (warn after a failed version call) and M12 (warn on an internal call). `tests/loop_golden.rs:884` failed when M13 used the invoked path instead of the real path. As in round 04, removing only `canonicalize` on Linux is not the M13 check. |
| Stage 1 and later stages | The round 03 and 04 handoffs give the other stage 1 evidence. The only written case remains `fingerprint/unix-top-path-line-break`: 1.5.0 drops the last line break and refuses; E4 allows the Rust result. Stages 2-14 and final CI are not verified. |

## Contract notes

- B153: done in stage 1. `renamed/unix-path-line-break` and `loop_renamed_command_next_quotes_script_and_args` passed on Linux. macOS runtime not verified here.
- B105 and B138: not done. Stage 2 adds the role check. Stage 13 shares it with `session start`.
- B115: not done. Stage 3 covers navigator writes, errors, and cleanup.
- B147: not done. Stage 2 covers registry lookup in a work folder with an end line break. Stage 1 covers only `fingerprint`.

## Checks run

- `for i in $(seq 1 40); do cargo test --locked --quiet --test loop_golden >"$run_log" 2>&1 || { printf 'Failed run %s\n' "$i"; cat "$run_log"; exit 1; }; done; printf '40/40 golden runs passed\n'`: 40 of 40 passed.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `git diff --check` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 460 tests, including 430 CLI tests and 16 golden harness tests.
- `cargo check --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` passed. Windows and macOS runtime not verified.
- The six mutants ran in a separate copy. Each failed at a test assertion, not at build or launch. `git status --short` after cleanup showed no probe files or mutant edits. Nothing was installed from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 3b75b0bfd54d untracked ba3f16887ccc

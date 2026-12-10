# Handoff: B129, round 07

## Summary

Fix D1 and D2 of round 06 in stage 1. No new stage or contract change.

## Changes

- Look up Git first in the caller's folder, then look it up from the repo top for the fingerprint. Do not change the caller's `PATH` or working folder.
- Add the recorded `fingerprint/unix-relative-path` golden. It uses a real Git in the initial lookup and a native stub in the lookup from the top.
- Replace the direct test for E2 and E6 with two `written` goldens. `flow/no-readme` is written because 1.5.0 refuses without a README. `usage/built-in-version` is written because 1.5.0 uses the `VERSION` file, not the build version. The replay uses the Cargo version only in the expected text and compares the actual warning as printed.
- Keep the existing `written` `fingerprint/unix-top-path-line-break` golden. The 1.5.0 shell loses the last line break and refuses; the contract allows the Rust result under E4.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `src/loop/fingerprint.rs:51-75` uses both lookup folders. The Linux recorder used `git archive v1.5.0 loop` in scratch. `fingerprint/unix-relative-path` checks exit 0, `HEAD none diff e69de29bb2d1 untracked e69de29bb2d1`, empty stderr and no file changes. Both shell and hand-off replays pass. In scratch, removing the top lookup failed only the hand-off replay of this case: `HEAD` named the real commit instead of `none`. The unset and missing `PATH` test still passes. |
| D2 | `tests/golden/loop/flow/no-readme` checks the full loop text without a README. `tests/golden/loop/usage/built-in-version` sets `VERSION` to `0.0.0` and checks that the full warning names the Cargo build version. Both check exit 0 and no file changes. `tests/loop_golden.rs:652-669` compares the full results. |

## Contract notes

- B153: done in stage 1. `renamed/unix-path-line-break` and `loop_renamed_command_next_quotes_script_and_args` passed on Linux.
- B105 and B138: not done. Stage 2 adds the role check; stage 13 shares it with `session start`.
- B115: not done. Stage 3 covers navigator writes, errors and cleanup.
- B147: not done. Stage 2 covers registry lookup with a last line break in the folder name. Stage 1 covers only `fingerprint`.

## Checks run

- Passed: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo run --locked --quiet -- check` and `git diff --check`. Each full suite passed 461 tests, including 430 CLI and 17 golden harness tests. After the last D1 fixture change, the `loop_goldens` replay and `git diff --check` passed again; the replay ran on both Rust versions.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` passed. macOS and Windows runtime were not verified. Nothing was installed from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 045f65637129 untracked 2c9b08efda01

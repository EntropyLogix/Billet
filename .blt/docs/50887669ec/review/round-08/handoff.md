# Handoff: B129, round 08

## Summary

Fix only the two stage 1 CI failures on `29aba2a` (run `48509290702`). Do not start stage 2.

## Changes

- Fetch full history and tags in CI so Linux can read `v1.5.0`.
- Return the file check on Windows. On Unix, also check execute permission for a file.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Ubuntu: missing `v1.5.0` | `.github/workflows/ci.yml:20-22` sets `fetch-depth: 0`. `git archive v1.5.0 loop >/dev/null` passed locally. `version_warning_records_and_replays` (`tests/loop_golden.rs:769`) passed in both Linux test runs. |
| Windows: `needless_bool` | `src/loop/main.rs:46-50` returns the file check on Windows and keeps the Unix permission check. Clippy passed with `--target x86_64-pc-windows-msvc --all-targets -- -D warnings`. |
| Scope | `git diff --stat 29aba2a` shows only the workflow and `src/loop/main.rs`. No stage 2 code or tests. |

## Contract notes

- The person's instruction and the last navigator note on B129 set the scope for round 08. Round 07 D1 is not done here. Stage 2 waits for the fix commit and green CI.
- No new golden cases. Stage 1 golden cases and their reasons are in the round 07 handoff.

## Checks run

- Passed: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo run --locked --quiet -- check`, and `git diff --check`. Each full suite passed 461 tests, including 430 CLI and 17 golden harness tests.
- Passed: `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --all-targets -- -D warnings`.
- GitHub Actions and native Windows and macOS runs are not verified for this fix. No branch install.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 29aba2abe9a35b9dea1544fc36e835e256bb1748 diff 9005840283e8 untracked e69de29bb2d1

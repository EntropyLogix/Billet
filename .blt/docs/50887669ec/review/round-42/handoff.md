# Handoff: B129, round 42

## Summary

D1: On `billet-mac`, Git 2.54.0 background repacks race the Git commands that build the test history. The same missing-object failure occurs with Git alone. The two `renamed_file` tests pass after the fixture turns off auto maintenance.

## Changes

- `tests/cli.rs:30392-30393`: set `maintenance.auto=false` only in the temporary owner checkout of `contribute_replays_two_receives_in_order`. Keep all four cases, the 257 history steps, and every assertion.
- No product code, golden case, host setting, or stage changed. Stage 12 stays uncommitted.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: failed test data | On `billet-mac`, `/usr/bin/git` was `2.54.0 (Apple Git-157)`. No global or local `maintenance` or `gc` override was found. `git fsck --full --no-dangling` found a missing commit and a missing blob in two saved owner checkouts; one also had 111 temporary pack files. `tmp/remote/billet-mac-20261213-092143.log`. |
| D1: cause and control | In four new repos on `billet-mac`, run 260 `git add -A` and `git commit` steps that add and delete a file, then `git fsck --full --no-dangling`. No `blt` or `blt-loop` call. Both default repos launched 260 detached maintenance runs each; Trace2 showed failed geometric repacks in both. One failed `fsck` with exit 2 and the same `Could not read` error for a missing commit. Both repos with `maintenance.auto=false` had no maintenance children and `fsck` exited 0. `tmp/remote/billet-mac-20261213-092211.log`. |
| D1: same test checks | The diff adds only the config command and its comment; the tests still check both receives and the final replay of the renamed file. On `billet-mac`, `cargo test --locked --quiet --test cli renamed_file`: 2 passed, 0 failed. `tmp/remote/billet-mac-20261213-093917.log`. |
| D1: platform runs | Linux gates and Windows Clippy passed. The navigator still needs the three full and 20 isolated macOS runs, and a Windows run on this fingerprint. The cause of the exact `Invalid argument` message was not traced to a system call. |
| Done when 2, 4, 10 for this round | Full goldens and CLI passed on Linux, including CLI with no `blt` on `PATH`; see checks below. No new golden needs recording. Items for later stages were not checked. |

## Contract notes

No contract change. The round 41 decision leaves the round 40 path boundary fix in place. Its unit, CLI, and recorded golden cases ran in the full Linux suite.

## Checks run

- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `git diff --check`: exit 0.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: each had 13 library, 45 loop unit, 488 CLI, and 31 golden tests pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet --test cli`, with `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin`: neither `blt` nor `blt-loop` on `PATH`; 488 passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff d582b391ebaa untracked 7eda44c192ed

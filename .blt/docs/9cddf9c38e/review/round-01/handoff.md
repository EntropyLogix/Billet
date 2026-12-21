# Handoff: B240, round 01

## Summary

The test `loop_cruise_end_retry_and_second_reader` failed on `billet-mac` because `navigate cruise` succeeded on its stdout write. The raw failure log has stderr `b"\x07"` (one bell byte, invisible in terminal output), not empty stderr. That proves `blt-loop` ran `finish_cruise_end` and `write_cruise_end_output` returned `Ok(())`. No fault was found in `src/loop/`. The test only called `drop(peer)` on a `UnixStream::pair()`; on macOS (which has no `SOCK_CLOEXEC`), a sibling test thread spawning a process between `socketpair()` and `fcntl(FD_CLOEXEC)` can inherit `peer` and keep the socket open. The fix shuts down the write side of `stream` before `drop(peer)`, with no sleep.

## Changes

- `tests/cli.rs` (`loop_cruise_end_retry_and_second_reader`): call `stream.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(peer);` (with a one-line comment for the macOS `SOCK_CLOEXEC` constraint), so writes to `stream` fail with `EPIPE` even if a sibling fork leaked `peer` (or `stream`).
- `tests/cli.rs` (`loop_cruise_end_retry_and_second_reader`): format `stderr` with `{:?}` in the assertion message so bytes like `\x07` are visible.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change 1: cause named with proof | `tmp/remote/billet-mac-20261221-065537.log` contains `b"the failed output write succeeded: \x07\n\n\n"` (checked via Python byte dump). In `src/loop/cruise.rs:484-510`, `signal::ended` (which writes `b"\x07"` at `src/loop/signal.rs:69-70`) runs only after `end.taken` is `true` and `finish_cruise_end` returns `Ok(...)` (same in `wait_cruise` at line 457-464; `signal::stop` also runs only after stdout write/flush). `finish_cruise_end` (`src/loop/engine.rs:1458-1472`) calls `write_cruise_end_output(output)?` (`src/loop/engine.rs:1452-1456`), which runs `stdout.write_all(output)?; stdout.flush()` on non-empty output ending in `b"Next: none\n"`. `git grep -n "BrokenPipe\|broken_pipe" src/` hits only `src/loop/session_state.rs:192` and `src/main.rs:30`. `src/loop/main.rs:286-294` exits 2 on any `Err`. A temporary Rust probe (deleted after run) simulated a leaked `peer` fd with `peer.try_clone()`: `drop(peer)` alone returned `Ok(())`, while `stream.shutdown(Shutdown::Write)` before `drop(peer)` returned `Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })` even with both `peer` and `stream` clones held open. |
| Change 2: test fix without sleep, no production bug | `tests/cli.rs:23521-23534`. `stream.shutdown(std::net::Shutdown::Write).unwrap();` runs before `drop(peer);` so `shutdown` does not hit `ENOTCONN` after `peer` closes. No sleep added. No `src/` change. |
| Done when: cause named with proof | See Change 1 row above. |
| Done when: passes full `cargo test --locked` on Linux | `cargo test --locked -q` exited 0 (14 passed; 0; 80 passed; 887 passed, 0 failed, 1 ignored; 23 passed; 0; 0). |
| Done when: passes full `cargo test --locked` on `billet-mac` | Not verified (this host is Linux; AGENTS.md forbids sending repository data off this machine without an explicit request). |
| Done when: README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, and `cargo test --locked -q` all exited 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` — exit 0
- `cargo clippy --locked --all-targets -- -D warnings` — exit 0
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — exit 0
- `cargo test --locked --test cli loop_cruise_end_retry_and_second_reader` — exit 0 (`1 passed; 0 failed; 887 filtered out; finished in 0.86s`)
- `cargo test --locked -q` — exit 0 (`14 passed; 0 failed`, `80 passed; 0 failed`, `887 passed; 0 failed; 1 ignored; finished in 138.32s`, `23 passed; 0 failed`)
- Temporary Rust probe in `tmp/probe.rs` (deleted after run) — `drop(peer)` with leaked clone returned `Ok(())`; `shutdown(Write)` + `drop(peer)` with leaked `peer` and leaked `stream` clones returned `Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })`
- `billet-mac` full `cargo test --locked` — not verified on this Linux machine

## Disputed

None.

## Unrelated problems recorded

- `B241` (proposed): `Shut down stdout write end in broken_pipe_stdout_exits_zero` (`tests/cli.rs:2984` uses `UnixStream::pair()` and `drop(b)` without `shutdown(Shutdown::Write)`).

Worktree: /config/workspace/Billet-b240
Branch: b240-make-the-cruise-end-retry-output-test-stable-on-macos
Fingerprint: HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 5c3b69e06619 untracked e69de29bb2d1

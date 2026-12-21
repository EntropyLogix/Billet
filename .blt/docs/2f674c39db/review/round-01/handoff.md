# Handoff: B241, round 01

## Summary

Called `a.shutdown(std::net::Shutdown::Write).unwrap()` before `drop(b)` in `broken_pipe_stdout_exits_zero` (`tests/cli.rs:2986`), so writing to stdout hits `EPIPE` even if a sibling fork inherits `b` on macOS.

## Changes

- `tests/cli.rs:2985-2986`: added `a.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(b);` with the macOS `SOCK_CLOEXEC` comment matching `tests/cli.rs:23742-23743`.
- No production code changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Call `shutdown(Shutdown::Write)` before `drop(b)` in `broken_pipe_stdout_exits_zero` | `tests/cli.rs:2984-2987` calls `a.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(b);`; `git diff` shows only those 2 added lines. |
| Case group: all `UnixStream::pair()` calls in repo | `rg -n "socketpair\|UnixStream\|Shutdown" .` found only `tests/cli.rs:2984` (fixed here) and `tests/cli.rs:23741` (already calls `stream.shutdown(std::net::Shutdown::Write).unwrap();` at `tests/cli.rs:23743`). |
| Write fails with `BrokenPipe` when peer stays open | Probe run via `rustc` in `tmp/b241-probe` (deleted after run): `open_peer_no_shutdown: Ok(())`, `open_peer_with_shutdown: Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })`. |
| `blt show` exits 0 silently on `BrokenPipe` | `src/main.rs:30` maps `io::ErrorKind::BrokenPipe` to `std::process::exit(0)`; `tests/cli.rs:2978-3000` (`broken_pipe_stdout_exits_zero`) asserts exit code `Some(0)` and empty stderr; `cargo test --locked --test cli broken_pipe_stdout_exits_zero -q` passed (`1 passed; 0 failed`). |
| macOS sibling-fork run | Not verified (this session runs on Linux; no macOS host available). |

## Contract notes

None.

## Checks run

All run in `/config/workspace/Billet-b241` on Linux:

- `cargo fmt --all -- --check` — exit 0
- `cargo clippy --locked --all-targets -- -D warnings` — exit 0
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — exit 0
- `cargo test --locked --test cli broken_pipe_stdout_exits_zero -q` — exit 0 (`1 passed; 0 failed; 888 filtered out; finished in 0.11s`)
- `cargo test --locked -q` — exit 0 (`14 passed`, `0`, `80 passed`, `888 passed; 1 ignored`, `23 passed`, `0`, `0`)
- `git diff --check` — exit 0
- `git status --short` — ` M tests/cli.rs`
- `blt-loop fingerprint` — `HEAD 5216a990a1b513273e4d5464e35c8c93d8753174 diff 0e1c0d43bbd3 untracked e69de29bb2d1`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b241
Branch: b241-shut-down-stdout-write-end-in-broken-pipe-stdout-exits-zero
Fingerprint: HEAD 5216a990a1b513273e4d5464e35c8c93d8753174 diff 0e1c0d43bbd3 untracked e69de29bb2d1
Change: b4104f2565c5a9841837afe5fdb707bd57499d35
Change base: 5216a990a1b513273e4d5464e35c8c93d8753174
Change tree: f830fa113755e8897bbe20f54914c95895907fd1

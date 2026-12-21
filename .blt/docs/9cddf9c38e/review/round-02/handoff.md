# Handoff: B240, round 02

## Summary

No code changed in round 02. The round 01 fix in `tests/cli.rs` stays as it is: `stream.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(peer);`, and `{:?}` for stderr in the assertion message. The cause stays the same: `tmp/remote/billet-mac-20261221-065537.log` shows stderr `b"\x07"`, so `finish_cruise_end` wrote stdout and returned `Ok(())` because a sibling fork on macOS (no `SOCK_CLOEXEC`) can keep `peer` open after `drop(peer)`. This round records the `billet-mac` full test run and inherited-peer probe run by the navigator for D1.

## Changes

- None in round 02 (same worktree state as round 01: `tests/cli.rs:23521-23534`, `3 insertions(+), 1 deletion(-)`).
- Kept `stream.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(peer);` with its one-line macOS `SOCK_CLOEXEC` comment.
- Kept `{:?}` formatting for `stderr` in the assertion message.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: full `cargo test --locked` on `billet-mac` | Run by the navigator (note `2026-12-21 07:00:55 UTC`); log `tmp/remote/billet-mac-20261221-075137.log` in main checkout (header: `host: billet-mac  code: edaf1b4 + worktree changes  command: cargo test --locked`). Log shows exit 0 results: 14, 0, 81, 845 (1 ignored), 23, 0, 0 (963 passed, 0 failed, 1 ignored). Line 399: `test loop_cruise_end_retry_and_second_reader ... ok`. |
| D1: inherited-peer control on `billet-mac` | Case group: `UnixStream::pair()` write-failure test where a leaked `peer` keeps the socket open when only `drop(peer)` is called. Probe `tmp/b240-probe/probe.rs` (main checkout), run by the navigator on `billet-mac` (note `2026-12-21 07:00:55 UTC`): leaked `peer`, drop only gave `write Ok(())`; `shutdown(Write)` then drop with leaked `peer` and leaked `stream` gave `Err BrokenPipe (os 32)`. |
| Change 1: cause named with proof | `tmp/remote/billet-mac-20261221-065537.log` contains `b'the failed output write succeeded: \x07\n\n\nfailures:\n    loop_cruise_end_retry_and_s'` (verified with Python byte dump). `src/loop/cruise.rs:457-464` and `497-508` call `signal::ended` (`b"\x07"` at `src/loop/signal.rs:69-70`) only after `engine::finish_cruise_end` returns `Ok(...)`. `src/loop/engine.rs:1452-1467` runs `stdout.write_all(output)?; stdout.flush()` before `write_offset`. So the stdout write returned `Ok(())`, which matches the macOS inherited-peer case above. |
| Change 2: test fix without sleep, no production bug | `tests/cli.rs:23521-23534`. Calls `stream.shutdown(std::net::Shutdown::Write).unwrap();` before `drop(peer);`. No sleep added. `git diff --stat` shows only `tests/cli.rs` changed (`3 insertions(+), 1 deletion(-)`). |
| Done when: passes full `cargo test --locked` on `billet-mac` | See D1 full `billet-mac` row above (`tmp/remote/billet-mac-20261221-075137.log`). |
| Done when: passes on Linux and README gates pass | Round 02 on same fingerprint: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `git diff --check`, and `cargo test --locked --test cli loop_cruise_end_retry_and_second_reader -q` all exited 0. Round 01 full suite on same fingerprint: `cargo test --locked -q` exited 0 (14; 0; 80; 887, 1 ignored; 23; 0; 0). |

## Contract notes

None.

## Checks run

- Round 02 (this session, Linux, same fingerprint):
  - `blt-loop fingerprint` in `/config/workspace/Billet-b240` — `HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 5c3b69e06619 untracked e69de29bb2d1`
  - `git diff --stat` — `tests/cli.rs | 4 +++-` (`1 file changed, 3 insertions(+), 1 deletion(-)`)
  - `git diff --check` — exit 0
  - `cargo fmt --all -- --check` — exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` — exit 0
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — exit 0
  - `cargo test --locked --test cli loop_cruise_end_retry_and_second_reader -q` — exit 0 (`1 passed; 0 failed; 887 filtered out; finished in 1.45s`)
  - Verified `tmp/remote/billet-mac-20261221-075137.log` header, line 399, and `test result:` lines; verified `tmp/remote/billet-mac-20261221-065537.log` failure bytes; read `tmp/b240-probe/probe.rs`.
- From round 01 (same fingerprint, not re-run in round 02):
  - `cargo test --locked -q` on Linux — exit 0 (`14 passed; 0 failed`, `80 passed; 0 failed`, `887 passed; 0 failed; 1 ignored`, `23 passed; 0 failed`).
- From navigator note `2026-12-21 07:00:55 UTC` (run on `billet-mac`, unreachable from this dev session):
  - Full `cargo test --locked` on B240 worktree (`tmp/remote/billet-mac-20261221-075137.log`) — exit 0, 963 passed, 0 failed, 1 ignored.
  - Probe `tmp/b240-probe/probe.rs` — leaked `peer`, drop only: `write Ok(())`; `shutdown(Write)` then drop: `Err BrokenPipe (os 32)`.

## Disputed

None.

## Unrelated problems recorded

- `B241` (proposed, recorded in round 01): `Shut down stdout write end in broken_pipe_stdout_exits_zero` (`tests/cli.rs:2984` uses `UnixStream::pair()` and `drop(b)` without `shutdown(Shutdown::Write)`).

Worktree: /config/workspace/Billet-b240
Branch: b240-make-the-cruise-end-retry-output-test-stable-on-macos
Fingerprint: HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 5c3b69e06619 untracked e69de29bb2d1
Change: 6fa8b80a20d9fc85839fc355da00832977bef6c9
Change base: edaf1b42cd9f398ff9c824a6084eb9d4f9140830
Change tree: 324999c238c0d765587b02f95f667c7c7535bd55

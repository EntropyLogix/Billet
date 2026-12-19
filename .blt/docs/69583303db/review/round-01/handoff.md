# Handoff: B212, round 01

## Summary

The test wrote the executable `blt` shim with `fs::write` in the test process.
A fork from another test thread can inherit the open write fd until its child execs.
Linux then refuses to exec the shim with ETXTBSY.
`src/loop/issue.rs:128` turns that spawn error into exit 2 with empty stdout and stderr.
The test saw exit 2 before the first `blt show`, so no marker existed and the assertions failed.
`write_script` now writes executable shims through a child `sh` process, so the test process never holds a write fd to the shim.
`archive_blt_shim` and `add_archive_git_shim` use it.

## Changes

- `tests/cli.rs:28303`: add `write_script`, which writes the script and sets mode 755 in a child `sh` process.
- `tests/cli.rs:28319`: `archive_blt_shim` uses `write_script` for `shim/blt`.
- `tests/cli.rs:28345`: `add_archive_git_shim` uses `write_script` for `shim/git`.
- No product code changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Cause named | `tests/cli.rs:28319` wrote `shim/blt` with `fs::write`. A fork during that write inherits the write fd; Linux `execve` returns ETXTBSY until the forked child execs. `src/loop/issue.rs:136` maps the failed `blt check --json` spawn to `Err(2)` with no output. |
| Cause probe | Held `shim/blt` open for writing from another process, then ran `blt-loop archive --finish`. Result: exit 2, empty stdout, empty stderr, no marker. Temporary trace in `issue::locate` printed `locate:output:Text file busy (os error 26)`. The trace was reverted. |
| Same failure in load run | 4 concurrent full `cli` test runs before the fix: `loop_archive_refuses_edit_after_preflight` (`tests/cli.rs:28370`) failed its stderr assertion with exit 2, empty stdout and stderr, no `shown` marker, and unchanged docs. |
| Fix | `tests/cli.rs:28303` creates the file in a child process and waits for it. The test process does not open the script path for writing. Both archive shim helpers use it. |
| Named test | `cargo test --locked --test cli loop_archive_finish_stops_at_late_issue_read`: 1 passed. |
| Named test under load | 300 runs with 24 busy CPU loops and 16 parallel workers: 300 passed, 0 failed. |
| Archive shim tests | `cargo test --locked --test cli loop_archive`: 39 passed. `cargo test --locked --test cli loop_git_registry`: 5 passed. |
| Full test suite | `cargo test --locked`: 14, 0, 83, 802 (1 ignored), 23 and two 0-test suites passed; 922 passed, 0 failed. |
| MSRV test suite | `cargo +1.89 test --locked`: same counts, 0 failed. |
| Format and lints | `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -- -D warnings` passed. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `cargo +1.89 test --locked`
- `cargo test --locked --test cli loop_archive`
- `cargo test --locked --test cli loop_git_registry`
- 300 runs of `loop_archive_finish_stops_at_late_issue_read` under load
- `blt-loop fingerprint`

## Disputed

none

## Unrelated problems recorded

- `B217` (proposed): other test fixtures write executable scripts or copy binaries in the test process and can hit the same ETXTBSY race.
- `B207` (open): `loop_engine_session_limit_again_clears_used_marks` failed in 4x and 8x full-suite load runs; it is in that existing issue.

Worktree: /config/workspace/Billet-b212
Branch: b212-fix-flaky-test-loop-archive-finish-stops-at-late-issue-read
Fingerprint: HEAD f53afbf0d5f9b752cff8de700d97534b457d4b72 diff e909d0b57116 untracked e69de29bb2d1
Change: aa375436eaaf9c8986df03516d99ed24c95b8cf7
Change base: f53afbf0d5f9b752cff8de700d97534b457d4b72
Change tree: 7ce5692890761284ea908440281d7f99f39857c0

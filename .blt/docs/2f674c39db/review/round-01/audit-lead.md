# Audit: B241, round 01 (lead)

Code matches the handoff: HEAD `5216a990a1b513273e4d5464e35c8c93d8753174`, diff `0e1c0d43bbd3`, untracked `e69de29bb2d1`. The diff has only two added lines in `tests/cli.rs`. No other auditor reports were present.

## Verdict

accepted

## Findings

None.

## Verified claims

- Contract: `blt show B241` requires the stdout write end to be shut down before `drop(b)` in `broken_pipe_stdout_exits_zero`. The diff at `tests/cli.rs:2984-2987` adds `a.shutdown(std::net::Shutdown::Write).unwrap()` before `drop(b)`, with the external macOS socket constraint stated in the comment. No production code changed.
- The target test passed in five independent runs with `cargo test --locked --test cli broken_pipe_stdout_exits_zero -q`, each reporting `1 passed; 0 failed`.
- A Rust probe kept the peer alive, wrote successfully before shutdown, then called `shutdown(Shutdown::Write)` and confirmed the next write returned `ErrorKind::BrokenPipe`.
- `src/main.rs:30` still maps `BrokenPipe` to exit code 0, and the test still asserts exit code 0 with empty stderr. The full test suite passed with 14, 80, 888 and 23 tests passing, one ignored, and no failures.
- Gates passed in the worktree: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -q`, and `git diff --check`.
- Files missing, unreadable, not made by the tool, or empty: checked by a probe. `tests/cli.rs` is tracked, readable, and non-empty, and the diff contains only the handed-over two-line change.
- Tool or command failing in the middle: not used here, because this is a test-only change with no multi-file or persistent write operation.
- Parallel work: not used here, because the test creates an isolated temporary directory and the change adds one local socket setup call.
- Repository submodules, nested checkouts, renames and long histories: not used here, because one test file changes and no repository traversal code changed. `git submodule status`, `git worktree list`, and the final status check showed no unexpected repository change.
- Another OS, another Git version, long paths and case-insensitive file systems: not used here, because this Linux session has no macOS execution for fingerprint `5216a99`, and the changed setup uses no path or case logic. Existing remote logs refer to older commits and were not used as B241 evidence.
- A run started again or stopped in the middle: checked by the five repeated target-test runs. All completed successfully.
- Mutants: none were needed. Product behavior is unchanged, and the changed line is test setup. The Rust probe directly checks the behavior supplied by the new setup.
- Scope advice: accept the single test-only change. No contract text change is needed. No person answer was required in this supervised session.

## Not verified

- The sibling-fork inheritance race on macOS was not run for this fingerprint. A macOS run of the handed-over worktree would confirm that the explicit shutdown prevents the old race.


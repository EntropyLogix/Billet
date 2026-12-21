# Audit: B240, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff: `HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 5c3b69e06619 untracked e69de29bb2d1`. The worktree diff changes only `tests/cli.rs` at the handoff location.

## Findings

None. Prior finding `lead-1` is resolved.

## Verified claims

- The contract, round-02 handoff and round-01 decision are present and readable. The handoff has no `Contract notes:` IDs, so no contract-note item is open.
- D1 changed only test setup. `tests/cli.rs:23521-23524` calls `stream.shutdown(std::net::Shutdown::Write)` before dropping the peer, with no sleep. The focused test passed on this host.
- The inherited-peer behavior is checked by the existing Rust probe. Running it produced `drop only, leaked peer: Ok(())` and `shutdown then drop, leaked peer and stream: Err(... BrokenPipe ...)`. This covers the failure mode that D1 fixes. The prior Linux mutant that removed the shutdown call is recorded in the round-01 audit.
- The test still checks the complete failed-write path and retry path. The first command must fail, the end and offset must remain, and the second command must succeed with the expected output and bell. The focused test and full Linux suite passed.
- `tmp/remote/billet-mac-20261221-075137.log` was read directly. It records `cargo test --locked`, the target test as `ok`, and 14, 81, 845, 23 and zero-test groups with no failures, for 963 passed and 1 ignored.
- The earlier macOS failure log was read directly and contains the non-printing stderr byte `b'the failed output write succeeded: \\x07\\n'`, consistent with output being written before the bell signal.
- `cargo fmt --all -- --check`, both required clippy commands, `git diff --check`, the focused test, and full `cargo test --locked -q` all passed on Linux. The full suite reported 887 passed, 1 ignored and 0 failed in the CLI group, plus the other groups shown in the command output.
- The worktree remains at the handoff fingerprint with only `tests/cli.rs` modified. There are no submodules, nested checkouts or renames.
- No new mutant was needed. The changed behavioral point is directly checked by the inherited-peer probe, and the shutdown mutant was already exercised in round 01.
- A mid-change failure and stop/restart probe were not used because this round changes only test setup and has no transactional production operation.

## Not verified

- The full macOS suite and macOS control probe were run by the navigator, not by this Linux session. Their results are recorded in the handoff and B240 navigator note, and the full-suite log is present locally.

## Advice

- Cause and scope: keep the test-only shutdown fix for the macOS inherited-peer case.
- Failed output write: keep the first-command failure and unchanged end/offset assertions.
- Retry: keep the successful retry and output assertions.
- Gates: keep the passing format, clippy and full-test gates.

## Reports used

- Round-02 `handoff.md`.
- Round-01 lead audit and decision.
- No other auditor reports were present.

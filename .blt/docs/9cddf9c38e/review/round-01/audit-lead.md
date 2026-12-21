# Audit: B240, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD edaf1b42cd9f398ff9c824a6084eb9d4f9140830 diff 5c3b69e06619 untracked e69de29bb2d1`. The worktree diff changes only `tests/cli.rs` at the handoff location.

## Findings

### lead-1 (P2) The macOS failure mode is not verified

- Kind: rare system
- Where: `tests/cli.rs:23521-23534`; the contract command `cargo test --locked` on `billet-mac`.
- Problem: The handoff does not include a full `cargo test --locked` run on billet-mac. The isolated mutant that removes `stream.shutdown(std::net::Shutdown::Write).unwrap()` still passes `loop_cruise_end_retry_and_second_reader` on this Linux host. The audit therefore cannot establish that the changed test catches the inherited-peer case that caused the macOS failure.
- Reproduce: In a temporary copy, remove the shutdown call at `tests/cli.rs:23523` and run `cargo test --locked --test cli loop_cruise_end_retry_and_second_reader -q`. It exits 0 on Linux. Run the same test and then the full `cargo test --locked` on billet-mac with that call present and with it removed.
- Expected: The real test passes in the full billet-mac suite, and the old setup without shutdown fails in the inherited-peer scenario. Record the billet-mac full-suite result in the handoff.

## Verified claims

- The handoff and contract are present, readable and non-empty. `blt show B240` reports the expected documents and `handoff.md` contains the stated cause, changes and commands. `git status --short` after all probes still reports only `M tests/cli.rs`.
- The changed test calls `UnixStream::shutdown(Shutdown::Write)` before dropping the peer, passes the stream as stdout, asserts a failed first command, preserves the end and offset, then retries successfully. The assertion uses `{:?}`, so non-printing stderr bytes are visible.
- Production code still writes output and flushes before writing the offset in `src/loop/engine.rs:1452-1467`, and the ended path calls `finish_cruise_end` in `src/loop/cruise.rs:497-508`. No production code changed.
- `cargo test --locked --test cli loop_cruise_end_retry_and_second_reader` passed twice on Linux, one run after the full suite. The full `cargo test --locked -q` passed 14, 80, 887 with one ignored, and 23 tests. `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and the Windows-target clippy command all exited 0.
- The mutant removing the shutdown call was run in a temporary copy and passed the named Linux test. This is the evidence for `lead-1`.
- Files and tool output were checked by `blt show`, `git status --short`, `git diff --check`, and the named test. No missing, unreadable or empty handoff file was found.
- A mid-change failure probe was not used here because the change only edits test setup and does not add a transactional production operation. The worktree remained at the handoff fingerprint after tests and probes.
- Parallel work was checked with `blt-loop status B240`. It listed only the handoff and this lead report, with no other auditor report in progress.
- Repository boundaries were checked with `git submodule status`, `find . -path '*/.git'`, `git diff --name-status`, and `git log --all --oneline | wc -l`. There are no submodules, no nested checkout, no rename in the diff, and 817 reachable commits.
- The current system probe ran on Linux with Git 2.43.0. A Rust probe created a 300-character total nested path and two distinct case names successfully. Other operating systems and a case-insensitive file system were not used here because they are unavailable in this session.
- The test's first failed command and retry were exercised by the named test, and the named test was run again. A stop in the middle of this test was not used because the test has no externally resumable process.
- No `Contract notes:` IDs were listed in the handoff. No mutant was needed for the assertion-message formatting, which is text only. The shutdown mutant is listed above because it changes the behavioral test setup.

## Not verified

- A full `cargo test --locked` on billet-mac and the mutant result on billet-mac remain unverified. The current Linux run cannot establish those results.

## Advice

- Cause and scope: keep the test-only fix and the stated macOS descriptor-inheritance cause.
- Failed output write: retain the assertion that the first command fails and the end and offset stay unchanged.
- Retry: retain the successful retry assertions and the no-sleep setup.
- Gates: retain the passing format, clippy and full Linux test gates.
- Platform proof: obtain and record the full billet-mac suite result, including the inherited-peer control or an equivalent direct probe.

## Reports used

- `handoff.md` only. No other auditor reports were present.

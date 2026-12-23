# Audit: B290, round 01 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff fingerprint. The changes are limited to
`src/loop/session_state.rs` and `tests/cli.rs`.

## Findings

None.

## Contract and scope advice

- Keep the `navigator/sessions` file format and location unchanged. The code
  skips only the `navigator` project entry while counting active issue
  sessions.
- Keep unreadable sessions for real issues conservative. The code still
  returns no room when that path cannot be read.
- Keep the existing `waiting_questions`, sync, and receive walkers unchanged.
  Their `read_dir(.../sessions)` failure paths already skip the navigator file
  without producing a wrong result.
- Keep the session-limit tests for `session one`, `work`, `cruise`, and manual
  `session start`, plus the platform-neutral unit tests.

## Verified claims

- The navigator file is ignored by `active_agent_sessions`. The focused unit
  tests pass, and a mutant that removed the skip failed both navigator tests.
- A running real-issue session still counts with the navigator file present.
  The focused unit tests and the CLI session-limit tests pass.
- A sessions file or unreadable sessions directory for a real issue still
  gives no room. Both unit tests pass, and a mutant that changed unreadable
  paths to `continue` failed both tests.
- The start paths `session one`, `cruise`, `work`, and manual `session start`
  all pass with `navigator/sessions` present.
- The unchanged `waiting_questions`, sync, and receive walkers were checked by
  reading their `read_dir` branches. The navigator file is not a directory,
  so those existing branches skip it.
- Missing issue sessions paths were not used here because the existing
  `NotFound => continue` branch is unchanged. Unreadable issue sessions paths
  were checked by the new file and directory tests. File contents, including
  empty or manually made navigator files, are not read by this count and were
  not used here.
- Parallel work was checked by the cruise and work wait tests, which run one
  session and wait for the other under a limit of one.
- Tool failure in the middle of a change, submodules, nested checkouts,
  renames, long histories, long paths, case-insensitive file systems, and
  restart or stop recovery were not used here because this change only adds a
  name filter to an existing read-only count and does not change those flows.
- The README Windows cross-check passed with
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`.
- `cargo fmt --all -- --check`, host Clippy, and `cargo test --locked --quiet`
  passed. The full suite reported 1050 passed and 1 ignored in the main test
  group.
- No contract notes were listed in the handoff.

## Not verified

- Windows runtime tests were not run on this machine. The platform-neutral
  unit tests compile in the Windows cross-check, and runtime confirmation can
  come from the Windows CI job.

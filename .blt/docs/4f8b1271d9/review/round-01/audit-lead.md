# Audit: B300, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD 6aafbf27a73715441c87ca6091346eaa05f4946f diff 27d966801b4e untracked e69de29bb2d1. The fingerprint stayed the same after the audit.

## Findings

None.

## Verified claims

- Contract point 1: checked by a probe. `tests/cli.rs:85651-85666` refuses `--person`, `--allow`, `--wakeup`, options after text, options after `--wake`, and a `--wake` value that starts with `--`. Each command returns code 2, prints the usage, sends no stdout, and leaves the writer bytes unchanged. The same test sends text after `--` and sends a quoted option as text.
- Contract point 2: checked by a probe. `tests/cli.rs:85609-85613` reports `wk-b (listens)` while its wait is active and reports `(seen TIME)` for the other two rows. `tests/cli.rs:85683-85685` reports `(seen TIME)` after the wait ends.
- README and help: checked by a probe. `loop/README.md:855-865`, `src/loop/help.rs:37,199`, and `src/loop/text.rs:105` use the same `say [--wake NAME[,NAME...]|all] [--] TEXT` form. The help and prompt tests pass.
- Handoff checks: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and the named CLI test pass. The named CLI test passes again on a rerun.
- Full gate: checked by a probe in a fresh copy with the handoff diff applied. `cargo test --locked` passes 14 unit tests, 162 loop tests, 1077 CLI tests with 1 ignored, 23 prompt tests, and all doc and path test targets.
- Files: checked by a probe. All eight changed paths are readable, non-empty regular files and remain the eight handoff paths. `git diff --check` passes. No missing or unreadable handoff file was found.
- A tool or command failing in the middle: checked by a probe. Invalid options are rejected before `channel_notes` and `say_as`; the writer file bytes remain unchanged for every invalid form in the contract test.
- Parallel work: checked by a probe. The contract test keeps `wk-b` in `inbox --wait` while another writer sends messages. An unnamed wait stays blocked and the named wake returns the complete ordered inbox.
- The repository: submodules and nested checkouts were checked by probes and none are present. Renames and long-history walks are not used here because this change only parses arguments and formats channel recipients.
- The system: the current Git version is 2.43.0 and the longest tracked path is 67 bytes, checked by probes. Another OS and a case-insensitive file system were not used because this Linux worktree has no cross-OS runner.
- A run started again or stopped in the middle: the named test was run twice and its listener process starts, waits, wakes, and exits. A serial full-CLI run was stopped after it hung in an unrelated cruise test. The fresh isolated full run completed successfully.
- Mutants: the unknown-option mutant (`src/loop/navigate.rs:1935`, option refusal removed) failed at `tests/cli.rs:85662` because `--person` returned code 0 instead of 2. The listener-label mutant (`src/loop/navigate.rs:1998`, `listens` changed back to `seen listens now`) failed at `tests/cli.rs:85610`. Both contract points are caught.

## Not verified

- Runtime behavior on Windows or macOS and on a case-insensitive file system. A run on each system would confirm those environments.


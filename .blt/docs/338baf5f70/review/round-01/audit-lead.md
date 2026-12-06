# Audit: B111, round 01 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: HEAD `ae680d88c1cbd57129d26482a00d19b34b280cf8`, diff `ba3569f479f1`, untracked `e69de29bb2d1`. The audit covers the four changed files against that base. The role listed no contract note IDs.

## Findings

### lead-1 (P1) A warning can stop the command

- Where: `loop/bin/loop:181-185`.
- Problem: With `HOME` unset, the warning reads `HOME` under `set -u`. It prints `HOME: parameter not set` and stops before it runs the command.
- Reproduce: Install the skill from a source with `VERSION` set to `1.4.4`. Leave the source in place and put the installed `blt-loop` on `PATH`. Run `env -u HOME blt-loop flow` with `blt --version` set to `blt 1.4.5`. It exits `2` with no stdout. With `blt 1.4.4` it prints the flow and exits `0`.
- Expected: With a newer `blt`, print one warning on stderr. Print the same flow and exit `0` with or without `HOME`.

### lead-2 (P2) The reinstall command can fail

- Where: `loop/bin/loop:181-189`.
- Problem: A source installer can be run with `sh` even if it has no execute bit. The warning prints a direct call to that file, which fails.
- Reproduce: Set the source installer mode to `0644` and install with `sh /path/to/loop/install.sh --codex`. Run `blt-loop flow` with a newer `blt`. Run the printed reinstall command. In a path with a space and an apostrophe it is quoted correctly but exits `126` with `Permission denied`. Running it with `sh` works.
- Expected: Give a shell command that runs the existing installer, also when it has no execute bit.

### lead-3 (P2) Say that old copies need one reinstall

- Where: `README.md:678-683` and `packaging/notes/v1.4.5.md:12-15`.
- Problem: A copy installed before B111 does not have a version check. The README and release notes do not tell the person to install the skill again once after this update. The person approved this text requirement in place of a warning from old copies.
- Reproduce: Take `loop/` from base `ae680d88` with `git archive`, install with `--codex` in a fresh home, and run `blt-loop flow` with a stub for `blt 1.4.5`. The installed skill has no `VERSION`. The command exits `0` with no stderr. Read the two docs: neither states this limit.
- Expected: Explain the one-time reinstall in the README and the 1.4.5 release notes. A new `blt-loop` with no `VERSION` must still warn with `unknown`.

## Verified claims

- The Unix release test takes `9.9.9` from the archive, not the test binary, in all four skill copies (`tests/cli.rs:19280-19287,19364-19372`). The clone test checks the Cargo version and source path in all four (`tests/cli.rs:20126-20133`). No mutant: these points check install data.
- I ran the version and archive steps from `.github/workflows/release.yml:74-108` with local files and Bash and PowerShell on Linux. Both archives held `loop/VERSION` with `1.4.4` and one LF. No mutant: local probe.
- The warning test checks equal and newer skills, both exit codes, unchanged stdout, exact stderr, the existing source, the README link, `unknown`, and pre-release and build order (`tests/cli.rs:19991-20051`). A mutant that dropped the numeric length check in `loop/bin/loop:129` failed at `tests/cli.rs:20008`: it missed the `1.9.0` to `1.10.0` warning.
- A local install probe ran the printed command for an executable source with spaces and an apostrophe. With the source gone, `flow extra` gave one warning, the same usage error, and exit `2`. With `VERSION` gone, the new launcher gave `unknown` on stderr with the same flow and exit `0`. No other mutant: probes covered the command result and source cases.
- The self calls for `_commit`, `_run` and developer setup skip another warning (`loop/bin/loop:3424,3614,3747,3861,4522-4525`). The diff leaves the Homebrew caveats and PowerShell `Next:` line alone. `tests/cli.rs:19587-19600` checks the exact Homebrew caveats. No mutant: code paths and unchanged text.
- Passed: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n` for both scripts, and `git diff --check`. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 13 library and 253 CLI tests, including the three changed tests. `git status --short` in the worktree still lists only the same four changes.

## Not verified

- GitHub release jobs and native Windows and macOS installs did not run. A local archive probe checked the two packaging steps, not the release service or those hosts.

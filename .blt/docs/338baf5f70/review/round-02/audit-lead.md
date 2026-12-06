# Audit: B111, round 02 (lead)

## Verdict

accepted

## Code state

The code matches the handoff: HEAD `ae680d88c1cbd57129d26482a00d19b34b280cf8`,
diff `5178ba8da5f6`, untracked `e69de29bb2d1`. I read the six changed files
against that base. The role listed no contract note IDs.

## Findings

None.

## Verified claims

- Release and clone installs: `release_scripts_trust_only_published_checksums`
  checks the archive version in all four copies (`tests/cli.rs:19307,19364-19372`).
  `loop_install_and_uninstall` checks the Cargo version and source installer
  path in all four (`tests/cli.rs:20190-20197`). I ran both package steps
  from `.github/workflows/release.yml:82-108` with Bash and PowerShell on
  Linux. Both archives held the Cargo version followed by one LF in
  `loop/VERSION`. No mutant: these points check install data and archive
  files.
- Warnings and command results: `loop_warns_when_the_skill_is_older_than_blt`
  checks no warning for equal or newer skills, exact stderr for an older
  skill and for `unknown`, the README link when the source is gone, and
  unchanged stdout and exit codes `0` and `2`
  (`tests/cli.rs:20001-20048,20089-20104`). A mutant that ignored the length
  of numeric parts missed the `1.9.0` to `1.10.0` warning and failed at
  `tests/cli.rs:20018`. The test also checks build text and sort order for
  pre-releases (`tests/cli.rs:20106-20115`). A probe checked major and patch
  order, number and text parts, and pre-releases that share a first part.
- D1: the test runs `blt-loop` on `PATH` with `HOME` unset or empty
  (`tests/cli.rs:19969-20000,20022-20034`). A probe ran the installed
  launcher by path with neither `HOME` nor `blt-loop` on `PATH`. It gave
  one warning with the full quoted path and kept stdout and exits `0` and
  `2`. No mutant: the probe checked both results.
- D2: the test ran the warning command for a mode `0644` installer in a
  path with a space and an apostrophe. The new `VERSION` stopped the
  warning (`tests/cli.rs:20050-20087`). A mutant that left the `sh` command's
  path unquoted gave a shell syntax error and failed at `tests/cli.rs:20082`.
  A probe ran the printed command for an executable source under `HOME`
  with a space and an apostrophe; the warning stopped after reinstall.
- D3: `README.md:692-694` and `packaging/notes/v1.4.5.md:16-17` both give
  the one-time reinstall step. A copy installed from the base did not
  warn, and the new launcher with no `VERSION` warned with `unknown`
  (`tests/cli.rs:20095-20104`). No mutant: text and probe.
- The diff leaves the Homebrew caveats and the PowerShell `Next:` line
  unchanged. The self calls for developer setup, `_run` and `_commit`
  skip another warning (`loop/bin/loop:3431,3621,3754,3868,4529-4532`).
  No mutant: unchanged text and code paths.
- Passed: `cargo fmt --all -- --check`, `cargo clippy --offline --locked
  --quiet --all-targets -- -D warnings`, `sh -n` for both shell files, and
  `git diff --check`. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 13 library and
  253 CLI tests. The first runs failed at an assertion already in the base
  (`tests/cli.rs:12423`): the test saw `work` in the `workspace` part of
  the scratch path in stderr. Both full runs passed with a scratch path
  without `work`. The worktree still has only the six handoff changes.

## Not verified

- GitHub release jobs and native Windows and macOS installs did not run.
  The local archive probe checked archive contents, not those hosts.

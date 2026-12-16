# Audit: B119, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `4e91d871529c`, no untracked files. Read the diff from the merge
base and the warning, call site, and test code in `Billet-b119`.

## Findings

### lead-1 (P1) A failed warning write stops the command

- Kind: forced failure
- Where: `src/loop/version.rs:170-181`, `src/loop/main.rs:182-184`
- Problem: A write error from the new warning stops the command before
  dispatch. With an older `blt`, a valid `flow` call gives no stdout and
  exits 2.
- Reproduce: Put a `blt` stub that prints `blt 1.4.3` for `--version`
  first on PATH. On Linux, run `blt-loop flow 2>/dev/full` with the
  worktree binary. It exits 2 with zero stdout bytes. With writable
  stderr it exits 0 and prints the flow. A `blt 1.5.1` stub also exits 0
  and prints the flow with stderr on `/dev/full`.
- Expected: A warning write error does not stop the command or change
  its stdout or exit code.

## Verified claims

- Older, equal and newer `blt`: the CLI test at `tests/cli.rs:25160-25229`
  checks warning and silence, exact path and `Next:` text, stdout, and
  exit codes 0 and 2. A separate probe put `blt 1.4.3` before `blt 1.5.1`
  and then reversed PATH. Only the first order warned. Space, quote,
  relative PATH, and symlink cases named the path selected from PATH.
- The newer `blt` warning still gives the reinstall command and uses
  the install link as a fallback. The full suites ran the CLI tests at
  `tests/cli.rs:25183-25204` and `25231-25282`, the quoted path test at
  `tests/loop_prompts.rs:893-954`, and the version order unit test at
  `src/loop/version.rs:206-215`. The five changed snapshot recipes also
  passed. `README.md:704-708` names both warning directions.
- Gates passed: `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`,
  and `git diff --check`. Each full suite had 574 passes and one ignored
  test.
- Files: checked by a probe. A missing, unreadable, empty, or non-`blt`
  tool, and a tool with a missing interpreter or bad UTF-8 output, did
  not change `flow`. A shell stub, not an installed `blt`, with valid
  version output worked.
- Failure in the middle: checked by a probe. A version command that
  prints a version and exits 7 caused no warning or change to `flow`.
  The warning write error stopped `flow` (lead-1). The warning reads
  the tool version and makes no file change.
- Parallel work: checked by a probe. Six older-version and six
  equal-version calls ran in parallel without changing each other's
  output. Other issues and moves of `main` are not used here, because
  the check reads PATH and the loop binary version, not the registry
  or Git state (`src/loop/version.rs:146-170`).
- Repository: submodules, nested checkouts, renames and long histories
  are not used here, because the warning runs before command dispatch
  and does not read Git. The probes ran from a nested directory without
  Git on PATH.
- System: long paths checked by a probe with a 1660-byte `blt` path on
  Linux. Other Git versions are not used here, because the check runs
  `blt --version`, not Git. Other systems are listed under Not verified.
- Stop and start again: checked by a probe. Stopped the process group
  during `blt --version` and then ran the command again with the older
  stub. The next call warned and printed the full flow.
- Mutants: each ran only
  `cargo test --locked --quiet --test cli loop_warns_when_the_versions_of_the_skill_and_blt_differ -- --exact`
  in a temporary copy. All six failed at the expected assertion:
  warning on equal instead of older (25169), bare `blt` name instead of
  path (25179), install the skill instead of `blt` in `Next:` (25179),
  no newer `blt` warning for an installed skill (25192), an error return
  after printing the warning (25177), and warning on equal as well as
  older (25169). README text and gate commands had no mutants because
  they are text and checks, not product behavior.
- `Contract notes` in the handoff says `None.` `blt show B119` lists
  no contract note IDs.

## Not verified

- Native macOS and Windows, a file system that ignores case, and an
  actual Homebrew install were not available. Run the version and PATH
  probes in those environments to check those cases.

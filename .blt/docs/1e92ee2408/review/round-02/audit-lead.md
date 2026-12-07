# Audit: B112, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 0bdd65fff064 untracked e69de29bb2d1`. The six changed files and the lack of new files stayed the same after the probes.

## Findings

### lead-1 (P1) The branch check can skip gates after a submodule change

- Where: `loop/bin/loop:1854`.
- Problem: The branch base check follows Git settings that can hide changes to submodule commit IDs. It can report `Gates: still valid` when a path outside `.blt` changed.
- Reproduce: In a copy, start a branch close and save its first gate result. Set `git config diff.ignoreSubmodules all`. On `main`, commit only a new submodule entry at `deps/lib` (mode `160000`) and rebase the issue branch. `git diff --ignore-submodules=none --name-only OLD NEW` lists `deps/lib`. `blt-loop close ID --check-base` lists the commit but says `Gates: still valid`. The same probe says `Gates: run again` when the base comparison does not hide submodule changes.
- Expected: A submodule entry change outside `.blt` makes `--check-base` say `Gates: run again`, even if Git is set to hide it.

### lead-2 (P1) The full test run fails under the project temp path

- Where: `tests/cli.rs:12462`.
- Problem: The test looks for `work` in the whole error, including the file path. The path under `/config/workspace` has `work` in it. The same test fails on the unchanged base, so this is not a B112 regression.
- Reproduce: With `TMPDIR` under the project's `tmp/`, run `cargo test --locked --quiet --test cli loop_session_one_checks_the_loop_file_and_the_agents -- --exact`. It fails at `assert!(!err.contains("work"))`. It fails at the same check on base `ef57d5e` (`tests/cli.rs:12464` there).
- Expected: The test passes when the error gives the right `Next:` line, even if a path has `work` in it.

## Verified claims

- Read the diff from `ef57d5e`, `blt show B112`, the handoff, and round 01's decision. No contract notes to check. `blt-loop status B112` showed no other auditor reports.
- Main mode: `tests/cli.rs:14712`, `:14819`, `:14845`, and `:14872` check the commit list, gate choice, and closing after a passed gate. The role text says to stop after a failed gate (`loop/roles/closer-main.md:3-6`, checked at `tests/cli.rs:14431-14435`). Mutants that counted `.blt`, kept gates valid after a code change, or skipped the commit checks after a code revert each failed the matching test. The stop text needs no mutant.
- D1: `tests/cli.rs:14762` and `:14785` passed. Counting a merge's second-parent diff failed the registry merge test. Skipping the old and new tree check failed the test where a merge drops audited code.
- Main refusal: `tests/cli.rs:14908` and `:14937` passed. Mutants that skipped the diff check, the new file check, or the first ancestor check each failed the matching test.
- Branch mode: `tests/cli.rs:14512` and `:14518` passed, including a registry in a subdirectory. Mutants that counted `.blt`, compared the new base with itself, or saved the old base each failed the branch test. The submodule point used the probe in lead-1, not a mutant.
- D2: `tests/cli.rs:14681-14694` passed. Dropping the tip check let `--gates-passed` save after a message-only amend and failed the test.
- D3: `tests/cli.rs:14576` checks the branch list starts at the saved gate base; `:14773` checks the main list still names the handoff. Both passed. No mutant for the labels. `loop/roles/closer-branch.md:12-18` gives commands with no hashes to copy.
- `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n loop/bin/loop`, and `git diff --check ef57d5e` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 298 of 299 CLI tests. The only failure was lead-2; all B112 tests passed.

## Not verified

A full pass of either test suite could not be shown under the project temp path. A test run with temp files in a path without `work` would check the full gate without the failure in lead-2.

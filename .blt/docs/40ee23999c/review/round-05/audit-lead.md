# Audit: B164, round 05 (lead)

## Verdict

changes needed

## Code state

The worktree matched the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `6c451172b7c6`, untracked `e69de29bb2d1`. I read the two changed test files against their base. `git status --short` showed only those files after each probe.

## Findings

### lead-1 (P1) The test can select a Git file it cannot run

- Kind: normal use
- Where: `tests/cli.rs:32964-32972`.
- Problem: The test accepts any execute bit. That does not mean this user can execute the file. The test tries that file and fails before it runs the wrapper.
- Reproduce: As a non-root user, make a file named `git` that you own in a new directory. Give it mode `001` and put that directory first in `PATH`. `/bin/sh -c 'command -v git; git --version'` found `/usr/bin/git` and exited 0. With the same `PATH`, `receive_git_wrapper_runs_real_git_without_dirname` failed at line 32972 with `PermissionDenied`.
- Expected: The test skips the file and checks that the wrapper runs installed Git without `dirname`.

### lead-2 (P1) A directory named git blocks real Git

- Kind: normal use
- Where: `tests/cli.rs:32510-32518,32592`.
- Problem: `-x` also accepts a searchable directory. The wrapper tries to run it and never reaches real Git later in `PATH`.
- Reproduce: In a temp dir, put the wrapper in `rbin`, make `first/git` a directory, and link installed Git as `real/git`. With `PATH=first:real` (absolute entries), `/bin/sh` found the real Git and printed its version. With `PATH=rbin:first:real` and no `dirname`, the wrapper printed `Permission denied` and exited 126.
- Expected: The wrapper skips the directory, prints the real Git version, and exits 0 with no error.

## Verified claims

- `Done when` 1 and round 04 D3: The three `receive_git_wrapper` tests passed with the default path. The test at `tests/cli.rs:32978-33009` puts a file with no execute bits before installed Git and checks success, matching stdout, and empty stderr. A probe without `dirname` also ran real Git and skipped a file with mode `001`. The test setup and wrapper still fail in the cases above.
- `Done when` 2: The wrapper uses shell expansion and compares files at `tests/cli.rs:32493-32525`. A probe with only the wrapper directory in `PATH` exited 126 at once with the exact message checked at `tests/cli.rs:33031-33035`. The empty `PATH` test also passed.
- `Done when` 3: Both full suites ran `output_with_limit_stops_child_that_keeps_stdout_open`, `loop_receive_take_timeouts`, and `run_call_stops_hanging_process_tree`. Their checks cover the timeout message, elapsed time, and a child that is no longer running (`tests/cli.rs:33142-33165,40940-40963`; `tests/loop_prompts.rs:989-1002`). In a temp probe, both unchanged wait functions got a 250 ms limit and a shell that ignored `TERM` and waited on a tagged child in a new group. Both reported the timeout after about 0.8 s. Neither the parent nor the child was still running. Round 04 D1, D2, and the direct version check in D3 are not required by the person's scope note.
- `Done when` 4: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` all exited 0. Each full suite had 574 passed and 1 ignored.
- Mutants: None. The path probes covered the new test and the wrapper. No timeout test changed this round; the timeout paths also had a direct probe.
- There are no contract note IDs. I used the person's scope note from `blt show B164`.

## Not verified

The tests and probes ran on Linux. I did not run the `ps eww` fallback or the Windows cleanup path.

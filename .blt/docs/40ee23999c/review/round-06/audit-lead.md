# Audit: B164, round 06 (lead)

## Verdict

accepted

## Code state

The worktree matched the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `9d6a58d45a8d`, untracked `e69de29bb2d1`. I read the changes against their base. `git status --short` showed only `tests/cli.rs` and `tests/loop_prompts.rs` after the probes.

## Findings

None.

## Verified claims

- Round 05 D1: `tests/cli.rs:32958-32975,32984-33001` checks file type and execute access. As `abc`, I put an owned mode `001` file named `git` first in `PATH`. `/bin/sh` skipped it, and `cargo test --quiet --locked --test cli receive_git_wrapper_runs_real_git_without_dirname -- --exact` passed with that path.
- Round 05 D2 and `Done when` 1: `tests/cli.rs:32493-32518,32979-33031` uses shell expansion, skips a directory named `git`, and checks the real Git version with no stderr. In a temp probe, `PATH` had only the wrapper, a mode `001` file, a searchable directory named `git`, and a link to real Git, in that order. `dirname` was not available. The wrapper printed the real Git version, wrote no stderr, and exited 0. An empty entry in `PATH` also found real Git in the current directory.
- `Done when` 2: With only the wrapper directory in `PATH`, the wrapper exited 126 in under 0.01 s and printed `receive fixture: git wrapper found itself in PATH` to stderr. A link to the wrapper gave the same result. With neither a usable Git nor the wrapper in `PATH`, it exited 127. The tests check the self match and the empty path cases at `tests/cli.rs:33036-33130`.
- `Done when` 3: Both full suites ran `output_with_limit_stops_child_that_keeps_stdout_open`, `loop_receive_take_timeouts`, and `run_call_stops_hanging_process_tree`. They check the time limit, the error, and that the child is no longer running (`tests/cli.rs:33159-33184,40940-40985`; `tests/loop_prompts.rs:975-1002`). In temp probes I ran `output_with_limit` and `run_call` with a 250 ms limit. A tagged child in a new group held the output pipes open, both with the parent waiting and after the parent exited. The child ignored `TERM`. Both helpers gave the timeout error after about 0.8 s in each case, and neither PID was still running. The navigator note from `blt show B164` sets the scope.
- `Done when` 4: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` all exited 0. Each full suite had 574 passed and 1 ignored.
- Mutants: None. Direct path probes cover the new test case and both round 05 changes. The self-match and timeout tests did not change this round; probes also cover those cases. Gates need no mutant.
- There were no `Contract notes:` IDs.

## Not verified

I ran the probes and gates on Linux. I did not run the Unix `ps eww` fallback or the Windows cleanup path.

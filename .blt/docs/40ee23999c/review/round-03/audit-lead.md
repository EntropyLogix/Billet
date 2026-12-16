# Audit: B164, round 03 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `9201139820d5`, untracked `e69de29bb2d1`. Only `tests/cli.rs` differs from its base. The probes did not change the worktree.

## Findings

### lead-1 (P1) A child in a new group can keep the test waiting

- Kind: forced failure
- Where: `tests/cli.rs:142-170,244-279`.
- Problem: `try_wait` can reap the parent before cleanup looks for its children. A child in a new process group is then outside both the parent tree and its process group. If it holds a pipe open, the wait for the output thread has no limit after cleanup.
- Reproduce: In a temporary copy of `output_with_limit`, give the helper a 500ms limit. Run a shell that starts `setsid /bin/sh -c 'exec sleep 30'`, waits for the child to record its PID, then exits 0. At 3.00s the parent was gone, the child was still running, and the helper had not returned. Only after the probe stopped the child did the helper report the timeout.
- Expected: The test fails within its time limit plus a short cleanup wait and leaves no running child, even when the parent exits first and a child in a new group holds a pipe open.

### lead-2 (P1) Snapshot receive calls have no time limit

- Kind: forced failure
- Where: `tests/loop_prompts.rs:127-130,348-376,553-562`; `tests/snapshots/loop/receive/take-accepted/recipe.json:1077-1084`.
- Problem: The snapshot test runs `receive` without the limit used in `tests/cli.rs`. Its wait for a process and its input and output have no time limit.
- Reproduce: In a copy, make the `receive` entry start `sleep 120`, record both PIDs, and wait for the child. Run `loop_prompts` with only the `receive/take-accepted` case. At 8.01s both processes were still running and the test was still waiting. The probe stopped them.
- Expected: A hanging `receive` call in a snapshot test fails after its test limit and leaves neither process running.

### lead-3 (P2) The test without dirname does not run Git

- Kind: normal use
- Where: `tests/cli.rs:32849-32888`.
- Problem: `Done when` 1 calls for a test that runs the real Git. The test writes a shell script named `git` that only saves its arguments, then checks that file. It proves the wrapper calls the script, not that it runs Git.
- Reproduce: Run `cargo test --quiet --locked --test cli receive_git_wrapper_runs_real_git_without_dirname -- --exact` or the `receive_git_wrapper` group. Read the only `git` in the test path besides the wrapper at `tests/cli.rs:32854-32860`.
- Expected: The test calls the installed Git on a `PATH` without `dirname` and checks success, Git output, and empty stderr. The separate probe with installed Git already passes.

## Verified claims

- Contract 1: The wrapper finds its own directory using shell expansion at `tests/cli.rs:32380-32420`. A probe with a link to installed Git on a `PATH` with no `dirname` got exit 0 and `git version 2.43.0`, with no stderr. The matching test in the suite uses a script, not Git; see `lead-3`.
- Contract 2: The three `receive_git_wrapper` tests passed. The checks at `tests/cli.rs:32893-32988` cover the self error and empty `PATH` fields. A probe got exit 126 and the exact error in 1ms with only the wrapper in `PATH`. A link to the wrapper gave the same error. A link followed by installed Git, a trailing empty field, and an empty `PATH` also worked as expected.
- Contract 3 and round 02 D1: The test at `tests/cli.rs:32993-33025` passed in 0.52s. It checks the error, elapsed time, and that the child stopped. A probe confirmed this result for a shell that exits 0 while a child in its group holds stdout open, and for a shell that waits for its child. The new group case fails; see `lead-1`.
- Contract 3 and round 02 D2: The direct receive calls in `tests/cli.rs` use `output_with_limit`; signal tests set a process group and use bounded waits. In a copy with 3s test limits, a forced `receive` hang made `loop_receive_state_dir_path_boundary`, `loop_receive_audit_only_signal_cleans_up_worktree_and_lock`, and `loop_receive_signal_during_take_cleans_up` fail in 3.24s, 3.23s, and 3.24s. Both recorded processes stopped each time. Snapshot receive calls still have no limit; see `lead-2`.
- The push timeout test `loop_receive_take_timeouts` passed in 5.36s. The push case at `tests/cli.rs:40754-40825` sets a 1s limit and checks elapsed time, the error, the child PID, the lock, the work dir, and the worktrees through `assert_clean`.
- Mutants: None added in round 03. Probes directly checked the new output wait and receive wait behavior, including the failures above. The wrapper and push test assertions did not change in this round.
- Contract 4: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` all exited 0. Each full test run had 573 passed and 1 ignored.
- The contract has no note IDs.

## Not verified

Tests and probes ran on Linux only. macOS and Windows were not run.

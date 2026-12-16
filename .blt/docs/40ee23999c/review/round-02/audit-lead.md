# Audit: B164, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `8034e6fd3f40`, untracked `e69de29bb2d1`. Only `tests/cli.rs` differs from its base. The probes did not change the worktree.

## Findings

### lead-1 (P1) The wait can hang after the parent exits

- Kind: forced failure
- Where: `tests/cli.rs:222-246`.
- Problem: When `try_wait` returns a status, the deadline stops. The test then waits for the output threads with no limit. A child that still holds a pipe open keeps the test waiting.
- Reproduce: Run the helper with a 1s limit and `/bin/sh -c 'sleep 120 & echo "$$ $!" > "$1"; exit 0' probe PID_FILE`. After 3.00s the shell was gone, `sleep` was still running, and the helper had not returned. Killing `sleep` from the probe made the helper return success.
- Expected: The deadline also covers the wait for output after the parent exits. The test fails on time and leaves no running child.

### lead-2 (P1) Some receive tests have no deadline

- Kind: forced failure
- Where: `tests/cli.rs:32624-32630,40978-40994`. Other direct waits include `tests/cli.rs:34127-34141,36765-36774`.
- Problem: The new limit only covers `Fork::receive`. Some tests run `receive_command` or `receive_command_in` and wait without a limit.
- Reproduce: In a copy, make `blt-loop receive` start `sleep 120`, write both PIDs, and wait for `sleep`. Set the test helper limit to 3s. Run `loop_receive_state_dir_path_boundary`: at 8.01s the test was still waiting and both processes were still running. With the same forced hang, `loop_receive_take_timeouts` failed in 3.24s and both processes stopped.
- Expected: Each receive test fails within its test deadline and stops the processes it started, including when the test sets its own command options.

## Verified claims

- Contract 1 and D4: `receive_git_wrapper_runs_real_git_without_dirname` checks the arguments and empty stderr at `tests/cli.rs:32828-32854`. A direct probe ran the installed Git with no `dirname` on `PATH`. The `basename` probe printed `basename: not found`, which the empty-stderr check rejects.
- Contract 2 and D2: The three `receive_git_wrapper` tests passed. The checks at `tests/cli.rs:32875-32879,32899-32951` assert the self-match result and cover trailing and empty `PATH` entries. A direct probe got code 126 and the expected error in 1ms with a wrapper-only `PATH`. It also checked a link to the wrapper and a link followed by real Git. Removing the trailing empty field made the real-Git case fail with code 126.
- Contract 3 and D1: A shell that stayed alive with a child failed at the 5s helper limit (5.03s); neither process was running after the failure. The 3s receive probe covered the same case through `Fork::receive`. The direct wait and the wait after the parent exits fail the contract; see `lead-1` and `lead-2`.
- D3: `loop_receive_take_timeouts` passed in 5.22s. It checks the push time, error, child, lock, state work dir, and worktrees at `tests/cli.rs:40646-40670,40717-40742`. A mutant in a copy added 3s to the push deadline in `src/loop/receive/exec.rs:326` and failed at the elapsed-time check with `4.007184541s`.
- Mutants: The push deadline mutant was caught. The wrapper and test wait points were checked by the probes above; no other mutant was needed.
- Contract 4: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, and `cargo package --locked --quiet` all passed. Each full test run had 572 passed and 1 ignored. `git diff --check` passed.
- The contract has no note IDs. `blt-loop status B164` showed no other auditor reports in round 02.

## Not verified

Tests and probes ran on Linux only.

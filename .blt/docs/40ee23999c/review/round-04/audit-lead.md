# Audit: B164, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `c19f3c723762`, untracked `e69de29bb2d1`. Only `tests/cli.rs` and `tests/loop_prompts.rs` differ from the base. The probes did not change them.

## Findings

### lead-1 (P1) A stuck process check blocks cleanup

- Kind: forced failure
- Where: `tests/cli.rs:105-106,193-199`; `tests/loop_prompts.rs:137-138,222-232`.
- Problem: Both stop functions wait for `ps` without a limit before they send the first signal. A stuck process check stops the test from reporting the timeout and leaves its child running.
- Reproduce: In a temp dir, run the unchanged `output_with_limit` and `run_call` functions with a 250ms limit and a child that sleeps. Put a `ps` script first in the test runner's `PATH` that records its PID and sleeps for 30s. At 2.00s, both runners were still waiting, and both their test child and `ps` were still running. The probe stopped them.
- Expected: A stuck process check does not stop the test from failing at its limit plus a short cleanup wait. The test child and the check tool stop.

### lead-2 (P1) A child in a new group can outlive the test

- Kind: forced failure
- Where: `tests/cli.rs:139-178,193-216,303`; `tests/loop_prompts.rs:177-216,222-246,322`.
- Problem: After the parent exits, cleanup cannot find a child in a new group unless it kept the environment tag. A child that clears its environment is missed. `receive` itself clears the audit agent's environment at `src/loop/receive/audit.rs:779-787`, and starts it in a new group through `src/loop/receive/exec.rs:179-183`.
- Reproduce: In a temp dir, run each unchanged wait function with a 250ms limit. Have the parent start `setsid env -i /bin/sleep 30`, record the child PID, and exit 0. The child holds the output pipes open. Each runner reported a timeout after 4.28s, but the child was still running. The probe stopped it. The same probe without `env -i` stopped the child in 0.29s.
- Expected: When the parent exits, the test still stops a child in a new group even if it did not keep the tag.

### lead-3 (P1) The real Git check can fail or hang before the wrapper runs

- Kind: normal use
- Where: `tests/cli.rs:32962-32983`.
- Problem: The test selects the first regular file named `git`, not the executable that normal `PATH` lookup finds. It also runs `git --version` with no limit before it starts the wrapper.
- Reproduce: Run `receive_git_wrapper_runs_real_git_without_dirname` with a directory that holds a non-executable `git` file first in `PATH`, then the normal path. The shell found `/usr/bin/git`, but the test panicked with `PermissionDenied` at line 32969. In a second run use an executable script first in `PATH` that calls installed Git for all commands except `--version`, where it sleeps. At 7.01s the test still waited for that call. The probe stopped it.
- Expected: Skip non-executable entries as normal Git lookup does. Limit both the direct Git check and the wrapper call. Keep the real Git result check and the path with no `dirname`.

## Verified claims

- `Done when` 1 and round 03 D3: The test at `tests/cli.rs:32959-33000` links installed Git, then checks success, the same version output, and empty stderr. The three `receive_git_wrapper` tests passed with the default path. An isolated wrapper probe got `git version 2.43.0`, no stderr, and exit 0 with a path that had no `dirname`. The test setup still has the two failures in `lead-3`.
- `Done when` 2: The wrapper uses shell expansion at `tests/cli.rs:32493-32495` and a file match at `tests/cli.rs:32513-32529`. The assertions at `tests/cli.rs:33019-33025,33046-33099` passed. A path with only the wrapper and a path with only a link to it both gave exit 126 and the exact self-match error in the probe. A link followed by installed Git gave exit 0.
- `Done when` 3 and round 03 D1: `output_with_limit_stops_child_that_keeps_stdout_open` passed in 1.08s. `tests/cli.rs:33137-33154` checks the error, elapsed time, and that the child stopped for the same-group and new-group cases. The isolated tagged case passed too. See `lead-1` and `lead-2` for gaps.
- `Done when` 3 and round 03 D2: `exec_call` uses `run_call` at `tests/loop_prompts.rs:641-657`. `run_call_stops_hanging_process_tree` passed in 1.12s; `tests/loop_prompts.rs:975-1002` checks both input paths. In a temp copy, the `receive/take-accepted` call with input ran a shell that waited for a child. At a 2s limit, the test failed with `receive/take-accepted: receive/take-accepted call 0: call did not finish within 2s`. Neither PID was still running. See `lead-1` and `lead-2` for gaps.
- `loop_receive_take_timeouts` passed in 5.28s. The push case at `tests/cli.rs:40883-40955` checks elapsed time, the error, and that the child stopped.
- `Done when` 4: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked` with a fresh `CARGO_TARGET_DIR`, `cargo +1.89 test --quiet --locked`, `cargo package --locked --quiet`, and `git diff --check` exited 0. Both full runs that passed had 574 passed and 1 ignored. The first default run used a cached test binary with a missing `/tmp/opencode/b164probe` source path; the fresh target did not have that failure.
- Mutants: None added. Direct probes covered the changed wrapper and timeout behavior; the text and the gates did not need mutants.
- The contract has no note IDs.

## Not verified

Tests and probes ran on Linux. The `ps eww` fallback, the Windows cleanup path, and cleanup of a real audit agent after its parent exits were not run.

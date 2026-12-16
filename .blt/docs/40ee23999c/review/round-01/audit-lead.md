# Audit: B164, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff bdb5e32e67cb untracked e69de29bb2d1`. The probes and mutants used new directories under the main checkout's ignored `tmp/`, outside the B164 worktree. `git status --short` still shows only the handed-off `tests/cli.rs` change in that worktree.

## Findings

### lead-1 (P2) A wrapper test can hang without a test limit

- Kind: forced failure
- Where: `tests/cli.rs:32677-32682,32699-32704,40459`.
- Problem: The two wrapper tests call `Command::output()` with no time limit. The push case uses the `receive` command's own limit. It does not limit the test wait if the command itself hangs. A return of the wrapper bug can hang the tests instead of failing them.
- Reproduce: Run the wrapper from `HEAD:tests/cli.rs` in a new directory with only that directory on `PATH`. The probe had to stop its process group at 0.3 seconds and captured 469 `dirname: not found` errors. The same call in the self test waits in `output()` before it can check the exit code.
- Expected: A test that runs a hanging wrapper or `receive` command fails within its own time limit and leaves no running test processes.

### lead-2 (P2) The wrapper skips a final empty PATH entry

- Kind: normal use
- Where: `tests/cli.rs:32201-32213`.
- Problem: A final empty `PATH` entry stands for the current directory. The shell split in `for d in $PATH` drops it before the loop can turn it into `.`. It also drops the sole entry in an empty `PATH`.
- Reproduce: Put the wrapper in `rbin`, put a link to the system Git in the current directory, and run the wrapper with `PATH="$rbin:"`. It exits 126 and says it found itself. With the same current directory, `/bin/sh -c 'git --version'` with only a missing directory and a trailing colon on `PATH` runs the real Git. In the wrapper directory, `PATH='' /bin/sh -c 'git --version'` instead returns the generic no-Git error (127).
- Expected: Search the current directory for these entries, as the shell does. Run the real Git when it is present. Report the self match when only the wrapper is present.

### lead-3 (P2) The push test does not check the time limit

- Kind: forced failure
- Where: `tests/cli.rs:40430,40459-40479`, `src/loop/receive/exec.rs:326-337`.
- Problem: The test checks the timeout error and that the child is gone, but not when the timeout took effect.
- Reproduce: In a copy, add three seconds to the deadline passed by `git_in_dir`. `cargo test --locked --quiet --test cli loop_receive_take_timeouts -- --exact` still passes. That test took 13.31 seconds in the copy and 5.32 seconds on the handoff.
- Expected: The test fails if the push deadline is extended past the configured limit. Keep the check that the child is gone.

### lead-4 (P2) The no-dirname test allows an outside tool for path lookup

- Kind: forced failure
- Where: `tests/cli.rs:32198,32664-32691`.
- Problem: The test checks the exit code and the arguments sent to a stand-in for Git. It only reads stderr when the exit code is not zero. It passes even when the wrapper calls a missing outside tool to find its path.
- Reproduce: In a copy, replace `own=${0%/*}` with `own=$(basename "$0")`. `basename` is not on the test's `PATH`; its error does not stop the self check or the Git call. `cargo test --locked --quiet --test cli receive_git_wrapper_runs_real_git_without_dirname -- --exact` still passes.
- Expected: The test detects the outside-tool error and proves that the wrapper runs the real Git without an outside tool for path lookup.

## Verified claims

- Point 1: The new no-dirname test passed at `tests/cli.rs:32664-32691`. A probe with only the wrapper directory and a link to Git 2.43.0 on `PATH` printed that Git's version, with no stderr. The wrapper uses shell path expansion at `tests/cli.rs:32198`. The M1 outside-tool mutant survived; see `lead-4`.
- Point 2: The self-only test passed at `tests/cli.rs:32696-32709`. A probe got exit 126 and the self-match error with the wrapper directory or a link to that wrapper. A later real Git was used when present. M2 changed `self=1` to `self=0`; the test failed at line 32705 (127 instead of 126). The probe also found the empty-entry case in `lead-2`.
- Point 3: `cargo test --test cli loop_receive_take_timeouts -- --exact --quiet` passed with the sleeping child. The assertions at `tests/cli.rs:40459-40481` check the error, the next step, the child PID, and cleanup. The M3 deadline mutant survived; see `lead-3`. The test wait itself is not bounded; see `lead-1`.
- Point 4: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `cargo +1.89 test --locked` passed. Each full run passed 571 tests (491 in `cli`) and ignored one. `cargo package --locked` and `git diff --check` also passed. No extra mutant for the gates; they are commands, not a behavior change.
- Files, checked by a probe: missing, unreadable and non-executable, and empty non-executable Git entries were skipped. A regular Git from outside the fixture worked. Symlinks and hard links back to the wrapper were found by file identity.
- Tool failure in the middle of a change, checked by a probe: Git's exit 129 and stderr for an invalid option passed through unchanged, with no new or removed fixture files. The push timeout test also checks no lock, temp work directory or extra Git worktree remains.
- Parallel work, checked by a probe: two wrapper calls at the same time returned the correct Git roots in different directories. Other loops and changes to `main` are not used here because the wrapper reads only its fixture, the command, and `PATH`.
- Repository, checked by a probe: nested checkouts reached the correct Git. The timeout test renames `rbin/git` to `git-real` before installing the hanging fixture. Submodules and long histories are not used here because path lookup does not read Git history or metadata.
- System, checked by a probe: Linux, Git 2.43.0, long paths (over 1,200 bytes), `dash`, and `bash`. No other OS, Git version, or file system that ignores case was used.
- Restart or stop, checked by a probe: a second run gave the same result with the same fixture. The old wrapper kept running until the probe stopped its process group. The new timeout case stopped the sleeping child on the handoff code.
- No contract note IDs were listed.

## Not verified

- Other Unix systems, other Git versions, and file systems that ignore case. Run the same wrapper and timeout tests there to check them.

# Audit: B204, round 08 (2)

## Verdict

accepted

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `bd0c745d8b0c`, untracked `e69de29bb2d1`. I read the worktree diff against HEAD `c80d774` in `/config/workspace/Billet-b204`. It changes `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`. Round 08 changes only `src/loop/session_state.rs:293-304` and the new test at `src/loop/session_state.rs:1167-1193`. `git diff --check` exit 0. Worktree status stayed the same. `blt show B204` lists no contract note IDs and the handoff `## Contract notes` is empty.

## Findings

None.

## Verified claims

- Round 07 D1 is fixed. In `src/loop/session_state.rs:293-304`, when an ancestor `dir` has no `.git`, `git_dir` calls `valid_git_dir(root, dir)` and returns `Known(dir)` if true. A bare SHA-256 store at the root is found before the parent SHA-1 `.git` store. After its `HEAD` moves aside, the store is invalid, the walk reaches the parent store, and the cache key changes. The new test `root_hash_follows_a_bare_store_inside_a_worktree` (`:1167-1193`) checks the hash against fresh `git hash-object --stdin` before and after moving `HEAD` aside, and checks the hashes differ.
- The 8 root hash tests pass on Linux: `cargo test --locked --quiet --bin blt-loop root_hash_follows` printed 8 passed, exit 0. This keeps the 7 older tests and adds the new test.
- New test fails on round-07 code: in a scratch copy I removed the new `valid_git_dir` branch and restored the round-07 `continue`. The new test failed at the check after the `HEAD` rename, exit 101: left `93646c8af33cb680`, right `971d7725aa9bb26b`. The handoff left and right values differ because the paths differ; the failure is confirmed.
- Mutant: in the scratch copy I replaced `valid_git_dir(root, dir)` with `dir.join("objects").is_dir()`, a check that drops the `HEAD` and `refs` conditions. `cargo test --locked --quiet --bin blt-loop root_hash_follows` failed only the new test at the check after the `HEAD` rename, exit 101: left `c67eaf00670e3f70`, right `1fcdbcc1f1f391a1`; the other 7 tests passed. The unchanged code passes all 8.
- Probe past the handoff: in the scratch copy, a bare SHA-256 store at an ancestor (`outer/bare` with root `outer/bare/deep`) inside a SHA-1 worktree gave `root_hash` equal to fresh `git hash-object --stdin` before and after moving the bare `HEAD` aside, and after changing the bare config object format to SHA-1. The probe passed, exit 0. With Git 2.43.0 shell probes, Git found a bare store in a parent directory from a subdirectory, preferred a valid `.git` over bare files in the same directory, preferred a valid Git file over bare files, and accepted a directory with `HEAD` only when `GIT_COMMON_DIR` pointed to a valid common dir. For an invalid `.git` with bare files, Git used the bare files and the code returns `Unknown`, so it skips the cache. These results match the code's store choice or make the code skip the cache.
- Handoff change and line claims match: `src/loop/session_state.rs:293-304` is the new branch; `src/loop/session_state.rs:1167-1193` is the new test; the round-03 to round-07 tests and validity code remain and pass.
- Previous decision rejected points stay closed: the round-06 parent-store test and the replaced-store, in-place config, common-dir and Git file tests pass in the 8-test run. `src/hold.rs:33-65` and `tests/cli.rs:66112-66125` keep the macOS zombie check and test: the test checks the live PID is true, waits for the child to become a zombie, and checks `pid_running` is false.
- Linux gates pass in `/config/workspace/Billet-b204`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 with unit 14, loop 82, cli 801 passed / 1 ignored, prompts 23; `cargo +1.89 test --locked --quiet` exit 0 with the same counts; `cargo package --locked --allow-dirty --quiet` exit 0; `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0.
- macOS logs: I read `tmp/remote/billet-mac-20261219-040024.log` and `tmp/remote/billet-mac-20261219-040826.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both show suite summaries all `ok`: unit 14, loop 83, cli 765 passed / 1 ignored, prompts 23, with no `FAILED`, `panicked` or `failures:` lines. Both show 30 matching `ok` results: the 8 root hash tests, `mac_pid_running_ignores_zombie_child`, the 16 `loop_engine_session_limit_*` tests, `loop_engine_failed_closer_start_releases_close_lock`, `loop_engine_gate_counts_round_once_at_limit`, `loop_engine_session_wait_takes_the_stop_block_that_is_being_written`, and the two named `loop_cruise_peak_hours_*` tests.
- Reports used: round 08 has no other auditor report. My report is the only round-08 report.

## Not verified

- I did not send code to billet-mac or rerun the macOS suite. The logs show the suite results but no script `exit:` line; exit 0 follows from the all-`ok` summaries and no failure lines.
- I did not run tests on Windows; only the Windows cross-target check ran.
- The shell probes ran on Linux with Git 2.43.0, not on macOS or Windows; the cache code is shared.

# Audit: B204, round 02 (2)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff a667221212da untracked e69de29bb2d1). The worktree `/config/workspace/Billet-b204` has 3 modified files: `src/hold.rs`, `src/loop/session_state.rs`, `tests/cli.rs`. `git status --short` shows only these files and no untracked work files. `git diff --check` exit 0. The diff has no new code comments. Main is `5981314` after base `c80d774`; its changes in `loop/*`, `src/loop/text.rs`, snapshots and two lines of `tests/cli.rs` at 51259 and 51405 do not overlap the B204 hunks.

## Findings

None.

## Verified claims

- Round 01 decision D1 (two full mac runs in a row with worktree changes): done. Logs `tmp/remote/billet-mac-20261218-221230.log` and `tmp/remote/billet-mac-20261218-222056.log` both have header `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both have `test result: ok` for all 7 suites: unit 14, loop 75, cli 765 passed / 1 ignored, prompts 23, and 0 failed or `FAILED`. Run 1 ends after cli 437.89 s plus prompts 60.96 s; run 2 starts 6 s after run 1 ends. Both logs include `test mac_pid_running_ignores_zombie_child ... ok` at lines 815 and 814.
- Round 01 decision D2 (macOS-only zombie test): done. `tests/cli.rs:66029-66077` has `#[cfg(target_os = "macos")]` helper `mac_process_status` and test `mac_pid_running_ignores_zombie_child`. The test asserts `pid_running` is true for `std::process::id()`, spawns `/usr/bin/true`, waits for `p_stat == 5`, asserts `pid_running` is false for the zombie child, then calls `child.wait()`. Targeted mac log `tmp/remote/billet-mac-20261218-220631.log`: 1 passed, 0 failed, exit 0. Mutant log `tmp/remote/billet-mac-20261218-220641.log` (same command, `SZOMB` return removed): `mac_pid_running_ignores_zombie_child ... FAILED`, panic at `tests/cli.rs:66075` on `assert!(!billet::hold::pid_running(zombie.as_bytes()))`. On Linux the test is not compiled; cli stays 801 passed / 1 ignored.
- Round 01 decision D3 (all four README gates in the handoff): done. `handoff.md` `Checks run` lists all four gates from `README.md:792-797` with exit 0. I ran all four in `/config/workspace/Billet-b204`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 with unit 14, loop 74, cli 801 passed / 1 ignored, prompts 23, 0 failed; `cargo +1.89 test --locked --quiet` exit 0 with the same counts.
- Contract `Do` (macOS liveness fix): code read at `src/hold.rs:33-65`. On macOS `pid_running` calls `sysctl(CTL_KERN, KERN_PROC, KERN_PROC_PID, pid)` with a 648 byte buffer and returns false when the call succeeds, `len >= 37` and `info[36] == SZOMB (5)`. The Linux `/proc/{pid}/stat` state check at lines 20-29 and the Windows branch are unchanged. The new mac test and logs 220631, 220641, 221230 and 222056 confirm this behavior. This offset 36 matches the handoff probe and the passing test.
- Contract `Do` (same value cache and no Linux/Windows result change): code read at `src/loop/session_state.rs:159-200`. `root_hash` has an in-process `OnceLock<Mutex<HashMap<PathBuf, String>>>` keyed by the canonical root path. `root_hash_uncached` is the old code; a failure returns `None` and is not cached. The value is the same on all systems. Probe: with a logging `git` wrapper first on `PATH`, Linux test `loop_engine_session_limit_waits_then_starts` passed (exit 0) and logged 35 `git hash-object --stdin` calls (round 01 counted 35 with the cache and 823 without it). The contract now allows a shared same-value cache.
- Contract `Do` (no change on Linux and Windows): `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` pass on Linux with the same counts as round 01. `cargo check --locked --tests --target x86_64-pc-windows-msvc` exit 0. The diff touches only the macOS branch in `src/hold.rs`, the shared cache, and test code.
- Linux `pid_running` probe: a Rust probe against the built library checked `pid_running` true for the live self process, false for a zombie child, false after reap, false for empty bytes, bad text and missing pid `999999`. All checks passed.
- Mutants: CP "macOS pid_running ignores zombies" has a new test, so I list mutant M1 (remove the `SZOMB` return). The mac log 220641 shows the test catches M1 at `tests/cli.rs:66075`; the branch and test are `cfg(target_os = "macos")`, so this mutant cannot run on Linux, and I did not rerun it on mac (see Not verified). CP "root_hash cache same value" has no new or changed test in this round; round 01 mutant M1 (fixed constant hash) was caught by `loop_report_counts_a_round_whose_only_session_still_runs`, and my wrapper probe shows the cache cuts spawns to 35 with the same test passing. CP "no change on Linux and Windows" is a scope point checked by the diff and gates. Text, document and gate points need no mutant.
- Round 01 findings: lead-1 closed by the contract change to worktree-changes runs and by D1; lead-2 closed by D2; lead-3 rejected by the person's contract change to allow the shared same-value cache; lead-4 closed by D3.

## Not verified

- The mac suite, the mac targeted test and the mac mutant were not rerun here (the repository is not sent off this machine without a request). The evidence is the logs in `tmp/remote/`: 220631, 220641, 221230 and 222056. A mac rerun would confirm them again.
- The mac log files do not hold the exit code; `tmp/remote-test.sh` prints `exit:` to the terminal, not to the log. Exit 0 for 220631, 221230 and 222056 and exit 101 for 220641 follow from the `test result: ok` / `FAILED` lines and cargo's failure code.
- Windows runtime tests, other git versions, long paths and case-insensitive file systems were not run. Only the Windows compile check and the Linux full suite were run here.

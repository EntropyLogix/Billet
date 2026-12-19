# Audit: B204, round 05 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `e554ec360db5`, untracked `e69de29bb2d1`. I read the diff from the merge base in `/config/workspace/Billet-b204`. It changes `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`. `git diff --check` passed. No contract note IDs were listed.

## Findings

### lead-1 (P1) The cache treats two Git store paths as one

- Kind: normal use
- Where: `src/loop/session_state.rs:260-263`, `281-298`
- Problem: Git keeps spaces at the end of a `gitdir:` target path. `git_link` drops them with `trim()`. It also replaces non-UTF-8 bytes with `from_utf8_lossy`. In both cases Git can open two distinct stores while the cache checks the same path. `root_hash` can return the old hash after Git has switched stores.
- Reproduce: On Linux with Git 2.43.0, use the round-05 test with SHA-1 and SHA-256 store paths that end in `store ` and `store  `. Point the same `GIT_DIR` Git file first at the SHA-1 store, then at the SHA-256 store. In a scratch copy the first check passed; after the rewrite the check at `src/loop/session_state.rs:1104` failed: cached `723d6bc10e5bcc7c`, fresh `ac7ef6254c21dc03`, exit 101. A Git-only check with `git init --separate-git-dir` also showed that Git itself writes and uses paths ending in a space. A second probe wrote raw Unix paths ending in `store\xff` and `store\xfe` into the Git file. Fresh Git changed hashes and the cache did not, exit 101.
- Expected: Use the same target as Git for valid paths, or do not use a cached value when the target is not known. In both probes, `root_hash` must change and match fresh `git hash-object --stdin` after the rewrite.

## Verified claims

- Round 04 D1: `resolve_git_file` follows a Git file in `GIT_DIR` for the paths in the new test. I ran `cargo test --locked --quiet --bin blt-loop root_hash_follows`; all four tests passed. The new test checks the first hash at line 1101, the fresh hash after retargeting at line 1104, and the change at line 1105. A separate probe changed the target config in place from SHA-1 to SHA-256 with an ordinary target path and no Git file edit; the cached and fresh results matched both times. D1 is still open for the valid paths in lead-1.
- Other round 04 decision points: the tests for a replaced store, an in-place config change and a `GIT_COMMON_DIR` config change passed in the same run. Each checks both values against fresh Git and checks that the hash changes. The older report 2 in round 02 has no findings to carry forward.
- Mutant: in a scratch copy I stopped `git_dir` from following the file by changing `Some(resolve_git_file(dir))` to `Some(dir)`. `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_in_git_dir` failed at line 1104, exit 101. The real test passes with the unchanged product code. I used probes for target config changes and the path cases in lead-1. The older tests and the macOS zombie test did not change in this round; no new mutant is needed for them. The prior macOS zombie mutant log `tmp/remote/billet-mac-20261218-220641.log` shows the expected failed false-result assertion.
- macOS cruise and liveness: the original `tmp/remote/billet-mac-20261218-201513.log` shows the free-place wait. Both new logs show all 16 session-limit tests, the other failing tests in the issue, and `mac_pid_running_ignores_zombie_child` passing. The test at `tests/cli.rs:66114-66127` checks a live PID, waits for the child to become a zombie, checks `pid_running` is false, then reaps it. `src/hold.rs:33-65` adds only the macOS check; the Linux and Windows liveness branches did not change.
- macOS gates: `tmp/remote/billet-mac-20261219-012550.log` and `tmp/remote/billet-mac-20261219-013352.log` each say `c80d774 + worktree changes` and `cargo test --locked`. All seven suite summaries are `ok`, including 79 loop tests and 765 CLI tests with one ignored. The first log was last written at 01:33:52 and the second run starts at 01:33:52. The script sends test output to the logs and prints `exit:` only to the terminal.
- Linux gates: I ran `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet`. All returned 0. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also returned 0. These results do not clear the same-value cache requirement in lead-1.
- I used round-05 report 2. It has no numbered findings. Its checks apply to the paths it tested; the two probes above do not support its `accepted` verdict. No other non-lead report was in progress.

## Not verified

- I read both macOS logs but did not send code to billet-mac or rerun the suites there. The logs do not contain the script's exit line. I did not time the original macOS startup again to separate the effect of cached Git calls from the test wait changes.
- Windows runtime and the path probes on macOS and Windows were not run. The two failures above were reproduced on Linux.

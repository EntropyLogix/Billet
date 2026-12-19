# Audit: B204, round 04 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` reports a match with the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `0df9c4120040`, untracked `e69de29bb2d1`. I read the diff in `/config/workspace/Billet-b204` against `c80d774`; only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs` changed. `git diff --check` exit 0. No code comments were added. No other auditor report exists for round 04; the only round-04 report is this lead report. The round-04 handoff has an empty `Contract notes` section and the issue lists no contract note IDs, so no ID is missing.

## Findings

### lead-1 (P2) The cache key ignores the store reached by a Git file in `GIT_DIR`

- Kind: rare system
- Where: `src/loop/session_state.rs:260-263` (`git_dir`), `src/loop/session_state.rs:304-338` (`append_store`)
- Problem: Git accepts `GIT_DIR` as a path to a Git file (`gitdir: ...`) and reads the store at its target. `git_dir` returns the `GIT_DIR` value without `git_link`, so `append_store` records the Git file type and `dev`/`ino` and reads `config` at `<file>/config`, which is missing. It does not include the Git file content or the target store config. If the file is rewritten in place to point at a SHA-256 store (same inode), or the target config changes in place, the key stays the same and `root_hash` returns the old SHA-1 hash. A fresh `git hash-object --stdin` returns the new SHA-256 hash.
- Reproduce: In a copy of the worktree under `tmp/`, add a probe test to `src/loop/session_state.rs` that makes two repositories, one SHA-1 and one SHA-256, and a Git file at `root/gitfile` that points to the SHA-1 `.git`. Set `GIT_DIR` to that file. Call `root_hash(&root)` and `fresh_root_hash(&root)`: both returned `5525409cbb1ed292`. Rewrite the same Git file in place to point to the SHA-256 `.git` (the file inode stays the same). Call both functions again: `root_hash` returned `5525409cbb1ed292`, fresh returned `4b00b9288a373f79`; the `assert_eq!(after, fresh_after)` failed. The values depend on the temp path. A shell probe with git 2.43.0 also showed `GIT_DIR=<gitfile> git hash-object --stdin` returns the SHA-256 value after the retarget.
- Expected: After the Git file target or its target store config changes, `root_hash` returns the same value as fresh `git hash-object --stdin` on the canonical path at the time of the call.

## Verified claims

- Round 03 D1, common store in `GIT_COMMON_DIR`: `src/loop/session_state.rs:233-238` adds the store at the `GIT_COMMON_DIR` path and the new test `root_hash_follows_a_common_dir_config_change` at `src/loop/session_state.rs:1034-1084` passes. I ran `cargo test --locked --bin blt-loop root_hash_follows -- --nocapture` in a copy of the worktree: 3 passed, exit 0. Mutant M2 (drop the env `GIT_COMMON_DIR` store append) makes the common dir test fail: 1 failed, exit 101. The fix holds for a directory path; the Git file path in `GIT_DIR` is lead-1.
- Round 03 D2, config-only cache invalidation test: `root_hash_follows_an_in_place_config_change` at `src/loop/session_state.rs:1012-1031` passes in the same 3-test run. Mutant M1 (remove the `config`/`config.worktree` block at `src/loop/session_state.rs:328-338`) makes the in-place config test fail: 1 failed, exit 101; the common dir test also fails.
- Round 03 rejected points: the replaced-store test at `src/loop/session_state.rs:985-1009` passes in the same 3-test run; round 02 report 2 has no numbered findings; round 02 lead finding lead-1 for a replaced `.git` directory is fixed; the macOS zombie fix and test are unchanged from round 02 and pass in both macOS logs.
- Done when, two full macOS runs in a row: logs `tmp/remote/billet-mac-20261219-005512.log` and `tmp/remote/billet-mac-20261219-010316.log` have header `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both have seven suite summaries, all `ok` with 0 failed: unit 14, loop 78, cli 765 passed / 1 ignored, prompts 23; no `FAILED`, `panicked` or `error:` lines. Both logs show `root_hash_follows_an_in_place_config_change`, `root_hash_follows_a_replaced_git_store`, `root_hash_follows_a_common_dir_config_change`, `mac_pid_running_ignores_zombie_child` and all 16 `loop_engine_session_limit_*` tests `ok`; the other tests named in the issue are `ok` too. Log 1 mtime is 01:03:16 and log 2 starts at 01:03:16 and ends at 01:11:17, so both runs are in a row. The log files do not hold the script `exit:` line (the script prints it to the terminal); exit 0 follows from all suite summaries being `ok` and no failure lines. I did not rerun the macOS suite; the repository is not sent off this machine without a request.
- Done when, all four README gates on Linux: I ran them in `/config/workspace/Billet-b204`. `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 77, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. This matches the handoff and the README block at `README.md:793-796`. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also exit 0.
- Do, Linux and Windows results unchanged: `src/hold.rs:33-65` is the same macOS-only zombie check as round 02; the Linux suite counts match the handoff (loop 77 is round 03's 75 plus the two new unit tests); the Windows compile check passes. The shared cache key changes are allowed on all systems only if the value stays the same; lead-1 is a case where it does not.
- Mutants: M1 removes the `config`/`config.worktree` contents block in `append_store` in a copy under `tmp/`; the in-place config test and common dir test fail (1 failed each, exit 101). M2 drops the env `GIT_COMMON_DIR` store append; the common dir test fails (1 failed, exit 101). Both tests catch their mutant. The macOS zombie point and test are unchanged from round 02, cannot run on Linux, and their round 02 evidence is recorded. The Linux/Windows gate points and text/config points need no mutant. The Git file probe is a direct probe, not a mutant.
- Round 04 handoff changes and scope: `src/loop/session_state.rs:192-258` adds the common dir at the env `GIT_COMMON_DIR` path and the inline `GIT_CONFIG_*` values to the key; `src/loop/session_state.rs:1012-1084` adds the two tests; `src/hold.rs` and `tests/cli.rs` are unchanged from round 03. No contract note IDs exist in the issue or the handoff.

## Not verified

- The full macOS suite and targeted macOS test were not rerun here; the evidence is the local logs named above. The log files do not hold the script exit code, so exit 0 follows from the suite summaries and the absence of failure lines.
- Windows runtime tests, other Git versions, long paths and case-insensitive file systems were not run. Only the Windows compile check and the Linux full suite were run here.
- The `GIT_DIR` Git file probe was run on Linux with git 2.43.0; I did not test it on macOS or Windows. The cache key and Git file handling are shared code.

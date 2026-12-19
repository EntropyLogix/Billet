# Audit: B204, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` reports a match with the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `7982d586fa5f`, untracked `e69de29bb2d1`. I read the diff from the merge base `c80d774` in `/config/workspace/Billet-b204`; only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs` changed. No code comments were added. `git diff --check` passed. No other auditor report exists for round 03; the only round-03 report is this lead report in progress.

## Findings

### lead-1 (P2) The cache ignores the store named by the `GIT_COMMON_DIR` environment value

- Kind: rare system
- Where: `src/loop/session_state.rs:192-277` (`git_store`, `git_dir`, `common_dir`, `append_store`)
- Problem: With `GIT_DIR` and `GIT_COMMON_DIR` set, Git reads the repository format from the config in the common dir. `git_store` adds only the environment value strings, then appends the store at `GIT_DIR` and the store named by the `commondir` file inside it. It does not append the identity or config contents of the path named by `GIT_COMMON_DIR`. If the config in that common store changes from SHA-1 to SHA-256 at the same path, the cache key stays the same and `root_hash` returns the old hash. A fresh `git hash-object --stdin` returns the new hash. The contract allows a shared cache only if it gives the same value; the old code gets the new hash.
- Reproduce: In a copy of the worktree, add a probe test in `src/loop/session_state.rs` that runs `git init -q --object-format=sha1` in one temp dir and `git init -q --object-format=sha256` in another. Write the common `.git/config` as a SHA-1 config (`repositoryformatversion = 0`, `bare = false`). Set `GIT_DIR` to the first `.git` and `GIT_COMMON_DIR` to the second `.git`. Call `root_hash` on the canonical first path: it equals fresh `git hash-object --stdin` (SHA-1). Rewrite the common `.git/config` with `repositoryformatversion = 1` and `[extensions] objectformat = sha256`. Call both functions again: `root_hash` returned `ce29f0561f3ed277`; fresh `git hash-object --stdin` returned `5cd6fceda028902f`. The values depend on the temp path. `GIT_DIR=... GIT_COMMON_DIR=... git hash-object --stdin` in a shell agrees with the fresh value before and after the config change.
- Expected: After the common store config changes, `root_hash` returns the same value as fresh `git hash-object --stdin` on the canonical path at the time of the call.

### lead-2 (P2) The new replacement test does not catch a cache key without config contents

- Kind: rare system
- Where: `src/loop/session_state.rs:958-982` (test), `src/loop/session_state.rs:301-311` (`append_store`)
- Problem: `root_hash_follows_a_replaced_git_store` moves `.git` away and creates a new `.git` at the same path, so the `.git` inode changes. A mutant that stops adding the `config` and `config.worktree` contents in `append_store` still passes this test. In that mutant, a format change by a config edit in the same `.git` directory gives a stale cached hash. The current code includes the config contents and passes the in-place config probe, but no test fails if that check is removed.
- Reproduce: In a copy of the worktree, remove the `for name in ["config", "config.worktree"]` block at `src/loop/session_state.rs:301-311`. Run `cargo test --locked root_hash_follows_a_replaced_git_store`: exit 0, 1 passed. Run a probe that calls `root_hash` in a SHA-1 repo, edits `.git/config` in place to `repositoryformatversion = 1` with `[extensions] objectformat = sha256` (the `.git` directory inode stays the same), and calls `root_hash` again: it fails `assert_eq!(after, fresh_root_hash(&root))` with `left: "68522a2a4441329c"`, `right: "0d49fa45b46a6221"`. The same probe passes on the unmodified copy.
- Expected: A unit test changes the repository format by a config edit in the same `.git` directory after a cached `root_hash`, checks that the second value equals fresh `git hash-object --stdin` and differs from the first, and fails when the config contents check is removed.

## Verified claims

- Code state: the diff matches the handoff; only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs` changed from `c80d774`; no untracked work files; `git diff --check` exit 0; no added comments.
- Round 02 D1, replaced Git store at the same path: `src/loop/session_state.rs:958-982` creates a SHA-1 repo, calls `root_hash`, moves `.git` out, creates a SHA-256 repo at the same path, calls `root_hash` again and asserts both values equal fresh `git hash-object --stdin` and differ. I ran `cargo test --locked --quiet root_hash_follows_a_replaced_git_store` in `/config/workspace/Billet-b204`: 1 passed, exit 0. The config-only and `GIT_COMMON_DIR` cases fail or escape the test; see lead-1 and lead-2.
- Done when, two full macOS runs in a row: logs `tmp/remote/billet-mac-20261219-002200.log` and `tmp/remote/billet-mac-20261219-003006.log` have header `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both have seven suite summaries, all `ok`: unit 14, loop 76, cli 765 passed / 1 ignored, prompts 23, and no `FAILED` or `error:` lines. Both include `root_hash_follows_a_replaced_git_store ... ok`, `mac_pid_running_ignores_zombie_child ... ok`, all 16 `loop_engine_session_limit_*` tests ok, and all 18 test names from the issue log. Log 1 has mtime `00:30:06`, log 2 filename `00:30:06` and mtime `00:38:11`, so both runs are in a row; the exact 6 s gap in the handoff is not confirmable from the logs, but the sequence is. I did not rerun the macOS suite; the repository is not sent off this machine without a request.
- Targeted macOS log `tmp/remote/billet-mac-20261219-002119.log`: 16 passed, 0 failed, 750 filtered out, 30.79 s; `loop_engine_session_limit` tests all pass.
- Done when, all four README gates on Linux: I ran all four in `/config/workspace/Billet-b204`. `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` (with quiet output) exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 75, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. This matches the handoff and the README block at `README.md:793-796`. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also exit 0.
- Round 02 D2, macOS zombie check and test: `src/hold.rs:33-65` and `tests/cli.rs:66077-66130` are unchanged from round 02. Both full macOS logs show the mac-only test passes. The diff keeps Linux and Windows branches unchanged.
- Handoff changes and scope: `src/loop/session_state.rs:164-190` computes the cache key from `git_store` and calls `root_hash_uncached` on a miss; `root_hash_uncached` is the old `git hash-object --stdin` code. `tests/cli.rs:13945-13977` adds `cruise_wait_until_parts` and keeps `cruise_wait_until`. The session-limit tests listed in the handoff poll with `cruise_wait_until` or `work_wait_until`; `keeps_unreadable_session_counted` also polls, which the handoff summary covers but its list does not name (no behavior issue found). Linux results match the handoff; the new unit test accounts for loop 75 vs 74 before.
- Mutants: M1 removes the `config`/`config.worktree` contents block in `append_store` in a copy under `tmp/`; running only `cargo test --locked --quiet root_hash_follows_a_replaced_git_store` passes (1 passed, exit 0), so the test does not catch M1; lead-2. The in-place config probe fails on M1 and passes on the unmodified copy. The `GIT_COMMON_DIR` bug is a direct probe on the unmodified copy; see lead-1. Round 02's macOS zombie mutant is unchanged and cannot run on Linux; it is recorded in the round-02 evidence. The polling and helper changes are test-only; the platform scope and gate points need no mutant.
- Round 02 reports and decision: report 2 (`accepted`) has no numbered findings; its D1/D2/D3 checks hold for the replaced-store case, the macOS zombie test and the Linux gates. Round 02 lead report lead-1 is fixed for a replaced `.git` directory; the env common dir and config-only cases remain in lead-1 and lead-2. No contract notes IDs are listed in `.blt/docs/3a75d563d5/review/round-03/handoff.md` or `blt show B204`.

## Not verified

- The full macOS suite and targeted macOS test were not rerun here; the evidence is the local logs named above. The log files do not hold the script exit code; exit 0 follows from every suite summary being `ok` and no `FAILED` lines.
- Windows runtime tests, other Git versions, long paths and case-insensitive file systems were not run. Only the Windows compile check and the Linux full suite were run here.
- The `GIT_COMMON_DIR` probe was run on Linux in a copy; I did not test it on macOS or Windows. The cache key and Git config handling are shared code.

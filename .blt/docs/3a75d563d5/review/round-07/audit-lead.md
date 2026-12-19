# Audit: B204, round 07 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `77b3f6a95444`, untracked `e69de29bb2d1`. I read the worktree diff from its merge base in `/config/workspace/Billet-b204`. It changes `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`. `git diff --check` passed. The worktree status stayed the same. `blt show B204` lists no contract note IDs and the handoff `## Contract notes` is empty.

## Findings

### lead-1 (P1) The cache key uses a parent store while Git uses a bare store at the root

- Kind: forced failure
- Where: `src/loop/session_state.rs:293-323` (the ancestor `.git` loop runs before the bare-root check at `:320`); `root_hash` and `git_store` at `:164-265`; the engine uses the hash at `src/loop/engine.rs:49`.
- Problem: `git_dir` checks `.git` in every ancestor before it checks whether the root itself is a bare store. In a bare repo inside another repo's worktree, Git uses the inner bare store, but `git_store` records the outer worktree store. If the inner bare store stops being valid, Git falls back to the outer store. The cache key is still the outer store key, so `root_hash` returns the old hash.
- Reproduce: In a scratch copy, add a unit probe next to the root hash tests. Run `git init --object-format=sha1` in an outer directory and `git init --bare --object-format=sha256` in `outer/bare`. Call `root_hash` for the canonical `outer/bare` path and compare it with fresh `git hash-object --stdin`; they match. Move `outer/bare/HEAD` to `outer/bare/HEAD.saved` and compare `root_hash` with fresh `git hash-object --stdin` again in the same process. `cargo test --locked --quiet --bin blt-loop lead_probe_bare_inside_worktree_loses_head` exited 101 at the second assertion: left `0c4c90c3a7e1af02` (cached old hash), right `e96c4b3c805b4a1b` (fresh outer SHA-1 hash). A Git 2.43.0 probe in the bare directory gave a SHA-256 hash from `git hash-object --stdin` before the rename and a SHA-1 hash after it.
- Expected: After Git changes stores, `root_hash` matches fresh `git hash-object --stdin` for the same path. Check the root as a bare store before ancestor `.git` directories, or do not use a cached hash when the cache cannot tell which store Git will use.

## Verified claims

- Round 06 D1 for an inner `.git` store is fixed. The new test `root_hash_follows_a_parent_store_after_inner_head_removed` (`src/loop/session_state.rs:1139-1164`) checks both reads against fresh `git hash-object --stdin` and that the values differ. `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 7 tests on the current worktree. With the round-06 `git_dir` (no `valid_git_dir` or `valid_head` check, as the round-06 handoff describes) in a scratch copy, the same test failed at the second assertion, exit 101: left `b74166753375bbec`, right `4f8b209050ac007f`. lead-1 is a different store fallback case and stays open.
- The new validity code matches Git in probes with Git 2.43.0. `valid_git_dir` (`src/loop/session_state.rs:353-371`) checks `HEAD` with `valid_head` (`:326-351`), the common dir from `GIT_COMMON_DIR` or `commondir`, `objects` from `GIT_OBJECT_DIRECTORY` or the common dir, and `refs`. A HEAD `ref: refs/heads/master` without a space after `ref:` was still accepted by Git; a `zzzz...` token was rejected by Git and made it fall back to the outer store. Removing the inner `refs` or `objects` directory also made Git fall back to the outer store. The code rejects all these invalid stores and skips the cache.
- Mutant: in a scratch copy I changed `valid_git_dir` to accept a missing `HEAD` (`if head.exists() && !valid_head(&head)`). `cargo test --locked --quiet --bin blt-loop root_hash_follows` failed only `root_hash_follows_a_parent_store_after_inner_head_removed` at `:1163`, exit 101: left `fd6cb91eccd976e3`, right `2bc320df8381422e`; the other 6 tests passed. The unchanged code passes all 7 tests. This mutant is for the changed test point and is not the old bug: it still rejects an invalid `HEAD` when the file exists.
- Points without mutants: the macOS zombie check, the free-place fix and the earlier root hash tests did not change this round, so their prior evidence covers them. lead-1 was found and checked by a probe.
- Linux gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 with unit 14, loop 81, cli 801 passed / 1 ignored, prompts 23; `cargo +1.89 test --locked --quiet` exit 0 with the same counts; `cargo package --locked --allow-dirty --quiet` exit 0; `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0.
- macOS logs: I read `tmp/remote/billet-mac-20261219-032819.log` and `tmp/remote/billet-mac-20261219-033626.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both show all suite summaries `ok`: unit 14, loop 82, cli 765 passed / 1 ignored, prompts 23. Both show the new test, all 7 root hash tests, `mac_pid_running_ignores_zombie_child` and the tests named in the issue as `ok`.
- Reports used: round 07 has no other auditor report. My report is the only one.

## Not verified

- I did not send code to billet-mac or rerun the macOS suite. The logs contain the suite results but no script `exit:` line; the script prints that line only to its terminal.
- I did not run the tests on Windows; only the Windows cross-target check ran.
- I did not run the probes on macOS; lead-1 was reproduced on Linux.
- Worktree changes are not committed, so I could not diff this round against a saved round-06 source tree. I rebuilt the round-06 `git_dir` from the round-06 handoff for the fail-on-round-06 check.

# Audit: B204, round 06 (lead)

## Verdict

changes needed

## Code state

Handoff matches: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `3174edc344a5`, untracked `e69de29bb2d1`. I read the worktree diff from its merge base. `git diff --check` passed. Worktree status stayed the same. `blt show B204` lists no contract note IDs.

## Findings

### lead-1 (P1) The cache holds the old hash when Git falls back to a parent store

- Kind: forced failure.
- Where: `src/loop/session_state.rs:164-179`, `277-299`, `360-395`.
- Problem: The cache takes the first `.git` directory even if Git no longer sees it as a store. The key does not change when that directory loses `HEAD`. Git can select a different store and hash format, but `root_hash` keeps the old value. The engine uses this hash to name its state directory (`src/loop/engine.rs:49`).
- Reproduce: In a scratch copy, add a unit probe next to `root_hash_follows_a_replaced_git_store`. Run `git init --object-format=sha1` in an outer directory and `git init --object-format=sha256` in an inner directory. Call `root_hash` for the canonical inner path; it matches `fresh_root_hash`. Move `inner/.git/HEAD` to `inner/.git/HEAD.saved` without touching the config or replacing `.git`. In the same process, compare `root_hash` with `fresh_root_hash` again. `cargo test --locked --quiet --bin blt-loop lead_probe_inner_git_store_loses_head` exited 101: cached `2fdc9e53456a3a11`, fresh `1a1cdae4dfa61a81`. A separate `git rev-parse --show-toplevel --show-object-format` probe confirmed Git 2.43.0 changed from the inner SHA-256 store to the outer SHA-1 store.
- Expected: After Git changes stores, `root_hash` matches a fresh `git hash-object --stdin` for the same path. If the cache cannot tell which store Git will use, do not use a cached hash.

## Verified claims

- Round 05 D1 passes. `src/loop/session_state.rs:302-358` keeps path bytes on Unix and drops only final CR and LF. With Git 2.43.0, a relative Git file target ending in a space and followed by `\r\n\r\n` picked the SHA-256 store. With a NUL followed by extra bytes, Git still found the store; a scratch test using that file form passed both retarget cases on current code, which skips the cache for a NUL (`:313-322`, `:247-260`, `:164-195`).
- `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed all six tests. I put the two new tests in the saved round-05 source (`tmp/b204probe/session_state.round05.rs`) in a scratch copy. Both failed at the fresh hash check after retargeting, as claimed. The hash text depends on the scratch path.
- Mutant for the two new tests: use the unchanged `GIT_DIR` file's store key instead of the resolved target's key, but still parse the path and look up its common dir. Both new tests failed at the after-retarget check (`src/loop/session_state.rs:1232`, `1280`). The earlier cache tests and macOS process tests did not change this round. No mutant for the NUL case or the store fallback finding; I ran direct probes for both. Scratch copies and probes were removed.
- Linux passed `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo package --locked --allow-dirty --quiet`. Plain `cargo package --locked --quiet` refused the uncommitted files as reported. `cargo +1.89 test --locked --quiet` also passed. Both full Linux test runs gave 14 unit, 80 loop, 801 CLI and 23 prompt passes, with one CLI test ignored. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` passed.
- Both final logs (`tmp/remote/billet-mac-20261219-024117.log` and `tmp/remote/billet-mac-20261219-024919.log`) show `c80d774 + worktree changes`, `cargo test --locked`, and no failures: 14 unit, 81 loop, 765 CLI and 23 prompt passes, with one CLI test ignored. Both show the six cache tests and the former free-place failures passing. `tests/cli.rs:66114-66125` checks that the current PID is live, waits for the uncollected child to become a zombie, checks that `pid_running` says it is not live, then collects it. That macOS-only test passed in both logs. Earlier timing failures match the cases listed in B207 and passed in the last two logs.
- I used round-06 report 2. It has no numbered findings. Its passing checks agree with mine for D1 and the gates; they do not cover lead-1.

## Not verified

- I did not send code or rerun on `billet-mac`. The saved logs show the full test results, not the terminal's `exit: 0` line. I did not check the macOS file system error code for non-UTF-8 names or repeat the five isolated timing runs.
- I checked that Windows builds the tests, but did not run them on Windows. The macOS liveness check is gated in `src/hold.rs:33-65`; the shared cache is not.

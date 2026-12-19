# Handoff: B204, round 09

## Summary

Round 09 fixes round 08 D1. `git_store` now adds the Git config files outside the store to the cache key: `GIT_CONFIG_GLOBAL` or the default global files, `GIT_CONFIG_SYSTEM` or default system paths, `GIT_CONFIG`, and files named by `include.path` and `includeIf.*.path`. Local store config now also follows include paths. If a config file cannot be read or an include path cannot be resolved, `git_store` returns `None`, so `root_hash` does not reuse a cached value. A new test changes `safe.bareRepository` from `all` to `explicit` in `GIT_CONFIG_GLOBAL` in one process and checks both hashes against fresh Git. The test fails on the round-08 code. Two full macOS runs in a row and all four Linux README gates pass.

## Changes

- `src/loop/session_state.rs:244-246`, `:282-322`: `git_store` calls `append_git_config` and returns `None` when config cannot be read. `append_git_config` adds content and paths for `GIT_CONFIG_GLOBAL` or default global files, `GIT_CONFIG_SYSTEM` or default system paths, and `GIT_CONFIG`.
- `src/loop/session_state.rs:351-589`: `append_config_file` adds config bytes and follows include paths. `config_include_paths` and `parse_config_line` read `include` and `includeIf` path entries, including entries on the same line as the section header. Cycles, depth over 10, unreadable files, or unresolved paths make the cache skip.
- `src/loop/session_state.rs:755-788`: `append_store` uses `append_config_file` for `config` and `config.worktree` and returns `false` on a config error.
- `src/loop/session_state.rs:1515-1572`: add `root_hash_follows_a_global_config_change`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Git settings changes make the cache return the same value as fresh Git | `src/loop/session_state.rs:244-246` adds external config files to the key; `:282-322` reads `GIT_CONFIG_GLOBAL` or default global files, `GIT_CONFIG_SYSTEM` or default system paths, and `GIT_CONFIG`. `:351-589` appends config bytes and included files. `:755-788` does the same for store config. `:417-589` returns `None` when an include cannot be read or parsed, so `root_hash` skips the cache. |
| D1: new test in one process from bare SHA-256 with `safe.bareRepository = all` to `explicit` | `root_hash_follows_a_global_config_change` (`src/loop/session_state.rs:1515-1572`). The child calls `root_hash`, checks it against fresh `git hash-object --stdin` on the canonical root bytes, writes `bareRepository = explicit` to the same `GIT_CONFIG_GLOBAL` file, calls `root_hash` again, checks it against fresh Git, and checks the hashes differ. It passed on Linux and in both macOS logs. |
| D1: new test fails on round-08 code | Ran `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_global_config_change` before the cache change: exit 101, assertion failed, left `83cd9e7cd47c6582`, right `3fcde3704a6b11fa`. |
| D1: keep the 8 store tests | `cargo test --locked --quiet --bin blt-loop root_hash_follows`: 9 passed, exit 0. The 9 are the 8 older store tests and the new global config test. |
| D1: include path handling | Scratch child probes changed a relative `include.path` target and a same-line `[include] path` target in one process; both `root_hash` calls matched fresh Git and differed. |
| Do: macOS liveness fix and zombie test stay | `src/hold.rs` and `tests/cli.rs` are unchanged this round. Both macOS logs show `mac_pid_running_ignores_zombie_child ... ok`. |
| Done when: two full macOS worktree runs in a row | Logs `tmp/remote/billet-mac-20261219-050348.log` and `tmp/remote/billet-mac-20261219-051149.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`; both runs printed `exit: 0`. Suite results: unit 14, loop 84, cli 765 passed / 1 ignored, prompts 23, all 0 failed in both logs. Both logs show `root_hash_follows_a_global_config_change ... ok`. |
| Done when: all four README gates pass on Linux | `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0. `cargo test --locked --quiet` exit 0: unit 14, loop 83, cli 801 passed / 1 ignored, prompts 23. `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check` (Linux): exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` (Linux): exit 0.
- `cargo test --locked --quiet` (Linux): exit 0; unit 14, loop 83, cli 801 passed / 1 ignored, prompts 23.
- `cargo +1.89 test --locked --quiet` (Linux): exit 0; the same counts.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet`: exit 0.
- `cargo test --locked --quiet --bin blt-loop root_hash_follows`: 9 passed.
- New test before the fix: `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_global_config_change`, exit 101.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` run 1: exit 0; log `tmp/remote/billet-mac-20261219-050348.log`.
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` run 2: exit 0; log `tmp/remote/billet-mac-20261219-051149.log`.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b204
Branch: b204-fix-cruise-on-macos-a-new-run-waits-for-a-free-place-with-no-session-running
Fingerprint: HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff b5bb4acd8b42 untracked e69de29bb2d1
Change: 999c76d1e23532ed29df0acfaf13a243eae65d9b
Change base: c80d774f70bb030e27e7a8f0f4827c5bda61333a
Change tree: 86c395e366d736c2cb951382185dabbaac908896

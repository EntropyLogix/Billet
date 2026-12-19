# Audit: B204, round 09 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `b5bb4acd8b42`, untracked `e69de29bb2d1`. I read the worktree diff against HEAD `c80d774` in `/config/workspace/Billet-b204`. It changes `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`. Round 09 changes `src/loop/session_state.rs` and adds the global config test. `git diff --check` exit 0. Worktree status stayed the same. `blt show B204` has no contract note IDs and the handoff `## Contract notes` is empty.

## Findings

None.

## Verified claims

- Round 08 D1 is fixed. `src/loop/session_state.rs:244-246` calls `append_git_config` in `git_store` and returns `None` when it fails. `:282-322` adds `GIT_CONFIG_GLOBAL` or default XDG and home global files, `GIT_CONFIG_SYSTEM` or default system paths, and `GIT_CONFIG`. `:351-392` adds the file path, length and bytes, and follows includes from `:417-588`; cycles, depth over 10, unreadable files and unresolved paths return `false` or `None`, so `git_store` returns `None` and `root_hash` at `:164-199` skips the cache lookup and insert. `append_store` at `:755-787` uses the same function for `config` and `config.worktree`. The handoff line ranges match the code.
- The new test `root_hash_follows_a_global_config_change` (`src/loop/session_state.rs:1515-1572`) spawns a child process with a bare SHA-256 root and a `GIT_CONFIG_GLOBAL` file. It checks `root_hash` against fresh `git hash-object --stdin` before and after changing `safe.bareRepository` from `all` to `explicit`, and checks the hashes differ.
- 9 root hash tests pass on Linux: `cargo test --locked --quiet --bin blt-loop root_hash_follows` printed 9 passed, exit 0. They are the 8 store tests added up to round 08 and the new global config test.
- New test fails on reconstructed round-08 code: in a scratch copy of the worktree in the project tmp directory (deleted at the end), I removed the `append_git_config` call from `git_store`. `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_global_config_change` exited 101 at the after-change assertion: left `fc44cc223e72626e`, right `91943db30cf0c515`. The test paths are per process, so the hashes differ from the handoff values; the failure is confirmed.
- Mutant: in the same scratch copy I replaced `path_from_env("GIT_CONFIG_GLOBAL")` with `None::<PathBuf>` in `append_git_config`, which drops the new env override branch. `cargo test --locked --quiet --bin blt-loop root_hash_follows` printed 8 passed and 1 failed: `root_hash_follows_a_global_config_change` failed at the after-change check (`:1525`), exit 101. The tests catch this mutant. Points without mutants: the include path and config error points have probe or code-read evidence, not a changed test; the older store and zombie points have older tests and probes and their code is unchanged.
- Probe past the handoff: in the scratch copy I added a temporary test with child processes for relative `include.path`, same-line `[include] path`, default `$HOME/.gitconfig`, and `GIT_CONFIG_SYSTEM`. In each case `root_hash` matched fresh Git before and after changing `safe.bareRepository` from `all` to `explicit`, and the two hashes differed. It passed, exit 0. This confirms the handoff include probe and covers the default global and system paths.
- Previous decision rejected points stay closed. `src/hold.rs:33-65` and `tests/cli.rs:66112-66125` keep the macOS zombie check and test. Both macOS logs show `mac_pid_running_ignores_zombie_child ... ok`.
- Done when: both macOS logs `tmp/remote/billet-mac-20261219-050348.log` and `tmp/remote/billet-mac-20261219-051149.log` have the header `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both were written after `src/loop/session_state.rs` was last changed. Both have suite summaries all `ok`: unit 14, loop 84, cli 765 passed / 1 ignored, prompts 23. Neither has `FAILED`, `panicked at`, `failures:` or `^error` lines, and each has 886 `... ok` test lines. Both show `root_hash_follows_a_global_config_change ... ok`. `tmp/remote-test.sh:51` prints `exit:` to its caller, not to the log, so the logs do not hold the literal exit line; all `ok` summaries imply exit 0.
- Done when: all four README gates pass on Linux in `/config/workspace/Billet-b204`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 with unit 14, loop 83, cli 801 passed / 1 ignored, prompts 23; `cargo +1.89 test --locked --quiet` exit 0 with the same counts. `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also exit 0.
- Reports used: round 09 has no other auditor report; `blt-loop status B204` shows only this lead report and decision in progress. I checked the round-08 decision and its rejected points. The 2026-12-19 03:39 navigator note allows round 09 to keep the new config key and test only if all gates pass; all gates pass, so they may stay. No new cache cases were added after that note.

## Not verified

- I did not send code to billet-mac or rerun the macOS suite. I read the logs; the logs show all suite summaries `ok` but no literal `exit:` line.
- I did not run Windows tests; only the Windows cross-target check ran.
- I did not run a probe with an unreadable config file. The skip path is from code read: `append_config_file` returns `false` on a read error at `src/loop/session_state.rs:374`, and `git_store` returns `None` at `:244-246`. A probe could confirm it.
- I did not have the exact round-08 source snapshot; the failure on round-08 code came from removing the `append_git_config` call in a scratch copy. The handoff hash values are path-dependent.

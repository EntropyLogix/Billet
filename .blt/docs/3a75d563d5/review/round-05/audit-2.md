# Audit: B204, round 05 (2)

## Verdict

accepted

## Code state

`blt-loop audit B204` reports a match with the handoff: HEAD
`c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `e554ec360db5`, untracked
`e69de29bb2d1`. I read the diff in `/config/workspace/Billet-b204` against
`c80d774`; only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`
changed. The round-05 change is `src/loop/session_state.rs:260-263` and
`281-286` (follow a Git file in `GIT_DIR`) and the new test at
`src/loop/session_state.rs:1093-1143`. `git diff --check` exit 0. No code
comments were added. No other auditor report exists for round 05; the only
round-05 report is this lead report. The round-05 handoff has an empty
`Contract notes` section and `blt show B204` lists no contract note IDs, so no
ID is missing.

## Findings

None.

## Verified claims

- Previous decision D1, follow a Git file in `GIT_DIR`: `git_dir` at
  `src/loop/session_state.rs:260-263` passes the `GIT_DIR` environment path
  through `resolve_git_file`; `resolve_git_file` at `281-286` returns
  `git_link(&path)` when the path is a file. `git_store` then appends the
  target store path, identity, `config`/`config.worktree` contents and its
  common dir. Test `root_hash_follows_a_git_file_in_git_dir` at `1093-1143`
  runs a child copy of the test binary with `GIT_DIR` set to a Git file,
  checks `root_hash` equals fresh `git hash-object --stdin`, rewrites the same
  file in place to a SHA-256 store, and checks the second value equals fresh
  `git hash-object --stdin` and differs. I ran
  `cargo test --locked --quiet --bin blt-loop root_hash_follows -- --nocapture`
  in `/config/workspace/Billet-b204`: 4 passed, exit 0.
- Previous decision rejected points: `root_hash_follows_an_in_place_config_change`,
  `root_hash_follows_a_replaced_git_store` and
  `root_hash_follows_a_common_dir_config_change` all passed in the same
  4-test run. The code reads config/config.worktree contents and store
  metadata at `src/loop/session_state.rs:319-345`, and appends the env
  `GIT_COMMON_DIR` store at `233-250`. Round-02 report 2 has no numbered
  findings. The round-02 replaced-store, env common-dir and env Git-file cases
  are fixed; the last one is the round-05 change above.
- Done when, two full macOS runs in a row: logs
  `tmp/remote/billet-mac-20261219-012550.log` and
  `tmp/remote/billet-mac-20261219-013352.log` have header
  `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`.
  Both have seven suite summaries, all `ok` with 0 failed: unit 14, loop 79,
  cli 765 passed / 1 ignored, prompts 23. Both have no `FAILED`, `panicked` or
  `error:` lines and show `root_hash_follows_a_git_file_in_git_dir ... ok`,
  `mac_pid_running_ignores_zombie_child ... ok`, the other `root_hash_*` tests
  `ok`, all 16 `loop_engine_session_limit_*` tests `ok`, and the other tests
  named in the issue `ok`. Log 1 mtime is 01:33 and log 2 starts at 01:33:52,
  so both runs are in a row. The log files do not hold the script `exit:` line;
  exit 0 follows from all suite summaries being `ok` and no failure lines. I
  did not rerun the macOS suite; the repository is not sent off this machine
  without a request.
- Done when, all four README gates on Linux: I ran them in
  `/config/workspace/Billet-b204`. `cargo fmt --all -- --check` exit 0.
  `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0.
  `cargo test --locked --quiet` exit 0. `cargo +1.89 test --locked --quiet`
  exit 0. These are the four gates at `README.md:793-796`.
  `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also
  exit 0. The targeted run shows loop 78 tests (4 root_hash tests plus 74
  filtered), matching the handoff counts.
- Do, Linux and Windows results unchanged: `src/hold.rs:33-65` is the
  macOS-only zombie check and `tests/cli.rs:66113-66127` is the macOS-only
  zombie test; both pass in the macOS logs, and the Linux and Windows branches
  are unchanged. The Linux test counts match the handoff and round 04 plus
  the one new loop test. The Windows compile check exits 0. The shared cache
  gives the same value as fresh `git hash-object --stdin` in the cases above.
- Probes past the handoff: in a copy of the worktree under project `tmp/`
  (deleted at the end), I added one probe test and ran it against git 2.43.0
  on Linux. It passed, exit 0, for three child cases: (1) `GIT_DIR` is a Git
  file, the target store config is rewritten in place to SHA-1 after the
  Git file is retargeted to SHA-256; (2) `GIT_DIR` is a relative Git file
  path and its `gitdir:` target is relative; (3) the Git file points to a
  linked worktree git dir whose `commondir` reaches a common store whose
  config is rewritten in place. In each case every `root_hash` value equaled
  fresh `git hash-object --stdin` and changed when the store changed.
- Mutants: in the same copy I replaced
  `return Some(resolve_git_file(dir));` with `return Some(dir);`. Running
  `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_in_git_dir`
  failed at `src/loop/session_state.rs:1104` with `left: "053a32dbc9ffdc29"`,
  `right: "5df8ecc87919642f"`, exit 101. The restored copy passes. The new
  test catches this mutant. Prior points have their round 03/04 mutant
  evidence and their tests pass here; text/config points need no mutant. The
  macOS-only zombie point is unchanged from round 02 and cannot run on Linux.
- Reports and decision: no other round-05 auditor report exists; I used only
  this lead report. The round-04 decision items are all done as listed above.
  No contract note IDs exist in the issue or the handoff.

## Not verified

- The full macOS suite and targeted macOS test were not rerun here; the
  evidence is the local logs named above. The log files do not hold the
  script exit code; exit 0 follows from all suite summaries being `ok` and
  no failure lines.
- Windows runtime tests, other Git versions, long paths and case-insensitive
  file systems were not run. Only the Windows compile check and the Linux
  full suite and probes were run here.
- The new probe cases were run on Linux; I did not test them on macOS or
  Windows. The cache key and Git file handling are shared code.

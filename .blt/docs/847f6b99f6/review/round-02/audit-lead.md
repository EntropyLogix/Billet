# Audit: B259, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B259` printed `Code: matches the handoff (HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff c40328395217 untracked e69de29bb2d1)`. Read as `git diff HEAD` in `/config/workspace/Billet-b259` (base `57f3496` = merge base with `main`; no commits on the branch; 2 changed files: `src/loop/usage.rs`, `tests/cli.rs`). `git diff main` also shows later `main` commits (B-navigator shared notes); they are not part of this work.

## Findings

None.

## Verified claims

- D1 from round 01 (`lead-1`), done. Read `tests/cli.rs:37949-37959` and `tests/cli.rs:38082-38092`: both commands now get `.env("PATH", &path)`; `path` (`tests/cli.rs:37849`) puts the dir of `CARGO_BIN_EXE_blt` first, and that dir also has the built `blt-loop`. Both asserts now check exit 0 and empty stderr.
- D1 probe, checked by a probe: fake `blt` in a temp dir outside the repository (prints `blt 1.5.2` for `--version`, logs every call with its parent command line, exits 99 for other args), first on the outer `PATH`. `PATH=FAKE:$PATH cargo test --locked --quiet` in the worktree: exit 0 (`14`, `0`, `91`, `942` + `1` ignored, `23`, `0`, `0`), and the log file was not made: no test reached the outer `blt`.
- Case group of D1 (tests that run `blt-loop` with the outer `PATH`, so `version::warn` at `src/loop/version.rs:145-150` runs the outer `blt --version`): the probe covers every test that runs on Linux, also the 2 cases fixed in round 01 (`loop_navigator_shared_refuses_when_git_fails`, `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`). Tests compiled only on macOS or Windows: read by `grep` for `cfg(target_os = "macos")`, `cfg(windows)`, `cfg(not(unix))` in `tests/*.rs`. The macOS-only items (`tests/cli.rs:13168`, `74205`, `74241`) are process helpers and one test with `/usr/bin/true`; the Windows-only items in `tests/cli.rs` (`2640`, `2661`, `35617`) run no `blt-loop` from `PATH`. No more cases found.
- Round 01 fixes kept, read in `git diff HEAD`: test 1 uses `File::set_modified` (`src/loop/usage.rs:1929-1945`); test 3 waits for `sessions/02/info` (`tests/cli.rs:22412-22416`); the two navigator tests prepend to the command's own `PATH` (`tests/cli.rs:79099-79106`, `80015-80021`).
- billet-mac evidence from round 01 still holds: round 02 changed only `loop_install_and_uninstall`. Read `tmp/remote/billet-mac-20261222-102005.log` in the main checkout: `code: 57f3496 + worktree changes`, test 1 `1 passed`, tests 2 `2 passed`, `test3 ok 1/20` to `test3 ok 20/20`.
- README gates on Linux, run in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` (with the fake `blt` first on `PATH`) exit 0.
- Contract notes: the contract names no `Contract notes:` IDs; the handoff section is empty. Nothing missing.
- Mutants (in a copy of the repository in a temp dir, with the fake `blt` first on `PATH`, running only `loop_install_and_uninstall`):
  - D1, `flow` command without `.env("PATH", &path)`: test fails at `tests/cli.rs:38087`, stderr `blt-loop: the blt on PATH at .../blt is 1.5.2, older than the skill 1.5.5`. Caught.
  - D1, skill `bin/loop` command without `.env("PATH", &path)`: test fails at `tests/cli.rs:37953` with the same stderr. Caught.
  - Points without mutants: tests 1 and 3 and the two navigator tests are unchanged from round 01 (checked there); no product code changed in this work.

## Not verified

- `loop_install_and_uninstall` and the full suite on billet-mac (only tests 1, 2, 3 ran there in round 01). The Linux probe with a fake `blt 1.5.2` covers the same `PATH` case. `tmp/remote-test.sh billet-mac WORKTREE` would confirm.
- Test 1 on Windows (it now runs there after the `#[cfg(unix)]` removal). A Windows run would confirm.

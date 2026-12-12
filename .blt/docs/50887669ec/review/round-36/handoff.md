# Handoff: B129, round 36

## Summary

Fixed all eight round-35 rework items (D1-D8) in `/config/workspace/Billet-b129` (`src/loop/sync/contribute.rs`, `src/loop/close/git.rs`, `src/loop/close.rs`, `tests/cli.rs`, `tests/loop_golden.rs`, `tests/loop_golden/*.rs`, and `tests/golden/loop/contribute/`).

- Stage 10 (`contribute`) and `close` now handle Windows `Git for Windows` `sh.exe`, 8.3 short paths, and trailing registry slashes; gate runs do not hang on background child processes.
- Golden harness now expands git/blt arguments with forward slashes, uses native `wrap_tool` wrappers instead of copied binaries, puts `Mode::Rust` at `<home>/loop/bin/blt-loop[.exe]`, and pins dangling commits by subject; re-recorded `contribute/` goldens from `v1.5.0`.
- All local Linux gates (`cargo fmt --check`, stable and `+1.89` `cargo clippy` Linux + Windows target, full `cargo test` and `cargo +1.89 test`, clean-`PATH` `tests/cli.rs` without `blt`, and all 7 mutants) pass. Windows and macOS runtime execution is not checked locally (needs navigator remote/CI run).

## Changes

- D1 (`sh.exe` lookup on Windows + golden cases): `src/loop/sync/contribute.rs` adds `git_for_windows_sh` (`:197`) and updates `gate_shell` (`:1081-1092`). When `sh` is missing on `PATH` on Windows, it checks `git` roots on `PATH` (`cmd/git.exe`, `bin/git.exe`, `mingw64/bin/git.exe`, `usr/bin/git.exe`, and `canonical(git)`) and uses `usr\bin\sh.exe` then `bin\sh.exe` via `crate::paths::plain`, refusing before push only when neither exists. In `tests/loop_golden.rs`, replaced `${GIT_BIN}` with `${GIT_CMD}` / `git_cmd()`. Added written `windows_only` case `tests/golden/loop/contribute/gates-git-sh-windows/{recipe.json,expected.json}` (written because `v1.5.0` has no `git_for_windows_sh` fallback and does not run natively on Windows without Git Bash). Updated `tests/golden/loop/contribute/gates-nosh-windows/recipe.json` to wrap `git` and `blt` and set `PATH` without `${GIT_CMD}` or `${GIT_BIN}`.
- D2 (Windows `git url.*.insteadof` separator mismatch): Root cause: `run_steps` used `sand.expand` (`\` on Windows) for `Step::Git` while `stubs::write_cfg` used `sand.expand_text` (`/` on Windows). Fixed `Temp::new` in `tests/loop_golden/sandbox.rs:14-27` to canonicalize and drop `\\?\` on Windows (also resolving 8.3 names like `RUNNER~1`), and changed `Step::Git | Step::Blt` in `tests/loop_golden.rs:308` to `sand.expand_text`.
- D3 (`wrap_tool` for `gates-nosh` and `gates-nosh-windows`): Root cause: copying `/usr/bin/git` out of its directory breaks macOS `xcrun` shims and Windows DLL lookups. Added `wrap-{tool}` dispatch in `tests/loop_golden/stub.rs:101-137`, `install_wrapper` in `tests/loop_golden/stubs.rs:55-77`, and `Step::WrapTool` in `tests/loop_golden/recipe.rs` and `tests/loop_golden.rs:285-300`. On macOS, `gates-nosh` runs the Rust `stub` wrapper which executes `real_git()` at `/usr/bin/git` so `xcrun` still works; `gates-nosh` stays a written case because its `PATH` has only wrapped `git`, `blt`, `gh` and lacks `sh`, `jq`, `sed`, and `awk` needed by `v1.5.0`.
- D4 (Gate background child pipe hang): `src/loop/sync/contribute.rs:1094-1165` (`:1121-1147`) writes gate stdout/stderr to `$FORK_TMP/gate.out` instead of a pipe so background children do not block `contribute`, and reads `gate.out` on failure. Added `loop_contribute_does_not_wait_for_a_gate_background_child` in `tests/cli.rs:30892-30941`.
- D5 (CRLF, `.blt/` guard, 200-line tail coverage): Added `gate_command_accepts_crlf_and_last_lines_bounds_output` (`src/loop/sync/contribute.rs:1550-1594` range) and `loop_contribute_gate_crlf_blt_dir_and_tail_limit` (`tests/cli.rs:30945-31008`).
- D6 (Recorded `contribute/` goldens + dangling-commit pin by subject): Added `PinTarget::{Rev, Subject}` (`tests/loop_golden/recipe.rs`) and `commit_by_subject` (`tests/loop_golden.rs:357-417`, using `git cat-file --batch-all-objects --batch-check='%(objecttype)\t%(objectname)'` and `git log --no-walk=unsorted --format=%H%x09%s`). Updated `recipe.json` for `gate-fail`, `force`, `push-fail`, `diverged`, `send` (`53e22203f4aca4a5ebe0290be597fea5ea8aa5a1` already normalizes to `<commit:fork/contribute/2bbbbb~1>`), re-recorded `contribute/` from `v1.5.0`, and switched `close-mine` in `gates-nosh` and `gates-nosh-windows` to subject pin.
- D7 (Clean `PATH` without `blt` in `tests/cli.rs`): Fixed `real_tool` in `tests/cli.rs:31268-31278` to return `env!("CARGO_BIN_EXE_blt")` for `"blt"` instead of searching `PATH`.
- D8 (`close` Windows failures):
  - D8(a): On Windows with 8.3 short paths (`RUNNER~1` vs Git `runneradmin`), raw byte compare in `worktree_listed` skipped `git worktree remove` before `git branch -d b1`. Added `ends_with_sep`, `canonical_or_ancestor`, `worktree_matches`, and `worktree_entry` (`src/loop/close/git.rs:325-392`) and passed the matched `listed` path in `src/loop/close.rs:1186,1267,1290,1324-1334`.
  - D8(b): `Mode::Rust` ran from `<base>/bin/blt-loop[.exe]`, so `archive::template_path` looked at `<base>/templates/summary.md`. Added `rust_entry` (`<home>/loop/bin/blt-loop[.exe]`), updated `child_path`, `exec_call`, `set_up_mode`, and `invoke_*` tests in `tests/loop_golden.rs`, and updated `gates-nosh` `Next:` output to `~/loop/bin/blt-loop`.
  - D8(c): Round-34 Windows `self.main` call to `git::absolute` stripped trailing `/` from `Worktree: ${CASE}/work/`, so `check_registry` matched `top` instead of refusing. Added `preserve_trailing_sep` (`src/loop/close.rs:65-87`, used at `:540-546`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `git_for_windows_sh` | `src/loop/sync/contribute.rs:1556` (`git_for_windows_sh_finds_usr_bin_before_bin_and_refuses_without_either`); `tests/golden/loop/contribute/{gates-nosh-windows,gates-git-sh-windows}`; mutant `D1-skip-git-for-windows-sh` failed it (`exit 101`) |
| D2 `Temp::new` & `expand_text` | `tests/loop_golden/sandbox.rs:14-27`, `tests/loop_golden.rs:308`; `cargo test --locked -q --test loop_golden` (`28 passed`); `x86_64-pc-windows-msvc` Clippy `exit 0` |
| D3 `wrap_tool` | `tests/loop_golden.rs:2334-2355` (`wrap_tool_runs_target_with_args_and_status`); `tests/golden/loop/contribute/gates-nosh` |
| D4 background child wait | `tests/cli.rs:30892-30941` (`loop_contribute_does_not_wait_for_a_gate_background_child`); mutant `D4-pipe-waits-bg-child` failed `tests/cli.rs:30923:9` after `30.45s` (`exit 101`) |
| D5 CR, `.blt/`, 200-line tail | `src/loop/sync/contribute.rs:1550-1594`, `tests/cli.rs:30945-31008`; mutants `D5-M1-no-cr` failed `:30968:9`, `D5-M2-keep-blt-dir` failed `:30981:9`, `D5-M3-200-lines` failed `:30996:9` (`exit 101`) |
| D6 subject pin & re-record | `tests/loop_golden.rs:2357-2412` (`pin_by_subject_names_dangling_commit_and_rejects_ambiguous`); `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=contribute/ cargo test --locked --test loop_golden` (`exit 0`, `14.72s`); empty D6 greps; mutant `D6-wrong-commit-token` failed `tests/loop_golden.rs:1073:9` on `contribute/gate-fail` (`exit 101`) |
| D7 `real_tool` `"blt"` | `tests/cli.rs:31268-31278`; `PATH="/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'` (`481 passed`) |
| D8(a) 8.3 worktree match | `src/loop/close/git.rs:394-439`; `x86_64-pc-windows-msvc` Clippy `exit 0` |
| D8(b) `Mode::Rust` path | `tests/loop_golden.rs` (`rust_entry`, `Mode::Rust` `set_up_mode`, `invoke_*` tests); `cargo test --locked -q --test loop_golden` (`28 passed`) |
| D8(c) trailing separator | `src/loop/close.rs:1990-2024` (`preserve_trailing_sep_keeps_trailing_slash_for_registry_compare`); mutant `D8c-drop-trailing-sep` failed it (`exit 101`) |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exit `0`
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit `0`
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit `0`
- `cargo test --locked -q`: exit `0` (`13` lib + `29` `blt-loop` + `481` `cli` + `28` `loop_golden`, all passed, `0` failed)
- `cargo +1.89 test --locked -q`: exit `0` (`13` lib + `29` `blt-loop` + `481` `cli` + `28` `loop_golden`, all passed, `0` failed)
- `PATH="/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'`: exit `0` (`481 passed`, `0` failed)
- `git diff --check`: exit `0`; `grep -rhoE '(Picked|Committed): [0-9a-f]{7,40} ' tests/golden/loop/contribute/*/expected.json` empty; `grep -rn '<temp' tests/golden/loop/contribute/*/expected.json` empty
- Mutants in scratch worktree copy (deleted afterward): all 7 (`D1-skip-git-for-windows-sh`, `D4-pipe-waits-bg-child`, `D5-M1-no-cr`, `D5-M2-keep-blt-dir`, `D5-M3-200-lines`, `D6-wrong-commit-token`, `D8c-drop-trailing-sep`) failed their target test with `exit 101`
- Not run locally: Windows and macOS runtime test execution (pending navigator remote/CI run)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 7d3311c58354f86e72e10909fb1696ed94e6c72d diff faeadf4dd400 untracked 92ba14c48a3c

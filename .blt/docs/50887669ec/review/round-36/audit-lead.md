# Audit: B129, round 36 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD `7d3311c58354f86e72e10909fb1696ed94e6c72d`,
diff `faeadf4dd400`, untracked `92ba14c48a3c`). Read as the diff since the
stage 9 commit `7d3311c` (QB), with the new files
`src/loop/sync/contribute.rs`, `src/loop/sync/contribute/receive_tip.rs`, and
`tests/golden/loop/contribute/**`.

## Findings

None.

## Verified claims

Gates (run in `/config/workspace/Billet-b129`, exit codes checked once):

- `cargo fmt --check`: 0.
- `cargo clippy --locked -q --all-targets -- -D warnings`: 0.
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: 0.
- `cargo test --locked -q`: 0 (`13` lib + `29` `blt-loop` + `481` `cli` + `28` `loop_golden`, 0 failed).
- `cargo +1.89 test --locked -q`: 0 (`13` lib + `29` `blt-loop` + `481` `cli` + `28` `loop_golden`, 0 failed).
- Clean `PATH` without `blt`: `PATH="$(dirname $(rustup which cargo)):/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'`: 0 (`481` passed, 0 failed).
- `git diff --check`: 0. No code comments added in the changed files (`AGENTS.md`); no dead `CopyTool` or `GIT_BIN` code left in `tests/loop_golden*`.

Round-35 decision items (D1-D8) and handoff claims:

- D1 (E8 `sh.exe` lookup + written `windows_only` cases): read `git_for_windows_sh` (`src/loop/sync/contribute.rs:197-237`), `gate_shell` (`:1081-1092`), `gates` refusal (`:1150-1156`), `git_cmd` (`tests/loop_golden.rs:141-159`), and `tests/golden/loop/contribute/{gates-git-sh-windows,gates-nosh-windows}`. Uses `usr\bin\sh.exe` then `bin\sh.exe` via `crate::paths::plain`, refuses before push when neither exists; both `windows_only` written cases exist and passed on `billet-win`.
- D2 (Windows `url.*.insteadof` separator): read `Temp::new` (`tests/loop_golden/sandbox.rs:14-27`), `Step::Git | Step::Blt` (`tests/loop_golden.rs:308`, now `sand.expand_text`), and `stubs::write_cfg` (`tests/loop_golden.rs:713`, `sand.expand_text`). Both expand `${CASE}` with forward slashes on Windows; `contribute/{send,replay-map,pr-fail}` passed on `billet-win` and Linux.
- D3 (`wrap_tool` for `gates-nosh*`): read `tests/loop_golden/stub.rs:101-137`, `tests/loop_golden/stubs.rs:55-77`, `tests/loop_golden/recipe.rs:96-99,360-370`, `tests/loop_golden.rs:285-300`, and `wrap_tool_runs_target_with_args_and_status` (`:2334-2355`). `gates-nosh` passed on Linux and `billet-mac`; `gates-nosh-windows` passed on `billet-win`.
- D4 (gate background child): read `src/loop/sync/contribute.rs:1121-1147` (`$FORK_TMP/gate.out`, `try_clone`, `cmd.status()`) and `loop_contribute_does_not_wait_for_a_gate_background_child` (`tests/cli.rs:30892-30941`, shell and Rust). Passes on Linux and `billet-mac`.
- D5 (CRLF, `BLT_DIR`, 20-line tail): read `gate_command_accepts_crlf_and_last_lines_bounds_output` (`src/loop/sync/contribute.rs:1581-1593`) and `loop_contribute_gate_crlf_blt_dir_and_tail_limit` (`tests/cli.rs:30945-31008`, shell and Rust). Passes on Linux and `billet-mac`.
- D6 (commit tokens and re-record from `v1.5.0`): read `PinTarget::{Rev, Subject}` (`tests/loop_golden/recipe.rs:56-64,550-569`), `commit_by_subject` (`tests/loop_golden.rs:357-417`), and `pin_by_subject_names_dangling_commit_and_rejects_ambiguous` (`:2357-2412`). In a scratch copy with tag `v1.5.0`, `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=contribute/ cargo test --locked -q --test loop_golden loop_goldens` exited 0 and `diff -ru` against `/config/workspace/Billet-b129/tests/golden/loop/contribute` was empty (all 13 recorded cases match `v1.5.0` byte for byte). `grep -rhoE '(Picked|Committed): [0-9a-f]{7,40} ' tests/golden/loop/contribute/*/expected.json` and `grep -rn '<temp' tests/golden/loop/contribute/*/expected.json` are empty; a full scan for 7-40 hex strings across all `contribute/*/expected.json` finds only the fixed `Change` hash `efe1ba8a87c45d0db1a242e643d11214fdec5010` in `send` (kept per G4) and the synthetic missing ids `1111...` and `2222...` written in `stops/recipe.json`.
- D7 (clean `PATH` without `blt`): read `real_tool` (`tests/cli.rs:31268-31278`, uses `env!("CARGO_BIN_EXE_blt")` for `"blt"`). Confirmed with the clean-`PATH` run above.
- D8 (`close` and `archive` Windows failures):
  - D8(a): read `ends_with_sep`, `canonical_or_ancestor`, `worktree_matches`, `worktree_entry` (`src/loop/close/git.rs:325-392`) and `src/loop/close.rs:1186,1267,1290,1324-1353`. Unit tests in `close::git::tests` pass on Linux and `billet-win` (including `worktree_matches_handles_windows_slashes_and_case`); `close/branch-*`, `close/conflict`, and `archive/lifecycle` passed on `billet-win`.
  - D8(b): read `rust_entry`, `child_path`, `exec_call`, `set_up_mode` (`tests/loop_golden.rs:84-86,107,517,562-567`). `Mode::Rust` runs from `<home>/loop/bin/blt-loop[.exe]`; `archive/lifecycle` and `archive/refusals` passed on `billet-win`.
  - D8(c): read `preserve_trailing_sep` (`src/loop/close.rs:65-87`, `:543-545`) and `preserve_trailing_sep_keeps_trailing_slash_for_registry_compare` (`:1997-2023`). Passes on Linux, `billet-mac`, and `billet-win`; `close/main-worktree-trailing-slash` passed on `billet-win`.
- Contract notes: none listed in the role header; `handoff.md` says none.
- Remote runs (navigator note of `2026-12-12 11:59:19 UTC`, same fingerprint as handoff):
  - `tmp/remote/billet-mac-20261212-124815.log`: exit 0 (`13` lib + `29` `blt-loop` + `460` `cli` + `25` `loop_golden`, 0 failed).
  - `tmp/remote/billet-win-20261212-124815.log`: exit 0 (`13` lib + `31` `blt-loop` + `75` `cli` + `17` `loop_golden`, 0 failed).

Mutants (run by me in a cleanly rebuilt scratch copy, deleted afterward):

| Mutant | Point | Result |
| --- | --- | --- |
| `D1-no-bin-up2`: drop `up2` in `git_for_windows_sh` (`contribute.rs:217-220`) | `mingw64/bin/git.exe` root lookup | caught: `git_for_windows_sh_finds_usr_bin_before_bin_and_refuses_without_either` (`:1570:9`, exit 101) |
| `D1-bin-before-usr`: check `bin/sh.exe` before `usr/bin/sh.exe` (`contribute.rs:228-229`) | `usr\bin\sh.exe` priority (E8) | caught: `git_for_windows_sh_finds_usr_bin_before_bin_and_refuses_without_either` (`:1561:9`, exit 101) |
| `D4-pipe`: pipe stdout/stderr instead of `gate.out` (`contribute.rs:1138-1143`) | gate background child wait | caught: `loop_contribute_does_not_wait_for_a_gate_background_child` (`tests/cli.rs:30923:9` after `30.35s`, exit 101) |
| `D5-no-cr`: remove `\r` in `gate_command` (`contribute.rs:108`) | CRLF PR template | caught: `loop_contribute_gate_crlf_blt_dir_and_tail_limit` (`tests/cli.rs:30968:9`, exit 101) |
| `D5-keep-blt-dir`: drop `.env_remove("BLT_DIR")` (`contribute.rs:1131`) | gate `BLT_DIR` unset | caught: `loop_contribute_gate_crlf_blt_dir_and_tail_limit` (`tests/cli.rs:30981:9`, exit 101) |
| `D5-tail-21`: `last_lines(&out, 21)` (`contribute.rs:1169`) | 20-line gate failure tail | caught: `loop_contribute_gate_crlf_blt_dir_and_tail_limit` (`tests/cli.rs:30996:9`, exit 101) |
| `D6-token-other-commit`: replace `<commit:close-mine>` with `<commit:fork/main>` in `contribute/gate-fail/expected.json` | named commit token check (G4) | caught: `loop_goldens` (`tests/loop_golden.rs:1073:9`, exit 101) |
| `D8c-no-trailing`: skip trailing slash in `preserve_trailing_sep` (`close.rs:79`) | trailing separator guard | caught: `preserve_trailing_sep_keeps_trailing_slash_for_registry_compare` (`close.rs:2003:9`, exit 101) |

Points without a mutant here: D2, D3, D7, D8(b) are harness/test fixes verified by the test runs and remote logs; Windows-only `#[cfg(windows)]` branches in `gate_shell` (D1) and `worktree_matches` (D8(a)) could not be mutated and executed locally (no Windows machine; covered by Linux unit-test mutants, Windows Clippy, and `billet-win`).

## Not verified

- Windows and macOS runtime execution locally: no such machines here; confirmed from code reading, Windows Clippy, and the navigator's remote logs `tmp/remote/billet-mac-20261212-124815.log` and `tmp/remote/billet-win-20261212-124815.log` on the handoff fingerprint.
- Running a mutant on Windows directly against `gates-git-sh-windows` (skipping `git_for_windows_sh` in `gate_shell`) or `worktree_matches` (D8(a)): would require a Windows build run; reading `gate_shell` (`contribute.rs:1081-1092`), `git_cmd` (`tests/loop_golden.rs:141-159`), and `gates-git-sh-windows/recipe.json` shows `sh.exe` is absent from `PATH`, so skipping `git_for_windows_sh` would fail `gates-git-sh-windows`.

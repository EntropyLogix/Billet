# Handoff: B129, round 19

## Summary

Stage 4 fixes D1-D3 are ready for audit. The Linux gates and Windows
target Clippy pass. Stage 5 did not start.

## Changes

- `src/loop/json.rs`: read both settings files like `jq` when a JSON
  string has bad UTF-8 or a lone low surrogate. Keep valid pairs and
  reject lone high surrogates.
- `src/loop/config.rs`: tell an unset `HOME` from an empty one. Show
  empty paths when the 1.5.0 shell does. The navigator does not use the
  project folder as the loop file when there is no path.
- `tests/loop_golden/recipe.rs` and `tests/loop_golden.rs`: let a case
  unset variables for the call without changing its setup.
- `tests/golden/loop/config/` and `tests/golden/loop/invoke/`: six
  new cases, eleven calls. No role or template text changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: loop file | `invoke/json-encoding` checks that byte FF in a string yields `unknown key "x"`, not a JSON error. `config/json-encoding` checks byte FE and `\udc00` in a model become U+FFFD; `\ud800` still gives a JSON error. It also checks a pair, a literal escape and a bad three-byte sequence in one model. The strict parser before the fix failed both cases in hand-off replay. |
| D1: project config | The last call of `config/json-encoding` checks that `.blt/config.json` with byte FF in a value still gives `Loop mode: not set`, not a JSON error. Both D1 cases replay from recorded results against the shell and hand-off. |
| D2: unset `HOME` with XDG set | `config/unix-unset-home` call 0 checks `Invoke: here` and `( is missing)` for all three agents. |
| D2: unset `HOME` and XDG | `config/unix-unset-home` call 1 checks the empty loop file path in settings, read and write lines, and the role text. `invoke/unix-unset-home` checks `Invoke: off (no loop file at )`. All three D2 calls check exit 0, empty stderr and no changed files. The old path fallback failed both cases. Normal Rust replay and a separate hand-off replay of the written cases passed. |
| D3: line break in `{{LOOP}}` | `config/unix-program-path-line-break` ends the program path with a line break; `invoke/unix-blt-dir-line-break` ends `BLT_DIR` with one. They check the full text, with 7 and 11 `sh -c` lines. Both passed shell and hand-off replay on Linux. Both failed hand-off replay with M17 (`if !newline` changed to `if true`) in a scratch copy. |
| G2: record before the fixes | `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens -- --exact` passed before the Rust fixes. The recorder used `git archive v1.5.0 loop`. Hashes of all 83 prior `expected.json` files stayed the same. |
| Round 17 D1: stage 4 port | The existing cases under `config/` and `invoke/` still check usage, registry paths, missing, bad and good files, profile output and agent checks. `tests/loop_golden.rs:992` checks that both commands reach the hand-off. The full suite passed with the hand-off on. |
| E1 and E5 | `tests/loop_golden.rs:1049` checks tool needs. The Windows Clippy gate compiles the `APPDATA` test at `tests/loop_golden.rs:1096`; it was not run on Windows. |
| Q3, QA and QB | `git log -1` gives `486d107`, the stage 3 commit. Only stage 4 and the fixes are in this diff. The checks and mutants here do not cover later stages. |

## Contract notes

- No `Contract notes:` IDs in the role header.
- G3/E1: `config/unix-unset-home` is written because the shell prints
  six `HOME: parameter not set` lines in call 0 and one in call 1.
  `invoke/unix-unset-home` is written because the shell prints one such
  line. The 1.5.0 run supplied stdout, exit code and changed files; only
  those shell error lines were left out.
- The D3 cases run on Linux and macOS. The config case skips shell
  replay on macOS for the B153 program path shape, as does
  `renamed/unix-path-line-break`; Rust replay is not skipped.
- No CLI tool shim changes. End-of-port checks wait for their stages.

## Checks run

- `cargo fmt` and `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -q -- -D warnings`: pass.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: pass
  (495 tests each, including 440 CLI tests and all golden cases).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -q -- -D warnings`: pass.
- `git diff --check`: pass.
- Not verified on macOS or Windows at run time, or with other `jq`
  versions. No commit, push, CI run or install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e diff e76c04eea0ec untracked 37468e0c4fb3

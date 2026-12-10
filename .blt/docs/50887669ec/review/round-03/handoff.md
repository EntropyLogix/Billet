# Handoff: B129, round 03

## Summary

Stage 1 only (D1): add the Rust `blt-loop` core. The shell still starts commands that the port does not cover yet.

## Changes

- Build `blt` and `blt-loop` from one crate and version. Build the role and template texts and the loop section of the README into `blt-loop`.
- Port help, unknown names, the four old command names, `flow`, `fingerprint`, and the version warning. The shell gives the Rust binary only these calls. It prints its own version warning once before `exec`.
- Record 14 cases from `v1.5.0` on Linux before adding Rust code. No written goldens. Use the same check for output, exit codes and changed files in shell and handoff runs.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1, A1/A2: build and texts | `Cargo.toml:13-33` declares both binaries and includes the texts. `cargo package --locked --offline --allow-dirty` and `cargo install --path . --locked --offline --root <temp>` passed before the last core fixes. The installed `blt` printed `blt 1.5.0`; the installed `blt-loop` printed the usage. `strings` found role and template text in it. `tests/loop_golden.rs:774` compares native `flow` to the record even without a README next to the binary (E2). |
| D1, A3: native core | `src/loop/fingerprint.rs:51` runs Git from `PATH`; `src/loop/version.rs:152` runs `blt` from `PATH`. The native core runs no shell tools. `fingerprint/unix-missing-git` uses an empty tool path and checks the exact refusal. |
| D1, A4/P4: real path and old names | `renamed/actions` checks all four old names and preserves blank and literal `BLT_DIR` values, arguments, spaces and quotes. `renamed/unix-value-line-breaks` checks line breaks in arguments and `BLT_DIR`. Renamed commands use the real entry path, not another `blt-loop` from `PATH`. General `Next:` commands start in stage 2. |
| D1, A5/E6: version warning | `usage/version-warning` checks one warning with a newer `blt`. Only the skill version field is a version token. `usage/version-silent` checks no warning for equal, older, bad, or failed version replies; `usage/internal` checks no version call. The shell and handoff use the shell's installed `VERSION` (1.5.0 in `set_up_mode`). The native test at `tests/loop_golden.rs:774` sets `VERSION` to `0.0.0` and checks the full warning with the built-in version and no token. |
| D1, A8: handoff and fallback | `tests/loop_golden.rs:804` checks that `help` passes its arguments and returns the native exit code 37 after one shell warning, and `status` still runs the shell. `tests/cli.rs:7774` turns the handoff on in the CLI harness. No old shell command body was removed. |
| D1: help, unknown, and flow | `usage/no-args`, `usage/help`, and `usage/unknown` check usage on the right stream, all help forms, extra help arguments and unknown names (including an empty one). `flow/forms` checks the full section and the extra-argument refusal. |
| D1: fingerprint | `fingerprint/tracked` checks clean and dirty work from a subfolder, a staged binary edit, an unstaged edit, untracked files, and no change to the fingerprint when only `.blt` and ignored files change. `fingerprint/unborn` checks `HEAD none`. `fingerprint/refusals` checks extra arguments, no repository and a bare repository. Only the commit id is a token; blob hashes stay as printed. |
| D1: G2/G4 | `BLT_LOOP_GOLDEN=record cargo test --locked --quiet --test loop_golden loop_goldens -- --exact` passed before the port. The record is from `git archive v1.5.0 loop`. The existing normalizer is unchanged. |
| D1, A6/A10: install boundary | Only a temporary install was used. No installer, skill text, release file or installed tool on the person's `PATH` changed. The release layout and native Windows install checks are not part of stage 1. |

## Contract notes

- B153: done in stage 1. `renamed/unix-path-line-break` checks the exact Linux output in both runs and skips only the shell run on macOS. `tests/cli.rs:11954` checks the printed command by running it through a symlink. On Linux the `readlink -n` shim made the test fail before the fix: the target path lost its last line break. It passes when the Rust handoff resolves the original path. macOS runtime not verified here.
- B105 and B138: not done. Stage 2 starts the role check for `status`; stage 13 shares it with `session start` and adds the table.
- B115: not done. Stage 3 covers all-or-nothing writes, thread count failure, move and topic cleanup, the real name check error, and removal of the topic after an index write failure.
- B147: not done. Stage 2 covers registry lookup with a line break in the working path.

## Checks run

- Passed on Linux: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, and `git diff --check`. Both full test runs passed all 430 CLI tests and all 13 golden harness tests.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop` passed on the final code. `--test loop_golden` also compiled before the last core fixes. No macOS or Windows runtime was available.
- Package and temporary install checks passed before the last core fixes; not repeated. No CI run or release archive check in this round.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 00b58350a1e6 untracked d62e148b6d21

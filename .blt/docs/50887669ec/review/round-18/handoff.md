# Handoff: B129, round 18

## Summary

Stage 4 is ready for audit. `config`, `config --show` and `invoke` run
in Rust behind the hand-off. The Linux gates and Windows target Clippy
pass. No commit, push, CI run or install from this branch.

## Changes

- `src/loop/config.rs:745,820`: port both commands. Use the existing
  mode and loop file checks. Show profile rows and agent problems in
  shell order. Check relative skill paths from the registry root.
- `src/loop/text.rs:140,171`: render the built-in role text and quote
  the command. No role text changed.
- `src/loop/main.rs:190` and `loop/bin/loop:11286`: turn on the
  hand-off for both commands. Keep the shell forms for replay.
- `tests/golden/loop/config/` and `tests/golden/loop/invoke/`: 14 new
  recorded cases, 68 calls.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Q3: stage order | `git log -1` in the worktree gave `486d107` (stage 3) before work on stage 4. No stage 3 changes in this round. |
| D1: record before the port | `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens -- --exact` passed before the Rust edits. It used `git archive v1.5.0 loop`. Re-record after the recipe fixes did not change any earlier case. |
| D1: forms, usage and other refusals | `config/forms`, `config/project`, `config/unix-missing-tools` and `invoke/files` check exit code, stdout, stderr and no file changes. They cover bad arguments, missing tools, no registry and errors shown in the settings. |
| D1: registry and file paths | `config/linked`, `config/unix-blt-dir`, `config/relative-xdg` and `invoke/unix-entry` cover the main checkout, `BLT_DIR`, relative paths and the command name. `config` uses the registry root; `invoke` uses the caller's folder. |
| D1: read and check the loop file | `config/files`, `config/profile-problems`, `invoke/files` and `invoke/directory` cover missing, bad and good files, JSON input and error order. `invoke/files` checks the rules for unset, `off`, `here` and `session`. |
| D1: profile display and agent checks | `config/profiles` checks profile order, both default forms, rounds, row order, extra auditors and empty effort. `config/unix-profiles-diagnostics` checks sorted, unique problems for missing agents or skills, and both `agy` skill paths. Call 4 checks a relative `CLAUDE_CONFIG_DIR` from a subfolder. |
| D1: hand-off | `tests/loop_golden.rs:991` checks that both commands reach a stub (exit 37) and `session bogus` still runs in the shell. All recorded cases replay against the shell and hand-off on Linux. All 440 CLI tests pass with the hand-off on. |
| E1: no need for shell tools | `tests/loop_golden.rs:1048` runs `invoke` with no tools and `config --show` with only `blt` and `git` on `PATH`. Both exit 0. |
| E5: Windows path | `tests/loop_golden.rs:1095` sets distinct `APPDATA` and `XDG_CONFIG_HOME` values. It checks `APPDATA` first and fallback when empty. Windows Clippy compiles the test. Not run on Windows. |
| QA: mutants caught | `config/forms` and `config/project`: skip the usage check. `config/unix-missing-tools`: skip the required tool check. `config/linked`, `config/relative-xdg` and `config/unix-blt-dir`: ignore the registry root. `config/forms`: print the role in show mode. `invoke/files`: accept bad input or print off rules for an enabled file. `config/profiles`: move the closer row, drop the default mark or use 9 default rounds. `config/profile-problems`: skip unknown-key check. `config/unix-profiles-diagnostics`: skip agent checks or resolve skills from the caller's folder. `tests/loop_golden.rs:991,1048`: leave `config` shell-only or require `jq` in `invoke`. Each change failed the named check in a scratch copy. |

## Contract notes

- No written cases in this round. No CLI tool shim changes were needed.
- Q3 and QB: only stage 4 changes are in this diff. End-of-port work
  and checks wait for their stages.

## Checks run

- `cargo fmt` and `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -q -- -D warnings`: pass.
- `cargo test --locked -q`: pass (13 + 23 + 440 + 19 tests).
- `cargo +1.89 test --locked -q`: pass (same counts).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -q -- -D warnings`: pass.
- `git diff --check`: pass.
- No macOS or Windows runtime checks. No CI run in night mode.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e diff 694d1d2217e7 untracked deef5e8ac342

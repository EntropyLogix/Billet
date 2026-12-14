# Handoff: B129, round 49

## Summary

Stage 14: the Rust binary is the entry. The shell entry and its hand-off
are gone. The 30 prompt cases stay as snapshots. Stage 13a was committed
as `8a71ff2` before this work (Q3).

## Changes

- Run the native `blt-loop` in `tests/cli.rs` and the prompt snapshots.
  Remove the other goldens, the recorder, and the shell replay. The
  snapshot runner needs no release tag.
- Print the built-in summary template at the old template path line in
  the archivist prompt (E7). Keep the role and template files unchanged.
- Pack the native binary in the release archives. Install the archive
  binary, or check both versions and take the binary next to `blt` in a
  clone. Install no external role or template files.
- Bound the wait for `receive` to reach `wait_ci` in the signal test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1, Done when 2, 3, 5, 6; QD | Before removal: round 48 runs on billet-mac and billet-win passed; navigator note `2026-12-14 01:35:28 UTC` records CI `49189383997` green on Ubuntu, macOS and Windows at `8a71ff2`. No new golden recording. |
| D1, Done when 4, 5; G7 | `tests/cli.rs:7625` selects the built binary. Git, blt, gh, agent and file faults still hit the native code. Remove `loop_script_awk_regexes_keep_slash_out_of_brackets` and the script scan in `loop_has_no_subtask_rules`: there is no script to check. `loop_archive_refuses_missing_summary_template` becomes `loop_archive_uses_the_built_in_summary_template`: a loose template file is no longer needed. Keep the Rust arm of `loop_navigator_place_matches_the_shell_on_a_named_pipe` and the replay check in `loop_sync_keeps_both_replay_steps_for_shell_contribute` under native names. Remove the duplicate shell arms of archive, closer, contribute and sync tests. |
| D1, Done when 11 | `tests/loop_prompts.rs:693` runs the native binary and compares full stdout, stderr and changed file bytes after the variable values are set to the same tokens. Compared all 268 calls in the 30 retained cases with `8a71ff2`: only `archive/lifecycle` call 0 and `archive/refusals` call 32 differ, both only by E7. A scratch copy with no `.git` passes all 22 tests. Changing one byte in `flow/forms/expected.json` fails at `flow/forms call 0`. |
| D1, source coverage and E7 | `tests/loop_prompts/prompts.rs:388` checks the role and template files, `SKILL.md`, the loop part of the README, and their fields. At line 403, dropping the role, template, skill-path or README witness, or changing a field to `{{UNRECORDED}}`, fails the check. `tests/cli.rs:20960` runs an archive role from a skill with no template files and finds the exact summary text. |
| D1, installed skill paths | `tests/cli.rs:25248` reads the four paths named by `config` and checks each against a real install in a temporary home, with a custom Claude path. A scratch installer that writes `SKILL-renamed.md` fails that test with `config path .../SKILL.md is not installed at .../SKILL.md`. The archive snapshots name no skill template path. |
| D1, Done when 1, 7, 8 | `cargo package --locked --allow-dirty` builds. `cargo install --path . --locked` into a temporary root gives `blt 1.5.0` and `blt-loop 1.5.0` (internal version check). `tests/cli.rs:24976` checks the exact installed file set, binary bytes and link. At line 25201, a missing sibling (with another copy later on PATH) and a wrong-version sibling both refuse with `cargo install --path . --locked` and leave no skill. These tests pass with no `blt` or `jq` on the caller's PATH. The version warning test uses a newer `blt` and checks the built-in version. |
| D1, release and docs | The release jobs put `blt-loop` at `loop/bin/loop` and `blt-loop.exe` at `loop/bin/loop.exe`, with `loop/VERSION`. The Windows copy comes after the CR check. The Linux archive fixture installs the copied binary. `install.ps1` changes only the line before `Next:`. The requested `rg` on docs and installers finds no `jq`; mentions of Git Bash and POSIX shell concern only the skill install step. `SKILL.md`, roles, templates, and `agents/openai.yaml` have no diff. |
| D1, not verified in this round | Native macOS and Windows runs for this fingerprint, release trial on `main`, and Git Bash archive install are for the navigator or person. Windows Clippy is a compile check, not a Windows run. No version bump, commit, push, CI run, or install into the person's PATH. |
| D2 | `tests/cli.rs:40533` keeps the early-exit and cleanup checks. Its 120 s limit is for a hang, not speed: the earlier checkout fault returned in under a second, and round 48 passed on the slow macOS host. A scratch hang before `wait_ci` with the limit set to 2 s fails after 2.02 s with `receive never entered wait_ci` and both stream marks. A forced `gh pr checkout` exit 3 fails at once with `receive exited before wait_ci: exit status: 2` and both streams. Normal Linux test passes. |
| D3 | No shell replay remains. `rg 'BLT_LOOP_RUST\|skip_shell_macos\|BLT_LOOP_GOLDEN' src tests loop .github` finds no match. The snapshot runner has only explicit platform skips, not a shell mode. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --check`, `git diff --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings` and the same check
  with `--target x86_64-pc-windows-msvc`: pass.
- `cargo test --locked` and `cargo +1.89 test --locked`: 569 passed each,
  with one ignored test used only as a fixture program. CLI: 489 passed
  in 35.24 s and 36.54 s. Prompt target: 22 passed in 24.00 s and 23.29 s.
- `cargo test --locked --test cli` with no `blt`, `blt-loop` or `jq` on
  PATH: 489 passed in 34.79 s. The test that runs the printed PR comment
  uses a local stub for its `jq` command; the comment bytes did not change.
- Package and temporary install: pass. Git index is empty.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 8a71ff268fb0b855924dfb1a4e84f44e2b69b19f diff f8352d192b42 untracked 85042c547745

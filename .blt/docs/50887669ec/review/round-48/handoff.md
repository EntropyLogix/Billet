# Handoff: B129, round 48

## Summary

Stage 13a rework: fix D1-D3 of the round 47 decision. No product code,
prompt text, or recorded output changed. Local gates pass. The macOS
run and the next ubuntu CI run are for the navigator.

## Changes

- D1: Skip only the shell replay of `session/launch-prompts` on macOS.
- D2: Wrap `mkdir` in two Linux shell cases. The wrapper runs the host
  tool with the same arguments. For `mkdir -p` on a file, it gives the
  same error text on every host and keeps the tool's exit code and stdout.
- D3: Wait for the `wait_ci` marker or for `receive` to exit, with no
  15 s limit. If `receive` exits first, show its status, stdout, and stderr.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/golden/loop/session/launch-prompts/recipe.json:4` sets `skip_shell_macos`; `tests/loop_golden.rs:1037` uses it only for shell replay. `ported` stays true, so the Rust hand-off still runs on macOS. Both modes pass on Linux. The SHA-256 of `expected.json` is unchanged. Not verified: macOS replay on this fingerprint. |
| D2: GNU `mkdir` and recorded bytes | `session/one-e1` and `session/start-status-e1` pass with GNU `mkdir` 9.4. The Linux recorder ran for each case with `BLT_LOOP_GOLDEN=record` and its `BLT_LOOP_GOLDEN_RECORD_PREFIX`. The `expected.json` files have the same SHA-256 before and after. No hand edit, no normalizer change, and no change to the `-e1-rust` cases. Replay still checks exit code, stdout, stderr, and files. |
| D2: other `mkdir` text | A local `mkdir` shim on `PATH` wrote `mkdir: Already exists` and exited 1 for all 8 file collisions in the two recipes. The log includes `c00000000005/questions` and `c00000000008/sessions`. `cargo test --locked --quiet --test loop_golden loop_goldens -- --exact` passed with that shim. Not verified: ubuntu CI on the next stage commit. |
| D3 | `tests/cli.rs:40631-40680`: `try_wait` checks for exit on each pass. The test still checks exit 143, no lock, no work dir, and one worktree. In a scratch copy, a `gh` shim failed the real `pr checkout` after preflight. The test failed as planned in 0.42 s with `exit status: 2`, stdout `Pull request: #7 (CONTRIB/REPO:work -> OWNER/REPO:main)`, and stderr `blt-loop: gh pr checkout failed: probe-gh-fail`. The normal test passed on Linux. Not verified: navigator's macOS runs. |
| Done when 2, 4, 10, 11; Q3 | All local goldens, the CLI suite, and the prompt source and placeholder checks pass. Round 47 handoff lists the prompt witnesses; this round changes no prompt bytes and adds no `written` case. No stage 14 work, commit, push, CI run, or install from the branch. Final switch and release checks are out of this round. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --check` and `git diff --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass. This is not a Windows run.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 579 passed each.
- `cargo test --locked --quiet --test cli` with no `blt` on `PATH`: 488 passed. `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD b7a5f2f2414aa23754dac777f376d973cc0dcc81 diff 99ac3dfee77d untracked 101424f11d48

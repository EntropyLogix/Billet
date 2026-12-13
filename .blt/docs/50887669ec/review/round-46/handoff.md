# Handoff: B129, round 46

## Summary

Stage 13, round 45 D1 only. The session golden passes with the Rust
hand-off on `billet-mac`. The full macOS run stays with the navigator.

## Changes

Set `skip_shell_macos: true` in
`tests/golden/loop/session/git-failure-after-start/recipe.json:4`.
Keep the Linux `expected.json`, the normalizer, and the Rust and shell
sources unchanged. `tests/loop_golden.rs:1028-1044` skips the shell
replay only on macOS; `ported: true` keeps the Rust hand-off there.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: cause | On `billet-mac`, a probe in a new temp folder ran `git archive v1.5.0 loop` (script blob `83d9728070ddc5b8d96386573fa923b278dbefaa`) with the recipe's stubs. Call 0 and its worker exited 0. With `TMPDIR` set to the case's `tmp` folder, `sessions/01/info` held `tmp=/var/folders/.../T/tmp.y3N8QzxCpk`. `Log:` pointed to the case's `xdg/state/.../sessions/01/log`. A separate `mktemp -d` probe gave the same `/var/folders/.../T/tmp.*` form outside `TMPDIR`. The rule at `recipe.json:171-174` could not find `tmp=<tmp>/`. `Log:` was not the cause. |
| D1; Done when 2 | On `billet-mac`, `loop_goldens` passed in a temp copy with this case and `usage/no-args`. The recipe and `expected.json` SHA-256 values matched the worktree. On Linux, the full golden suite passed with both shell and hand-off. The native Windows suite was not run in this round; Windows already uses only Rust and the new flag does not affect that path. |
| Done when 3, QC | No role or `Next:` change. The Linux full suite includes the stage 13 goldens and the `session start` and `status` table. |
| Done when 4 and 10 | All local gates below passed. No new written case or change to a shim. |
| Q3 and later stages | Only the D1 recipe flag changed. No stage 13a work, commit, push, CI run or branch install. Release and later-stage checks were not run. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --check`, `git diff --check`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`:
  pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  577 passed each.
- `cargo test --locked --quiet --test cli` with no `blt` on `PATH`:
  488 passed.
- `billet-mac`, temp copy:
  `cargo test --locked --offline --quiet --test loop_golden loop_goldens -- --exact`:
  1 passed. No full macOS run before handoff.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3 diff 324443644221 untracked d4f3b2724067

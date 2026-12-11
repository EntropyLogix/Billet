# Handoff: B129, round 27

## Summary

Stage 7 fixes D1-D4 of round 26. Stage 8 did not start.

## Changes

- The main closer keeps the `Worktree:` path from the handoff.
- The close and dev worktree goldens skip Git's own files inside
  `.git`. They keep branch refs and `loop-close-*` files. Commit IDs in
  close output and state use named tokens; blob and tree IDs stay raw.
- The dev case with a dangling symlink runs only on Unix.
- A new `--finish` call checks a closed issue with an uncommitted
  archive and a clean, committed `summary.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/golden/loop/close/{main-worktree-trailing-slash,unix-main-worktree-symlink}/expected.json`: `close B1` returns 2, names the exact handoff path in the registry refusal, and changes no files. Both cases were recorded from `v1.5.0` and pass on the shell and the hand-off. |
| D2 | `tests/loop_golden.rs:1601`, `snapshot_skips_git_internal_but_keeps_close_state`: the delta includes changes to a main and a linked `loop-close-*` file and to the main ref. It leaves out Git logs, `ORIG_HEAD`, the index and the worktree `refs` folder. No close golden has a path under `.git/` other than the allowed refs and close state files. The `branch-gates`, `main-gates` and `conflict` goldens record distinct commit tokens in saved state. |
| D3 | `tests/golden/loop/dev/worktree/expected.json` has no worktree admin files under `.git/worktrees/`. Its recipe no longer makes a symlink. `dev/unix-worktree-dangling` records the same `B17` refusal with `unix_only: true`. Both cases were recorded from `v1.5.0`. Local goldens and Windows Clippy passed. No CI run was made. |
| D4 | `tests/golden/loop/close/closed/expected.json:35`: only the tracked detail file is removed in setup; the committed summary is clean. `close B7 --finish --summary "Keep the code"` returns 2, names the archive, and changes no files. In a scratch copy the `"committed"`-only mutant fails `close/closed [handoff] call 5`: it prints that the registry files are committed instead of the archive refusal. |
| Done when 2, 4 and 10 | Only the `v1.5.0` recorder wrote the new and changed `expected.json` files. No new written case. All local gates passed. The Linux golden target passed again after the last recipe edits. |
| Q3 and QB | The base is accepted stage 6 commit `3ed030c`. The diff is stage 7 plus the D3 fix for stage 6. No commit, push, CI run or install from the branch. |
| Later stages | Not verified: final install, package and shell removal; full macOS and Windows replay; later command and prompt coverage. |

## Contract notes

No `Contract notes:` line was printed. The note of 2026-12-11 05:08:03
leaves CI to the navigator after the stage commit.

## Checks run

- `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=close/ cargo test --locked -q --test loop_golden loop_goldens -- --exact`: passed. The same command with `dev/worktree` and `dev/unix-worktree-dangling` also passed.
- `cargo fmt --check` and `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: passed. The scratch mutant build first put its binary in the shared target folder. A clean rebuild replaced it before the full checks passed.
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: passed.
- After the last recipe edits, `cargo test --locked -q --test loop_golden`: 24 passed. `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 3ed030cb21f02c0a3786304b3933c7a80c530538 diff da2b290a06c3 untracked 2ec49c425779

# Handoff: B129, round 25

## Summary

Stage 6, round 25: D1 is fixed and ready for audit. Stage 7 has not started.

## Changes

- `fingerprint::at` tells a failed Git lookup apart from a folder that
  cannot be entered. `status` and `audit` print `blt-loop: not inside a
  git repository` only for the failed lookup. Both faults still leave
  `now:` empty. The direct `fingerprint` command is unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: no permission | `tests/golden/loop/{status,audit}/unix-review-worktree-permission`: a folder with mode `000` gives exit 0, empty `now:`, empty stderr and the 1.5.0 file changes. Unix only. |
| D1: missing top folder | `tests/golden/loop/{status,audit}/review-worktree-missing-top`: Git succeeds with `core.worktree` set to a missing folder. The calls give exit 0, empty `now:`, empty stderr and the 1.5.0 file changes. |
| D1: regression check | All four new cases fail on the round 24 code because it prints the false error line. They pass with the fix. They cover `status B3`, `audit B3` and `audit B3 --extra` for both faults. The unchanged `status/review-worktree-no-git` and `audit/review-worktree` cases still pass, including the error line for a folder with no Git repo. |
| G2-G5 and E1 | The Linux recorder ran in a scratch copy with `git archive v1.5.0 loop`. All four new cases are `written`: 1.5.0 gives only a shell `cd:` error in stderr. The expected output omits that line (E1) and keeps all other bytes, the exit code and file changes. |
| Q3 and QB | The diff for stage 6 starts at `4159bd2`. Round 23 and 24 handoffs give the rest of the stage evidence. No contract change or stage 7 work. |

## Contract notes

- No `Contract notes:` IDs were printed for this round.
- Final package, install and shell removal are not verified in this
  round. No macOS or Windows runtime check was run.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  both pass. Recorded goldens pass in the shell and with the hand-off;
  written goldens pass in Rust.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `sh -n loop/bin/loop` and `git diff --check`: pass.
- No commit, push, CI run or install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 4159bd213219e6fe2a51a6417dce8fa67166e8fa diff 3d8b1b394d7f untracked 2269a4b4d3a1

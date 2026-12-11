# Handoff: B129, round 24

## Summary

Stage 6 fixes D1-D3 are ready for audit. Stage 7 has not started.

## Changes

- `load_at` keeps empty issue fields and zero rounds when `blt show`
  exits 0 but gives no JSON. A failed `blt show` still exits 2.
- `status` and `audit` print the same error when the recorded worktree
  exists but is not in a Git repository.
- D3 changes tests only.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/golden/loop/dev/help-as-id` checks all six calls with `--help` and `-h`. `status` exits 0 and prints `Issue:  ()` and `No review rounds yet.` The other calls exit 2 and keep the 1.5.0 refusal and `Next:` lines, if any. Rust and the hand-off match. An early exit 2 without a message fails call 0. |
| D2 | `tests/golden/loop/status/review-worktree-no-git` records `status B3` with `Worktree: ../plain`. The call exits 0, shows an empty current fingerprint, and prints `blt-loop: not inside a git repository` on stderr. Removing that line fails call 0. |
| D3a | `dev/checkout`, call 20 (zero-based): `dev B17` prints `Mode:  new work` after rework and then reopen. Without the reopen check it prints `fixes after round-01` and fails. |
| D3b | `dev/checkout`, call 5: `dev B2` shows one finding of each of P1, P2 and P3, but `Contract notes:` names only the P3 finding `D2`. Without the P3 filter it lists `D1, D3, D2` and fails. |
| D3c | `audit/review-checkout`, call 10: `audit B6` shows `later round` without a previous decision path. Skipping the file check adds that path and fails. |
| D3d | `dev/forms`, call 21: `dev B15` refuses to take the contract auditor's claim and changes no files. Without the verdict check it takes the claim and fails. |
| G2-G4 | D2 and D3 use the Linux recorder with `git archive v1.5.0 loop`. `dev/help-as-id` is `written`: the same recorder output has `jq:` errors. The expected output leaves out only those lines (E1). The hand-off replay and all six mutants ran in scratch. |
| Q3 and QB | The stage diff starts at `4159bd2`. The round 23 handoff gives the rest of the stage 6 evidence. No stage 7 work or contract change. |

## Contract notes

- No `Contract notes:` IDs were printed for this round.
- Final package, install, shell removal and macOS or Windows runtime
  checks are not verified in this round.

## Checks run

- `cargo fmt --all -- --check` and `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  496 tests pass in each run. Recorded goldens pass in the shell and the
  hand-off where used. Written goldens pass in Rust.
- `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `sh -n loop/bin/loop` and `git diff --check`: pass.
- No commit, push, CI run or install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 4159bd213219e6fe2a51a6417dce8fa67166e8fa diff 292aaa3e4423 untracked c32601b2918d

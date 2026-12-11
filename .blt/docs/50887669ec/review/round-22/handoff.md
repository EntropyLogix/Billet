# Handoff: B129, round 22

## Summary

Stage 5 fixes D1-D4 are ready for audit. Stage 6 did not start.

## Changes

- The shell passes its `ROOT` to Rust for contract `audit`. Rust keeps
  the path as printed by 1.5.0, even when it goes through a link.
- `loop_name` compares the real script path with `HOME` as set. It no
  longer resolves a link in `HOME` before that check.
- Four new recorded cases check both `BLT_DIR` forms, a previous audit
  path that is a folder, and `HOME` as a link.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: root in contract audit | `audit/unix-blt-dir-link`, call 2, checks `Root: <case>/work/link` and `cd <case>/work/link && BLT_DIR=<case>/work/link/.blt blt` in `Read:` and the role text. Restoring the old dispatched root fails in hand-off mode: it prints `<case>/work` instead. |
| D2: registry and role commands | `arch/relative-blt-dir` and `audit/unix-blt-dir-link` each run `design`, `arch` and contract `audit` with real `blt`. The goldens check the printed commands, claims and documents, including both claim takeovers. M7 fails in both cases at call 2 and M11 at call 0: the printed `BLT_DIR=` is missing. M12 fails at call 0 in `arch/relative-blt-dir`: `claim` gets the relative override from the wrong folder and the issue file does not change. |
| D3: previous audit is a folder | `audit/previous-directory` checks the old report bytes at `contract-audit-prev.md/contract-audit.md` and the new template at `contract-audit.md`. M3 exits 2 instead of 0 and writes neither report. |
| D4: loop name with linked `HOME` | `design/unix-home-link` checks the full script path in `Next:` from `status B1` and in the instructions from `design B1`. Restoring the old `HOME` check prints `~/loop/bin/loop` instead of `<home>/loop/bin/loop`; both calls fail when checked on their own in scratch. |
| G2 and QA: recording and mutants | Before the Rust fixes, `BLT_LOOP_GOLDEN=record cargo test --locked --quiet --test loop_golden loop_goldens -- --exact` passed in scratch. The recorder used the checked `git archive v1.5.0 loop` script. Only the four new expected files were copied back, with no edits. The scratch replay passed before each fix was removed or mutated; all six changes above failed the golden check, not the build. |
| Q3 and QB: scope | The stage 4 commit remains `7893582`. This round adds only the two fixes and the four cases. No CLI shim or loop role text changed. |

## Contract notes

- No `Contract notes:` IDs in the role header.
- No new `written` case. `audit/linux-copy-dangling` stays as in round 21:
  GNU `cp` refuses a dangling target link; Rust keeps the exit code and
  files and leaves out the `cp` error line (E1).
- Final install, package, shell removal and cross-platform runtime
  checks are not verified in this round.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  pass, 496 tests each, including 440 CLI tests with the hand-off and 20
  golden harness tests. The recorded goldens pass in shell and hand-off
  modes on Linux.
- `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `sh -n loop/bin/loop` and `git diff --check`: pass.
- No macOS or Windows runtime check. No commit, push, CI run or install
  from the branch in night mode.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 78935825feec40e5b173bea0de7681fe770e9212 diff 94524bcb236c untracked 36c4b2fc8177

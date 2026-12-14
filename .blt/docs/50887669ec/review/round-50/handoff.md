# Handoff: B129, round 50

## Summary

Stage 14 rework: D1 and D2 of the round 49 decision. No change to the
installer or the Rust binary.

## Changes

- Say that each Cargo install of this version gives both programs, and
  that `loop/install.sh` installs the agent skill.
- Test that a clone install refuses a wrong `blt` version even when the
  `blt-loop` next to it has the right version.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1, Done when 1 and 9 | `README.md:58-59,138-149` names both programs for crates.io, a Git tag and a checkout. It names `loop/install.sh` for the skill. `rg -n 'v1\.5\.0' README.md` finds only the tag command at line 143; `sh packaging/check-release.sh 1.5.0` passes. The search for `jq`, Git Bash and POSIX shell in the seven contract files finds no `jq`; the other hits name only the skill install step. |
| D2, Done when 7, A7 | `tests/cli.rs:25201-25252`: a right-version `blt-loop` is next to a `blt` that prints `blt 999.0.0`. The install exits 1, prints `cargo install --path . --locked`, and leaves no Codex skill. The test passes. |
| D2, mutant | In a scratch copy, remove only `&& [ "$blt_version" = "blt $version" ]` from `loop/install.sh`. `cargo test --locked --test cli loop_install_checks_the_blt_loop_next_to_blt -- --exact` exits 101: at `tests/cli.rs:25229`, actual `Some(0)`, expected `Some(1)`. The install output shows that the skill was installed. The worktree status did not change after the probe. |
| Done when 1, 4 and 10 | The package builds. A temporary `cargo install --path . --locked` gives `blt 1.5.0` and `blt-loop 1.5.0` (internal version check). Both full test runs and the other gates pass. |
| Done when 2-6, QD | `round-49/handoff.md` and `round-49/audit-lead.md` record the pre-removal golden runs and the switch to the Rust entry. No golden replay in round 50: stage 14 removed the goldens, recorder and hand-off. The full local suite runs the retained native tests. |
| Done when 7 and 8, Q2 | The full local suite passes the skill install, skill paths and version warning tests. The archive layout and install probes are in `round-49/audit-lead.md`. The Windows check this round is Clippy for the Windows target, not a native run. |
| Done when 11, E7 | All 22 prompt snapshot tests pass locally. The no-tag check, source coverage checks and byte comparison with stage 13a are in `round-49/handoff.md` and `round-49/audit-lead.md`. The E7 text and the internal version form stay as the person decided in round 49. |
| Q1, Q3, QA, QB, QC | Only D1 and D2 of stage 14 in this round. The prior stage is `8a71ff2`. No change to role starts or `Next:`. No commit, push, release or install into the person's `PATH`. |
| Not verified this round | Native macOS and Windows runs or CI on this fingerprint, release trial on `main`, Git Bash archive install, and Homebrew install. Round 49 native runs were on its own fingerprint. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --all -- --check`, `git diff --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings` and the same check
  with `--target x86_64-pc-windows-msvc`: pass.
- `cargo test --locked` and `cargo +1.89 test --locked`: 569 passed and
  one fixture test ignored in each run.
- `cargo package --locked --allow-dirty`, temporary Cargo install, and
  `sh packaging/check-release.sh 1.5.0`: pass.
- The targeted install test passes and catches the mutant in a scratch
  copy.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 8a71ff268fb0b855924dfb1a4e84f44e2b69b19f diff eee153e0a8ed untracked 85042c547745
